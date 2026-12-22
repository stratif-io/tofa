//! Reading accounts out of whatever people hand us: files, pictures, pastes.
//!
//! The CLI, the TUI and the desktop app all come through here, so they accept
//! the same formats. An account tofa cannot use is never dropped in silence: it
//! ends up in [`Import::skipped`] with the reason.

mod aegis;
mod andotp;
mod bitwarden;
mod candidate;
mod freeotp;
mod google_authenticator;
mod keepassxc;
mod native;
mod otpauth;
mod raivo;
mod twofas;

use crate::qr::{OtpMeta, OtpSecret};
use candidate::Candidate;
use serde::Serialize;
use serde_json::Value;
use std::io::Read;
use std::path::Path;

/// File extensions [`parse_file`] understands, for file pickers.
pub const EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "bmp", "webp", "tiff", "zip", "json", "2fas", "csv", "txt",
];
const PICTURES: &[&str] = &["png", "jpg", "jpeg", "gif", "bmp", "webp", "tiff"];

/// Archives are unpacked in memory, so what they may expand to is bounded.
const MAX_UNPACKED_FILE: u64 = 32 * 1024 * 1024;
const MAX_UNPACKED_TOTAL: u64 = 256 * 1024 * 1024;
const MAX_NESTED_ARCHIVES: u8 = 2;

/// What a file, a picture or a paste held: the accounts tofa can use, and those
/// it had to leave out.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Import {
    pub accounts: Vec<OtpSecret>,
    pub skipped: Vec<Skipped>,
}

/// An account, or a file of an archive, that could not be imported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Skipped {
    pub label: String,
    pub reason: String,
}

impl std::fmt::Display for Skipped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.label, self.reason)
    }
}

impl Import {
    /// Add an account, given the kind of code its source announces. Exports
    /// that announce none only ever hold time-based codes.
    fn add(&mut self, kind: &str, candidate: Candidate) {
        let label = candidate.label();
        let checked = match kind.to_ascii_uppercase().as_str() {
            "" | "TOTP" => candidate.check(),
            "HOTP" => Err("counter-based codes are not supported".to_string()),
            "STEAM" => Err("Steam Guard codes are not supported".to_string()),
            other => Err(format!("{other} codes are not supported")),
        };
        match checked {
            Ok(account) => self.accounts.push(account),
            Err(reason) => self.skip(label, reason),
        }
    }

    fn skip(&mut self, label: impl Into<String>, reason: impl Into<String>) {
        self.skipped.push(Skipped {
            label: label.into(),
            reason: reason.into(),
        });
    }

    /// Add what another source held.
    pub fn merge(&mut self, other: Self) {
        self.accounts.extend(other.accounts);
        self.skipped.extend(other.skipped);
    }

    /// Finding no account at all is an error, which says why when it can.
    fn or_error(self, nothing_found: &str) -> Result<Self, String> {
        if !self.accounts.is_empty() {
            return Ok(self);
        }
        Err(match self.skipped.as_slice() {
            [] => nothing_found.to_string(),
            skipped => format!("Nothing could be imported: {}.", list(skipped)),
        })
    }
}

/// `Bank:bob (counter-based codes are not supported), …`
#[must_use]
pub fn list(skipped: &[Skipped]) -> String {
    let all: Vec<String> = skipped.iter().map(Skipped::to_string).collect();
    all.join(", ")
}

/// Read any supported file: a picture of QR codes, an archive, another
/// authenticator's export, or a list of URIs. The extension says which.
pub fn parse_file(path: &Path) -> Result<Import, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    parse_bytes(name, &bytes)
}

/// Read several files as if they came in one archive: one that cannot be read
/// does not sink the others.
pub fn parse_files<P: AsRef<Path>>(paths: &[P]) -> Result<Import, String> {
    if let [alone] = paths {
        return parse_file(alone.as_ref());
    }
    let mut import = Import::default();
    for path in paths.iter().map(AsRef::as_ref) {
        match parse_file(path) {
            Ok(found) => import.merge(found),
            Err(reason) => {
                let name = path.file_name().unwrap_or(path.as_os_str());
                import.skip(name.to_string_lossy(), reason);
            }
        }
    }
    import.or_error("No file was given.")
}

