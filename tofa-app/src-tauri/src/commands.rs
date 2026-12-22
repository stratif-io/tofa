//! What the pages can ask for.

use crate::qr_archive::{build_qr_zip, QrZipItem};
use crate::settings::Settings;
use crate::state::AppState;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tofa_core::camera::{CameraServer, PATIENCE};
use tofa_core::import::{parse_files, parse_text};
use tofa_core::qr::{self, OtpMeta};
use tofa_core::screen::Capture;
use tofa_core::totp::{format_code, generate_code_at, generate_code_now, seconds_remaining};
use tofa_core::{Import, ImportReport, OpenVault, StoreError, VaultEntry};

type Answer<T> = Result<T, String>;

const LOCKED: &str = "The vault is locked.";
const WRONG_PASSPHRASE: &str = "Wrong passphrase.";

// ----- the vault, open or not -----

fn state<'a>(app: &'a State<'_, Mutex<AppState>>) -> Answer<MutexGuard<'a, AppState>> {
    app.lock().map_err(|e| e.to_string())
}

/// Somebody is using the app, so the vault stays open for a while longer.
pub fn touch(app: &AppHandle) {
    if let Ok(mut state) = state(&app.state()) {
        state.touch(SystemTime::now());
    }
}

/// Forget the vault, and tell the page and the tray, with the reason when the
/// user did not ask for it.
pub fn lock_vault(app: &AppHandle, reason: Option<&str>) {
    let locked = state(&app.state()).is_ok_and(|mut state| state.lock());
    if locked {
        let _ = app.emit("session-locked", reason);
    }
}

pub fn lock_if_idle(app: &AppHandle) {
    let locked = state(&app.state()).is_ok_and(|mut state| state.lock_if_idle(SystemTime::now()));
    if locked {
        let _ = app.emit("session-locked", None::<&str>);
    }
}

/// A copy of the open vault, so that slow work holds up nobody else, and ends
/// even if the app locks in the meantime.
fn open_vault(app: &AppHandle) -> Answer<OpenVault> {
    let shared = app.state();
    let mut state = state(&shared)?;
    state.touch(SystemTime::now());
    state.vault().cloned().ok_or_else(|| LOCKED.to_string())
}

/// Work that takes a while, such as deriving a key, must not freeze the window.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Answer<T> + Send + 'static,
) -> Answer<T> {
    let done = tauri::async_runtime::spawn_blocking(work).await;
    done.map_err(|e| e.to_string())?
}

fn explain(error: &StoreError) -> String {
    if error.is_wrong_passphrase() {
        WRONG_PASSPHRASE.to_string()
    } else {
        format!("Error: {error}.")
    }
}

async fn open_with(
    app: AppHandle,
    passphrase: String,
    open: fn(PathBuf, zeroize::Zeroizing<String>) -> Result<OpenVault, StoreError>,
) -> Answer<Vec<OtpEntry>> {
    blocking(move || {
        let path = state(&app.state())?.settings.vault_file();
        let vault = open(path, passphrase.into()).map_err(|e| explain(&e))?;
        let entries = listed(&vault);
        state(&app.state())?.unlock(vault, SystemTime::now());
        let _ = app.emit("session-unlocked", ());
        Ok(entries)
    })
    .await
}

#[tauri::command]
pub fn vault_exists(app: AppHandle) -> bool {
    state(&app.state()).is_ok_and(|state| state.settings.vault_file().exists())
}

#[tauri::command]
pub async fn create_vault(passphrase: String, app: AppHandle) -> Answer<Vec<OtpEntry>> {
    open_with(app, passphrase, OpenVault::create).await
}

#[tauri::command]
pub async fn unlock(passphrase: String, app: AppHandle) -> Answer<Vec<OtpEntry>> {
    open_with(app, passphrase, OpenVault::open).await
}

#[tauri::command]
pub fn lock(app: AppHandle) {
    lock_vault(&app, None);
}

/// The page saw a key, a click or a scroll.
#[tauri::command]
pub fn stay_unlocked(app: AppHandle) {
    touch(&app);
}

// ----- the accounts -----

/// An account and its current code, without its secret.
#[derive(Serialize)]
pub struct OtpEntry {
    id: String,
    name: String,
    issuer: String,
    account: String,
    code: String,
    /// When the code stops being right, in Unix seconds.
    valid_until: u64,
    period: u32,
    digits: u8,
    algorithm: String,
    created_at: String,
}

impl OtpEntry {
    fn new(entry: &VaultEntry, now: u64) -> Self {
        let code = generate_code_at(entry, now);
        let (issuer, account) = OtpMeta::split_name(&entry.name);
        Self {
            id: entry.id.clone(),
            name: entry.name.clone(),
            issuer,
            account,
            code: code.map_or_else(|_| "------".to_string(), |code| format_code(&code)),
            valid_until: now + seconds_remaining(entry, now),
            period: entry.period,
            digits: entry.digits,
            algorithm: entry.algorithm.clone(),
            created_at: entry.created_at.clone(),
        }
    }
}

fn listed(vault: &OpenVault) -> Vec<OtpEntry> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.unwrap_or_default().as_secs();
    let entries = vault.entries().iter();
    entries.map(|entry| OtpEntry::new(entry, now)).collect()
}

fn find<'a>(vault: &'a OpenVault, id: &str) -> Answer<&'a VaultEntry> {
    let entry = vault.entry(id);
    entry.ok_or_else(|| "This account is not in the vault any more.".to_string())
}

/// The accounts in the vault, as another tofa may have changed them. The page
/// asks each time a code runs out, so this does not count as using the app.
#[tauri::command]
pub async fn get_entries(app: AppHandle) -> Answer<Vec<OtpEntry>> {
    blocking(move || {
        let shared = app.state();
        let mut state = state(&shared)?;
        let vault = state.vault().ok_or(LOCKED)?;
        match vault.refresh() {
            Ok(_) => Ok(listed(vault)),
            Err(error) if error.is_wrong_passphrase() => {
                drop(state);
                lock_vault(&app, Some("The passphrase was changed elsewhere."));
                Err(LOCKED.to_string())
            }
            Err(error) => Err(format!("The vault changed and cannot be read: {error}.")),
        }
    })
    .await
}

#[tauri::command]
pub async fn delete_entry(id: String, app: AppHandle) -> Answer<()> {
    let mut vault = open_vault(&app)?;
    blocking(move || {
        vault.change(|vault| {
            vault.remove_by_id(&id);
            Ok(())
        })
    })
    .await
}

fn copy(app: &AppHandle, text: String) -> Answer<()> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    app.clipboard().write_text(text).map_err(|e| e.to_string())
}

/// Copy the raw digits: the space shown in the middle of a code would break
/// pasting into a form.
#[tauri::command]
pub fn copy_code(id: String, app: AppHandle) -> Answer<()> {
    let vault = open_vault(&app)?;
    let code = generate_code_now(find(&vault, &id)?).map_err(|e| e.to_string())?;
    copy(&app, code)
}

/// Useful for moving one account to another authenticator without exporting the
/// whole vault.
#[tauri::command]
pub fn copy_uri(id: String, app: AppHandle) -> Answer<()> {
    let vault = open_vault(&app)?;
    copy(&app, qr::build_otpauth_uri(find(&vault, &id)?))
}

/// The account's URI with bullets for a secret, which can be shown to anybody
/// who sees the code.
#[tauri::command]
pub fn get_masked_uri(id: String, app: AppHandle) -> Answer<String> {
    let vault = open_vault(&app)?;
    Ok(qr::build_masked_otpauth_uri(find(&vault, &id)?))
}

#[derive(Serialize)]
pub struct Revealed {
    secret: String,
    uri: String,
}

/// What an account is made of, for whoever knows the passphrase and not just for
/// whoever finds the app open.
#[tauri::command]
pub fn reveal(id: String, passphrase: String, app: AppHandle) -> Answer<Revealed> {
    let vault = open_vault(&app)?;
    if !vault.opens_with(&zeroize::Zeroizing::new(passphrase)) {
        return Err(WRONG_PASSPHRASE.to_string());
    }
    let entry = find(&vault, &id)?;
    Ok(Revealed {
        secret: entry.secret.clone(),
        uri: qr::build_otpauth_uri(entry),
    })
}