/// Same as [`parse_file`], for a file already in memory.
pub fn parse_bytes(name: &str, bytes: &[u8]) -> Result<Import, String> {
    let mut unpacking = Unpacking {
        bytes_left: MAX_UNPACKED_TOTAL,
        depth: 0,
    };
    read_file(name, bytes, &mut unpacking)
}

/// Read what someone typed or pasted: one or several otpauth URIs, or a single
/// bare secret, which then has no name.
pub fn parse_input(input: &str) -> Result<Import, String> {
    if input.to_ascii_lowercase().contains("otpauth") {
        return parse_text(input);
    }
    let secret = crate::secret::normalize(input)
        .ok_or("This is neither an otpauth:// URI nor a Base32 secret.")?;
    Ok(Import {
        accounts: vec![OtpSecret {
            secret,
            meta: OtpMeta::default(),
        }],
        skipped: Vec::new(),
    })
}

/// Read what QR codes hold. A code that is not about one-time passwords, such as
/// a Wi-Fi network or a web address, is none of our business.
pub fn parse_qr_contents(contents: &[String]) -> Result<Import, String> {
    let mut import = Import::default();
    for content in contents {
        otpauth::read_all(content, &mut import);
    }
    import.or_error("No QR code here holds a one-time password account.")
}

/// Read every otpauth URI of a text, such as an Ente Auth export.
pub fn parse_text(text: &str) -> Result<Import, String> {
    let mut import = Import::default();
    otpauth::read_all(text, &mut import);
    import.or_error("No otpauth:// URI found.")
}

/// Read a KeePassXC CSV export.
pub fn parse_csv(csv: &str) -> Result<Import, String> {
    let mut import = Import::default();
    keepassxc::read(csv, &mut import)?;
    import.or_error("No TOTP entries found in KeePassXC CSV export.")
}

/// Read a JSON export of Aegis, andOTP, 2FAS, Raivo, Bitwarden, FreeOTP+ or tofa.
pub fn parse_json_bytes(bytes: &[u8]) -> Result<Import, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|e| format!("Not valid JSON: {e}"))?;
    if let Some(app) = encrypted_by(&v) {
        return Err(format!(
            "This {app} export is encrypted. Export again without encryption, then import that file."
        ));
    }

    let mut import = Import::default();
    let list = |field: &Value| field.as_array().cloned().unwrap_or_default();
    let app = if v["db"].is_object() {
        aegis::read(&list(&v["db"]["entries"]), &mut import);
        "Aegis"
    } else if v["services"].is_array() {
        twofas::read(&list(&v["services"]), &mut import);
        "2FAS"
    } else if v["items"].is_array() {
        bitwarden::read(&list(&v["items"]), &mut import);
        "Bitwarden"
    } else if v["tokens"].is_array() {
        freeotp::read(&list(&v["tokens"]), &mut import);
        "FreeOTP+"
    } else if let Some(entries) = v.as_array() {
        let has = |field: &str| entries.first().is_some_and(|e| e.get(field).is_some());
        if has("kind") {
            raivo::read(entries, &mut import);
            "Raivo"
        } else if has("name") && !has("type") {
            native::read(entries, &mut import);
            "tofa"
        } else {
            andotp::read(entries, &mut import);
            "andOTP"
        }
    } else {
        return Err(
            "Unrecognised JSON format. Supported: Aegis, andOTP, 2FAS, Raivo, \
             Bitwarden, FreeOTP+ and tofa itself."
                .to_string(),
        );
    };
    import.or_error(&format!("No TOTP entries found in {app} export."))
}