// ----- adding accounts -----

/// What to tell the user once accounts were added.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Imported {
    message: String,
    /// Whether everything that was found could be used.
    complete: bool,
}

impl From<ImportReport> for Imported {
    fn from(report: ImportReport) -> Self {
        let message = match (&*report.added, &*report.duplicates, &*report.skipped) {
            ([name], [], []) => format!("Added: {name}"),
            ([], [name], []) => format!("\"{name}\" is already in the vault."),
            _ => report.to_string(),
        };
        Self {
            message,
            complete: report.skipped.is_empty(),
        }
    }
}

/// Add the accounts that `read` finds, however long the user takes to show them.
async fn import(
    app: &AppHandle,
    read: impl FnOnce() -> Answer<Import> + Send + 'static,
) -> Answer<Imported> {
    let mut vault = open_vault(app)?;
    blocking(move || {
        let import = read()?;
        let report = vault.change(|vault| Ok::<_, String>(vault.import(import, None)))?;
        Ok(report.into())
    })
    .await
}

/// Addresses only: the page has nowhere to give a name to a secret on its own.
#[tauri::command]
pub async fn add_from_text(text: String, app: AppHandle) -> Answer<Imported> {
    import(&app, move || parse_text(&text)).await
}

/// `None` when the user picked nothing.
#[tauri::command]
pub async fn pick_and_import_files(app: AppHandle) -> Answer<Option<Imported>> {
    let _pin = Pin::new();
    let dialog = app
        .dialog()
        .file()
        .set_title("Open QR images or import files")
        .add_filter("Supported files", tofa_core::import::EXTENSIONS);
    let picked = blocking(move || Ok(dialog.blocking_pick_files())).await?;
    let files: Result<Vec<PathBuf>, _> = picked
        .unwrap_or_default()
        .into_iter()
        .map(|file| file.into_path().map_err(|e| e.to_string()))
        .collect();
    match files? {
        files if files.is_empty() => Ok(None),
        files => import(&app, move || parse_files(&files)).await.map(Some),
    }
}

#[tauri::command]
pub async fn scan_screen(app: AppHandle) -> Answer<Imported> {
    let _pin = Pin::new();
    #[cfg(target_os = "macos")]
    {
        extern "C" {
            fn CGRequestScreenCaptureAccess() -> bool;
        }
        // SAFETY: a plain C function that takes nothing.
        if !unsafe { CGRequestScreenCaptureAccess() } {
            return Err("Screen recording permission denied. Enable it in System Settings → Privacy & Security → Screen Recording.".to_string());
        }
    }
    let popover = app.get_webview_window("popover");
    let handle = app.clone();
    import(&app, move || {
        // The popover must not hide a QR code, and takes a moment to go.
        if let Some(popover) = &popover {
            let _ = popover.hide();
        }
        std::thread::sleep(Duration::from_millis(250));
        let capture = Capture::take();
        if let Some(popover) = &popover {
            let _ = popover.show();
            let _ = popover.set_focus();
        }
        capture?.read(|step| {
            let _ = handle.emit("scan-step", step);
        })
    })
    .await
}

/// Whether anybody still waits for the camera.
static SCANNING: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub async fn scan_camera(app: AppHandle) -> Answer<Imported> {
    let _pin = Pin::new();
    SCANNING.store(true, Ordering::Relaxed);
    import(&app, || {
        let server = CameraServer::bind(0).map_err(|e| e.to_string())?;
        let url = server.url().map_err(|e| e.to_string())?;
        let opener = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        std::process::Command::new(opener)
            .arg(url)
            .spawn()
            .map_err(|e| e.to_string())?;
        server.wait_while(PATIENCE, || SCANNING.load(Ordering::Relaxed))
    })
    .await
}

#[tauri::command]
pub fn cancel_scan() {
    SCANNING.store(false, Ordering::Relaxed);
}

// ----- moving accounts elsewhere -----

fn selection(vault: &OpenVault, ids: &[String]) -> Answer<Vec<VaultEntry>> {
    ids.iter().map(|id| find(vault, id).cloned()).collect()
}

fn draw(uri: &str) -> Answer<String> {
    qr::uri_to_qr_data_uri(uri).map_err(|e| e.to_string())
}

/// One account as a QR code that any authenticator can scan.
#[tauri::command]
pub async fn generate_entry_qr(id: String, app: AppHandle) -> Answer<String> {
    let vault = open_vault(&app)?;
    blocking(move || draw(&qr::build_otpauth_uri(find(&vault, &id)?))).await
}

/// Several accounts in one QR code, in the Google Authenticator format.
#[tauri::command]
pub async fn generate_selection_qr(ids: Vec<String>, app: AppHandle) -> Answer<String> {
    let vault = open_vault(&app)?;
    blocking(move || {
        let accounts = selection(&vault, &ids)?;
        draw(&qr::build_selection_uri(&accounts).map_err(|e| e.to_string())?)
    })
    .await
}

#[derive(Serialize)]
pub struct OtpauthQrItem {
    name: String,
    data_uri: String,
}

/// One QR code per account, which keeps every setting of each.
#[tauri::command]
pub async fn generate_otpauth_list(ids: Vec<String>, app: AppHandle) -> Answer<Vec<OtpauthQrItem>> {
    let vault = open_vault(&app)?;
    blocking(move || {
        let accounts = selection(&vault, &ids)?;
        let drawn = accounts.iter().map(|entry| {
            Ok(OtpauthQrItem {
                name: entry.name.clone(),
                data_uri: draw(&qr::build_otpauth_uri(entry))?,
            })
        });
        drawn.collect()
    })
    .await
}

/// Ask where to save something that holds secrets, and write it for the user's
/// eyes only. Returns whether it was saved.
async fn save_as(
    app: &AppHandle,
    title: &str,
    filename: String,
    (kind, extension): (&str, &str),
    content: Vec<u8>,
) -> Answer<bool> {
    let _pin = Pin::new();
    let dialog = app
        .dialog()
        .file()
        .set_title(title)
        .set_file_name(filename)
        .add_filter(kind, &[extension]);
    blocking(move || {
        let Some(picked) = dialog.blocking_save_file() else {
            return Ok(false);
        };
        let path = picked.into_path().map_err(|e| e.to_string())?;
        tofa_core::write_private(&path, &content).map_err(|e| e.to_string())?;
        Ok(true)
    })
    .await
}

/// One `otpauth://` URI per line, as `tofa import` reads them.
#[tauri::command]
pub async fn save_uri_list(ids: Vec<String>, app: AppHandle) -> Answer<bool> {
    let list = qr::entries_to_uri_list(&selection(&open_vault(&app)?, &ids)?);
    let filename = format!("tofa-export-{}.txt", tofa_core::today_iso());
    let kind = ("Text file", "txt");
    save_as(&app, "Save URI list", filename, kind, list.into_bytes()).await
}

#[tauri::command]
pub async fn save_qr_zip(items: Vec<QrZipItem>, app: AppHandle) -> Answer<bool> {
    let zip = build_qr_zip(&items)?;
    let kind = ("Zip archive", "zip");
    save_as(&app, "Save QR Codes", "tofa-qrs.zip".to_string(), kind, zip).await
}

#[tauri::command]
pub async fn save_qr_png(name: String, data_uri: String, app: AppHandle) -> Answer<bool> {
    let png = data_uri
        .strip_prefix("data:image/png;base64,")
        .ok_or("invalid data URI")?;
    let png = STANDARD.decode(png).map_err(|e| e.to_string())?;
    let filename = format!("{}.png", qr::sanitize_filename(&name));
    save_as(&app, "Save QR Code", filename, ("PNG image", "png"), png).await
}

// ----- settings -----

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Answer<Settings> {
    Ok(state(&app.state())?.settings.clone())
}