/// The app whose password-protected export this is, if it is one.
fn encrypted_by(v: &Value) -> Option<&'static str> {
    let filled = |field: &Value| field.as_str().is_some_and(|s| !s.is_empty());
    if filled(&v["db"]) || v["db"]["is_locked"] == true {
        Some("Aegis")
    } else if filled(&v["servicesEncrypted"]) {
        Some("2FAS")
    } else if v["encrypted"] == true {
        Some("Bitwarden")
    } else if filled(&v["encryptedData"]) {
        Some("Ente Auth")
    } else {
        None
    }
}

/// How far into archives we are, and how much they may still expand to.
struct Unpacking {
    bytes_left: u64,
    depth: u8,
}

fn read_file(name: &str, bytes: &[u8], unpacking: &mut Unpacking) -> Result<Import, String> {
    let text = || {
        std::str::from_utf8(bytes)
            .map(|text| text.trim_start_matches('\u{feff}'))
            .map_err(|_| "This file is not UTF-8 text.".to_string())
    };
    match extension(name).as_str() {
        "" => Err("File has no extension; can't determine format.".to_string()),
        "zip" if unpacking.depth == MAX_NESTED_ARCHIVES => {
            Err("too many archives inside one another".to_string())
        }
        "zip" => {
            unpacking.depth += 1;
            let import = read_archive(bytes, unpacking);
            unpacking.depth -= 1;
            import
        }
        "json" | "2fas" => parse_json_bytes(text()?.as_bytes()),
        "csv" => parse_csv(text()?),
        "txt" => parse_text(text()?),
        ext if PICTURES.contains(&ext) => read_picture(bytes),
        other => Err(format!("Unsupported file extension: .{other}")),
    }
}

fn extension(name: &str) -> String {
    let ext = Path::new(name).extension().and_then(|e| e.to_str());
    ext.unwrap_or("").to_lowercase()
}

fn read_picture(bytes: &[u8]) -> Result<Import, String> {
    let picture = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
    let contents =
        crate::qr::scan_dynamic_image_with_progress(picture, |_| {}).map_err(|e| e.to_string())?;
    parse_qr_contents(&contents)
}

/// Read each file of an archive as if it had been given on its own. Files of an
/// unknown type, such as the `print.html` of our own QR archives, are ignored;
/// those that should have been readable are reported.
fn read_archive(bytes: &[u8], unpacking: &mut Unpacking) -> Result<Import, String> {
    let mut archive =
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut import = Import::default();
    for index in 0..archive.len() {
        let name = match archive.name_for_index(index) {
            Some(Ok(name)) => name.into_owned(),
            _ => {
                import.skip(format!("file {}", index + 1), "its name is unreadable");
                continue;
            }
        };
        let base = name.rsplit('/').next().unwrap_or("");
        if base.starts_with('.') || !EXTENSIONS.contains(&extension(base).as_str()) {
            continue;
        }
        let found = unpack(&mut archive, index, unpacking)
            .and_then(|content| read_file(&name, &content, unpacking));
        match found {
            Ok(found) => import.merge(found),
            Err(reason) => import.skip(name, reason),
        }
    }
    import.or_error("Zip contained no recognised entries.")
}

/// The content of one file of an archive, unless it is unreasonably large. The
/// size an archive announces is only a claim, so what comes out is counted.
fn unpack(
    archive: &mut zip::ZipArchive<std::io::Cursor<&[u8]>>,
    index: usize,
    unpacking: &mut Unpacking,
) -> Result<Vec<u8>, String> {
    let limit = MAX_UNPACKED_FILE.min(unpacking.bytes_left);
    let mut content = Vec::new();
    archive
        .by_index(index)
        .map_err(|e| e.to_string())?
        .take(limit + 1)
        .read_to_end(&mut content)
        .map_err(|e| e.to_string())?;
    let size = content.len() as u64;
    if size > limit {
        return Err("it is too large once unpacked".to_string());
    }
    unpacking.bytes_left -= size;
    Ok(content)
}