/// Keep these settings. The vault locks when they point to another one.
#[tauri::command]
pub fn save_settings(settings: Settings, app: AppHandle) -> Answer<()> {
    settings.save()?;
    let before = {
        let shared = app.state();
        let mut state = state(&shared)?;
        std::mem::replace(&mut state.settings, settings.clone())
    };
    if before.vault_file() != settings.vault_file() {
        lock_vault(&app, None);
    }
    Ok(())
}

/// The vault inside the folder that the user picks, if any.
#[tauri::command]
pub async fn pick_vault_folder(app: AppHandle) -> Answer<Option<PathBuf>> {
    let _pin = Pin::new();
    let dialog = app.dialog().file().set_title("Select vault folder");
    let picked = blocking(move || Ok(dialog.blocking_pick_folder())).await?;
    let folder = picked.map(|folder| folder.into_path().map_err(|e| e.to_string()));
    Ok(folder.transpose()?.map(|folder| folder.join("vault.enc")))
}

/// How many dialogs, scans and the like took the focus from the popover.
static PINS: AtomicUsize = AtomicUsize::new(0);

/// Keeps the popover on screen while something else that the user asked for has
/// the focus. It hides as soon as it loses it otherwise.
struct Pin;

impl Pin {
    fn new() -> Self {
        PINS.fetch_add(1, Ordering::Relaxed);
        Self
    }
}

impl Drop for Pin {
    fn drop(&mut self) {
        PINS.fetch_sub(1, Ordering::Relaxed);
    }
}

pub fn popover_is_pinned() -> bool {
    PINS.load(Ordering::Relaxed) > 0
}

// ----- versions and updates -----

#[derive(Serialize)]
pub struct Versions {
    app: &'static str,
    core: &'static str,
}

#[tauri::command]
pub fn get_versions() -> Versions {
    Versions {
        app: env!("CARGO_PKG_VERSION"),
        core: tofa_core::VERSION,
    }
}

/// The version to update to, if there is one.
#[tauri::command]
pub async fn check_for_updates(app: AppHandle) -> Answer<Option<String>> {
    use tauri_plugin_updater::UpdaterExt;
    let updater = app.updater().map_err(|e| e.to_string())?;
    let update = updater.check().await.map_err(|e| e.to_string())?;
    Ok(update.map(|update| update.version))
}

#[tauri::command]
pub async fn download_and_install(app: AppHandle) -> Answer<()> {
    use tauri_plugin_updater::UpdaterExt;
    let updater = app.updater().map_err(|e| e.to_string())?;
    let update = updater.check().await.map_err(|e| e.to_string())?;
    update
        .ok_or("no update available")?
        .download_and_install(|_chunk, _total| {}, || {})
        .await
        .map_err(|e| e.to_string())?;
    app.restart();
}

/// Whether a click in the tray asked for a download. The About window reads it
/// once when it opens.
#[derive(Default)]
pub struct PendingDownload(pub AtomicBool);

#[tauri::command]
pub fn take_pending_download(pending: State<'_, PendingDownload>) -> bool {
    pending.0.swap(false, Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tofa_core::Skipped;

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn a_single_account_added_is_named() {
        let report = ImportReport {
            added: names(&["AWS:alice"]),
            ..ImportReport::default()
        };
        let expected = Imported {
            message: "Added: AWS:alice".to_string(),
            complete: true,
        };
        assert_eq!(Imported::from(report), expected);
    }

    #[test]
    fn an_account_left_out_is_never_silent() {
        let report = ImportReport {
            added: names(&["AWS:alice"]),
            duplicates: Vec::new(),
            skipped: vec![Skipped {
                label: "Steam".to_string(),
                reason: "HOTP codes are not supported".to_string(),
            }],
        };
        let imported = Imported::from(report);
        assert!(!imported.complete);
        assert!(imported.message.contains("Steam"), "{}", imported.message);
    }

    /// The page asks for new codes from that moment on.
    #[test]
    fn a_code_says_until_when_it_is_right() {
        let mut entry = VaultEntry::new("AWS".into(), "JBSWY3DPEHPK3PXP".into(), String::new());
        entry.period = 60;
        assert_eq!(OtpEntry::new(&entry, 130).valid_until, 180);
    }
}
