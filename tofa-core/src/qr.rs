use crate::percent;
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use qrcode::{types::QrError as EncodeError, Color as QrColor, EcLevel, QrCode};
use thiserror::Error;
use zeroize::Zeroize;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum QrError {
    #[error("could not read image file: {0}")]
    ImageLoad(String),
    #[error("could not write image file: {0}")]
    ImageSave(String),
    #[error("no QR code found in image")]
    NoQrFound,
    #[error("\"{0}\" has a secret that is not valid Base32")]
    InvalidSecret(String),
    #[error("this is too much for one QR code")]
    TooMuchData,
    #[error("could not generate QR code: {0}")]
    QrGenerate(String),
}

impl From<EncodeError> for QrError {
    fn from(error: EncodeError) -> Self {
        match error {
            EncodeError::DataTooLong => Self::TooMuchData,
            other => Self::QrGenerate(other.to_string()),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OtpMeta {
    pub issuer: Option<String>,
    pub account: Option<String>,
    pub algorithm: Option<String>,
    pub digits: Option<u8>,
    pub period: Option<u32>,
}

impl OtpMeta {
    /// Derive a vault entry name from issuer/account metadata.
    /// Format: "Issuer:account" when both present, else whichever is available.
    pub fn derive_name(&self) -> String {
        match (&self.issuer, &self.account) {
            (Some(i), Some(a)) => format!("{i}:{a}"),
            (Some(i), None) => i.clone(),
            (None, Some(a)) => a.clone(),
            (None, None) => "Imported".to_string(),
        }
    }

    /// Split a vault entry name back into (issuer, account).
    /// "GitHub:alice@example.com" → ("GitHub", "alice@example.com")
    /// "alice@example.com"        → ("",        "alice@example.com")
    pub fn split_name(name: &str) -> (String, String) {
        if let Some(pos) = name.find(':') {
            (name[..pos].to_string(), name[pos + 1..].to_string())
        } else {
            (String::new(), name.to_string())
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct OtpSecret {
    pub secret: String,
    pub meta: OtpMeta,
}

impl Drop for OtpSecret {
    fn drop(&mut self) {
        self.secret.zeroize();
    }
}

impl std::fmt::Debug for OtpSecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OtpSecret")
            .field("secret", &"[hidden]")
            .field("meta", &self.meta)
            .finish()
    }
}

impl OtpSecret {
    /// Build a `VaultEntry` for this OTP, applying the standard
    /// defaults (SHA1 / 6 digits / 30s period) anywhere the source
    /// didn't specify them. Every import surface — CLI, TUI, desktop
    /// app, drag-drop, file picker, paste — funnels through this so
    /// the defaults can't drift between platforms. The resulting
    /// entry's `id` is left blank; `Vault::add_entry*` generates it.
    pub fn into_vault_entry(
        mut self,
        name: String,
        created_at: String,
    ) -> crate::store::VaultEntry {
        use crate::store::{DEFAULT_ALGORITHM, DEFAULT_DIGITS, DEFAULT_PERIOD};
        crate::store::VaultEntry {
            id: String::new(),
            name,
            secret: std::mem::take(&mut self.secret),
            created_at,
            period: self.meta.period.unwrap_or(DEFAULT_PERIOD),
            digits: self.meta.digits.unwrap_or(DEFAULT_DIGITS),
            algorithm: self
                .meta
                .algorithm
                .take()
                .unwrap_or_else(|| DEFAULT_ALGORITHM.to_string()),
        }
    }
}

/// One account to encode into a Google Authenticator migration URI.
///
/// Note: the migration protobuf has no period field, so any non-default
/// period (e.g. 60s) is silently dropped on export — Google Authenticator
/// migration assumes 30s. Algorithm and digits are preserved.
#[derive(Debug, Clone, Copy)]
pub struct MigrationAccount<'a> {
    pub name: &'a str,
    pub issuer: &'a str,
    pub secret_b32: &'a str,
    pub algorithm: &'a str,
    pub digits: u8,
}

/// Builds a single-account `otpauth://totp/...` URI from a vault entry,
/// preserving algorithm, digits, and period as query parameters. The label
/// is `Issuer:account` (or just `account` when the entry name has no colon).
/// All user-controlled fields are percent-encoded per RFC 3986 unreserved.
pub fn build_otpauth_uri(entry: &crate::store::VaultEntry) -> String {
    let secret = crate::secret::normalize(&entry.secret);
    otpauth_uri(entry, secret.as_deref().unwrap_or(&entry.secret))
}

/// The same URI, fit for a screen: 16 bullets stand for the secret, whatever its
/// length, which the TUI and the desktop app show until asked for more.
pub fn build_masked_otpauth_uri(entry: &crate::store::VaultEntry) -> String {
    otpauth_uri(entry, &"•".repeat(16))
}

fn otpauth_uri(entry: &crate::store::VaultEntry, secret: &str) -> String {
    let (issuer, account) = OtpMeta::split_name(&entry.name);
    let label = if issuer.is_empty() {
        account
    } else {
        format!("{issuer}:{account}")
    };
    let mut uri = format!("otpauth://totp/{}?secret={secret}", percent::encode(&label));
    if !issuer.is_empty() {
        uri.push_str(&format!("&issuer={}", percent::encode(&issuer)));
    }
    uri.push_str(&format!("&algorithm={}", entry.algorithm));
    uri.push_str(&format!("&digits={}", entry.digits));
    uri.push_str(&format!("&period={}", entry.period));
    uri
}

/// Why a selection couldn't be encoded as a single QR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectionExportError {
    /// No entries selected.
    Empty,
    /// The Google Authenticator migration QR (the only widely-supported
    /// multi-account format) has no field for the period and only knows codes
    /// of 6 or 8 digits: anything else would come out as another account.
    /// Caller should either deselect the offending entries, export them
    /// individually, or use a multi-otpauth list export.
    NonStandardCodes {
        offending_count: usize,
        total: usize,
    },
    /// The migration encoder failed (e.g. an entry's stored secret isn't
    /// valid base32). Effectively unreachable for entries that came out
    /// of a tofa vault, but surfaced rather than panicked.
    EncodingFailed(String),
}

impl std::fmt::Display for SelectionExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => write!(f, "no entries selected"),
            Self::NonStandardCodes {
                offending_count,
                total,
            } => write!(
                f,
                "{offending_count} of {total} selected entries do not use codes of 6 or 8 \
                 digits that last 30s; the Google Authenticator migration QR cannot \
                 include them. Export those entries individually."
            ),
            Self::EncodingFailed(msg) => write!(f, "QR encoding failed: {msg}"),
        }
    }
}

impl std::error::Error for SelectionExportError {}

/// Replace path-unsafe characters in a vault entry name so it can
/// safely be a filename. Used by every QR-PNG export surface (CLI
/// `tofa qr --multi`, desktop app print/zip flow) so they all produce
/// the same filenames and a future change to the rule lands in one
/// place. Keeps ASCII letters, digits, `-`, `_`, `.`; everything
/// else (including `:`, `/`, spaces) becomes `_`.
pub fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' => c,
            _ => '_',
        })
        .collect()
}

/// Build a plain-text URI list for the given entries — one
/// `otpauth://totp/...` line per entry, no trailing newline. This is the
/// inverse of `tofa_core::import::parse_text`, so a vault → URI list →
/// vault round trip preserves every entry. Used by the CLI (`tofa export
/// --format uris`), the TUI and the desktop app ("Save as URI list").
pub fn entries_to_uri_list(entries: &[crate::store::VaultEntry]) -> String {
    entries
        .iter()
        .map(build_otpauth_uri)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Encodes an export selection as a single QR-ready URI, dispatching by
/// shape:
/// - **Empty selection** → `Err(Empty)`.
/// - **Single entry** → `otpauth://...` (preserves all five fields).
/// - **Multiple standard entries** → `otpauth-migration://...` (Google's
///   migration format; preserves algorithm and digits, period is implicitly 30).
/// - **Multiple entries, any of which that format would alter** →
///   `Err(NonStandardCodes)`.
pub fn build_selection_uri(
    entries: &[crate::store::VaultEntry],
) -> Result<String, SelectionExportError> {
    if entries.is_empty() {
        return Err(SelectionExportError::Empty);
    }
    if entries.len() == 1 {
        return Ok(build_otpauth_uri(&entries[0]));
    }
    let standard = |e: &&crate::store::VaultEntry| e.period == 30 && matches!(e.digits, 6 | 8);
    let offending = entries.len() - entries.iter().filter(standard).count();
    if offending > 0 {
        return Err(SelectionExportError::NonStandardCodes {
            offending_count: offending,
            total: entries.len(),
        });
    }
    let accounts: Vec<MigrationAccount<'_>> = entries
        .iter()
        .map(|e| MigrationAccount {
            name: e.name.as_str(),
            issuer: "",
            secret_b32: e.secret.as_str(),
            algorithm: e.algorithm.as_str(),
            digits: e.digits,
        })
        .collect();
    generate_migration_uri(&accounts)
        .map_err(|e| SelectionExportError::EncodingFailed(e.to_string()))
}

/// Builds a Google Authenticator `otpauth-migration://` URI from a list of
/// accounts. Returns the URI string ready to encode into a QR code.
///
/// Algorithm strings are mapped to the migration enum: `SHA1`/`SHA256`/`SHA512`
/// (case-insensitive); unknown values fall back to SHA1. Digits accept 6 or 8;
/// other values fall back to 6 — Google Authenticator migration only encodes
/// those two. The migration protobuf has no period field, so any custom period
/// is silently dropped (importers assume 30s).
pub fn generate_migration_uri(accounts: &[MigrationAccount<'_>]) -> Result<String, QrError> {
    let mut payload: Vec<u8> = Vec::new();

    for account in accounts {
        let secret_bytes = crate::secret::decode(account.secret_b32)
            .ok_or_else(|| QrError::InvalidSecret(account.name.to_string()))?;

        let mut otp: Vec<u8> = Vec::new();
        // field 1: secret bytes
        otp.extend(proto_field_bytes(1, &secret_bytes));
        // field 2: name
        otp.extend(proto_field_bytes(2, account.name.as_bytes()));
        // field 3: issuer (skip if empty)
        if !account.issuer.is_empty() {
            otp.extend(proto_field_bytes(3, account.issuer.as_bytes()));
        }
        // field 4: algorithm enum
        otp.extend(proto_field_varint(
            4,
            algorithm_to_migration_enum(account.algorithm),
        ));
        // field 5: digits enum
        otp.extend(proto_field_varint(
            5,
            digits_to_migration_enum(account.digits),
        ));
        // field 6: type = 2 (TOTP)
        otp.extend(proto_field_varint(6, 2));

        // wrap as field 1 of MigrationPayload
        payload.extend(proto_field_bytes(1, &otp));
    }

    // version=1, batch_size=1, batch_index=0
    payload.extend(proto_field_varint(2, 1));
    payload.extend(proto_field_varint(3, 1));
    payload.extend(proto_field_varint(4, 0));

    let b64 = B64.encode(&payload);
    let encoded = b64
        .replace('+', "%2B")
        .replace('/', "%2F")
        .replace('=', "%3D");

    Ok(format!("otpauth-migration://offline?data={encoded}"))
}

/// Generates a demo migration URI containing one account per common OTP variant,
/// useful for testing import across authenticator apps.
pub fn generate_demo_migration_uri() -> Result<String, QrError> {
    // (name, issuer, base32_secret, algorithm, digits, otp_type)
    // algorithm: 1=SHA1  2=SHA256  3=SHA512
    // digits:    1=SIX   2=EIGHT
    // otp_type:  1=HOTP  2=TOTP
    let accounts: &[(&str, &str, &str, u64, u64, u64)] = &[
        (
            "demo@example.com",
            "Demo TOTP SHA1",
            "DEMOSHAONEAAAAAA",
            1,
            1,
            2,
        ),
        (
            "demo@example.com",
            "Demo TOTP SHA256",
            "DEMOSHATWOAAAAAA",
            2,
            1,
            2,
        ),
        (
            "demo@example.com",
            "Demo TOTP SHA512",
            "DEMOSHAFIVAAAAAA",
            3,
            1,
            2,
        ),
        (
            "demo@example.com",
            "Demo TOTP 8-digit",
            "DEMOEIGHTAAAAAAA",
            1,
            2,
            2,
        ),
        (
            "demo2@example.com",
            "Demo HOTP",
            "MFRA22LOMFRA22LO",
            1,
            1,
            1,
        ),
    ];

    let mut payload: Vec<u8> = Vec::new();
    for (name, issuer, secret_b32, algo, digits, otp_type) in accounts {
        let secret_bytes = crate::secret::decode(secret_b32)
            .ok_or_else(|| QrError::InvalidSecret((*name).to_string()))?;

        let mut otp: Vec<u8> = Vec::new();
        otp.extend(proto_field_bytes(1, &secret_bytes));
        otp.extend(proto_field_bytes(2, name.as_bytes()));
        otp.extend(proto_field_bytes(3, issuer.as_bytes()));
        otp.extend(proto_field_varint(4, *algo));
        otp.extend(proto_field_varint(5, *digits));
        otp.extend(proto_field_varint(6, *otp_type));
        payload.extend(proto_field_bytes(1, &otp));
    }
    payload.extend(proto_field_varint(2, 1));
    payload.extend(proto_field_varint(3, 1));
    payload.extend(proto_field_varint(4, 0));

    let b64 = B64.encode(&payload);
    let encoded = b64
        .replace('+', "%2B")
        .replace('/', "%2F")
        .replace('=', "%3D");
    Ok(format!("otpauth-migration://offline?data={encoded}"))
}

fn proto_encode_varint(mut val: u64) -> Vec<u8> {
    let mut buf = Vec::new();
    loop {
        let mut byte = (val & 0x7F) as u8;
        val >>= 7;
        if val != 0 {
            byte |= 0x80;
        }
        buf.push(byte);
        if val == 0 {
            break;
        }
    }
    buf
}

fn algorithm_to_migration_enum(s: &str) -> u64 {
    match crate::totp::canonical_algorithm(s) {
        Some("SHA256") => 2,
        Some("SHA512") => 3,
        _ => 1, // SHA1
    }
}

fn digits_to_migration_enum(n: u8) -> u64 {
    match n {
        8 => 2, // EIGHT
        _ => 1, // SIX
    }
}

fn proto_field_varint(field: u32, val: u64) -> Vec<u8> {
    let tag = (field as u64) << 3;
    let mut buf = proto_encode_varint(tag);
    buf.extend(proto_encode_varint(val));
    buf
}

fn proto_field_bytes(field: u32, data: &[u8]) -> Vec<u8> {
    let tag = ((field as u64) << 3) | 2;
    let mut buf = proto_encode_varint(tag);
    buf.extend(proto_encode_varint(data.len() as u64));
    buf.extend_from_slice(data);
    buf
}

/// The lowest error-correction level holds the most data and draws the fewest
/// modules, which is what a screen needs.
fn encode(data: &str) -> Result<QrCode, QrError> {
    Ok(QrCode::with_error_correction_level(
        data.as_bytes(),
        EcLevel::L,
    )?)
}

/// Renders a string as a QR code into terminal lines using Unicode half-block chars.
pub fn uri_to_qr_lines(data: &str) -> Result<Vec<String>, QrError> {
    let code = encode(data)?;
    let colors = code.to_colors();
    let width = code.width();
    let quiet = 2usize;
    let padded = width + quiet * 2;

    let is_dark = |row: isize, col: isize| -> bool {
        let (r, c) = (row as usize, col as usize);
        if row < 0 || col < 0 || r < quiet || c < quiet || r >= quiet + width || c >= quiet + width
        {
            return false;
        }
        colors[(r - quiet) * width + (c - quiet)] == QrColor::Dark
    };

    let mut lines = Vec::new();
    let mut row = 0isize;
    while row < padded as isize {
        let mut line = String::new();
        for col in 0..padded as isize {
            let top = is_dark(row, col);
            let bot = is_dark(row + 1, col);
            line.push(match (top, bot) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            });
        }
        lines.push(line);
        row += 2;
    }
    Ok(lines)
}

/// Reports on a single resolution pass during a scan. Emitted after each
/// pass completes, so callers (CLI spinner, app progress UI) can surface
/// "pass @ 1920px • 7 found" feedback while the full ladder is still running.
#[derive(Debug, Clone, Copy)]
pub struct ScanProgress {
    /// Width of the image fed to the detector for this pass, in pixels.
    pub pass_width: u32,
    /// Total unique URIs decoded so far across all completed passes for
    /// this image. Monotonically non-decreasing across events.
    pub found: usize,
}

pub fn scan_all_qr_uris(path: &std::path::Path) -> Result<Vec<String>, QrError> {
    scan_all_qr_uris_with_progress(path, |_| {})
}

pub fn scan_all_qr_uris_with_progress<F: FnMut(ScanProgress)>(
    path: &std::path::Path,
    on_progress: F,
) -> Result<Vec<String>, QrError> {
    let raw = image::open(path).map_err(|e| QrError::ImageLoad(e.to_string()))?;
    scan_dynamic_image_with_progress(raw, on_progress)
}

/// Same as `scan_all_qr_uris_with_progress` but operating on an
/// already-decoded image. Used by the zip-import path so callers can
/// scan an image in memory without writing it to a tempfile first.
pub fn scan_dynamic_image_with_progress<F: FnMut(ScanProgress)>(
    raw: image::DynamicImage,
    mut on_progress: F,
) -> Result<Vec<String>, QrError> {
    // The first size is enough for nearly every code of a screenshot. The others are for
    // photos: on pages that are turned, blurred and grainy, they find half as many more. rqrr
    // behaves differently at different sizes: dense codes (long URIs) need enough pixels per
    // module, and very fine pictures carry noise that confuses it. Two sizes in a row without
    // anything new end the search.
    //
    // Cap the highest pass at 3840px even when the source is wider (5K Retina
    // captures are ~5120). At 3840 each 180-CSS-px QR still has ~8 pixels per
    // module — plenty for rqrr — and we avoid the ~3-5× cost of running the
    // detector on a 14M-pixel native image.
    //
    // When the source is wide enough that 1920 is a real resize (not native), try that size
    // with Triangle alongside Lanczos. Lanczos preserves sharper edges but introduces ringing;
    // Triangle is softer with no ringing, and too soft for the smaller sizes, where a module
    // is only 3-4 pixels wide.
    use image::imageops::FilterType;
    let raw_w = raw.width();
    let mut candidates: Vec<(u32, FilterType)> = vec![
        (raw_w.min(3840), FilterType::Lanczos3),
        (1920, FilterType::Lanczos3),
        (1280, FilterType::Lanczos3),
        (960, FilterType::Lanczos3),
    ];
    if raw_w > 1920 {
        candidates.insert(2, (1920, FilterType::Triangle));
    }
    candidates.retain(|(w, _)| *w > 0 && *w <= raw_w);
    candidates.sort_by_key(|c| std::cmp::Reverse(c.0));
    candidates.dedup();

    let mut seen = std::collections::HashSet::new();
    let mut uris: Vec<String> = Vec::new();
    let mut last_count = 0usize;
    let mut unproductive = 0u8;

    for (w, filter) in candidates.iter().copied() {
        let gray = if w == raw_w {
            raw.to_luma8()
        } else {
            let h = (raw.height() as f32 * (w as f32 / raw_w as f32)) as u32;
            raw.resize(w, h, filter).to_luma8()
        };
        scan_into(gray, &mut seen, &mut uris);
        on_progress(ScanProgress {
            pass_width: w,
            found: uris.len(),
        });
        if uris.len() == last_count {
            unproductive += 1;
            if unproductive >= 2 {
                break;
            }
        } else {
            unproductive = 0;
            last_count = uris.len();
        }
    }

    if uris.is_empty() {
        Err(QrError::NoQrFound)
    } else {
        Ok(uris)
    }
}

/// Reads the codes of a picture, erases them and looks again: rqrr can take the marks of
/// neighbouring codes for those of a single one, which hides them all.
fn scan_into(
    mut gray: image::GrayImage,
    seen: &mut std::collections::HashSet<String>,
    uris: &mut Vec<String>,
) {
    let mut read = std::collections::HashSet::new();
    let mut found_more = true;
    while found_more {
        found_more = false;
        for (content, corners) in read_codes(&gray) {
            erase(&mut gray, corners);
            if seen.insert(content.clone()) {
                uris.push(content.clone());
            }
            found_more |= read.insert(content);
        }
    }
}

/// Whether this panic is one that reading a picture recovers from: a program that reports
/// its panics has nothing to say about it.
pub fn recovers_from(panic: &std::panic::PanicHookInfo<'_>) -> bool {
    panic
        .location()
        .is_some_and(|at| at.file().contains("rqrr"))
}

/// None when rqrr panics, as it does on some marks that make no code (WanzenBug/rqrr#54).
fn read_codes(gray: &image::GrayImage) -> Vec<(String, [rqrr::Point; 4])> {
    let read = std::panic::catch_unwind(|| {
        rqrr::PreparedImage::prepare(gray.clone())
            .detect_grids()
            .iter()
            .filter_map(|grid| Some((grid.decode().ok()?.1, grid.bounds)))
            .collect()
    });
    read.unwrap_or_default()
}

/// Paints white the upright rectangle around these corners.
fn erase(gray: &mut image::GrayImage, corners: [rqrr::Point; 4]) {
    let span = |at: [i32; 4], end: u32| {
        let inside = at.map(|v| v.clamp(0, end as i32) as u32);
        inside.iter().copied().min().unwrap_or(0)..inside.iter().copied().max().unwrap_or(0)
    };
    for y in span(corners.map(|p| p.y), gray.height()) {
        for x in span(corners.map(|p| p.x), gray.width()) {
            gray.put_pixel(x, y, image::Luma([255]));
        }
    }
}

/// Encode `data` as a QR code and return the PNG bytes. Used both by
/// `uri_to_qr_png` (write-to-disk) and `uri_to_qr_data_uri` (in-memory
/// data URI for the desktop app).
pub fn uri_to_qr_png_bytes(data: &str) -> Result<Vec<u8>, QrError> {
    use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder, Luma};
    let img = encode(data)?
        .render::<Luma<u8>>()
        .quiet_zone(true)
        .module_dimensions(8, 8)
        .build();
    let mut buf = Vec::new();
    PngEncoder::new(&mut buf)
        .write_image(&img, img.width(), img.height(), ExtendedColorType::L8)
        .map_err(|e| QrError::QrGenerate(e.to_string()))?;
    Ok(buf)
}

pub fn uri_to_qr_png(data: &str, path: &std::path::Path) -> Result<(), QrError> {
    let bytes = uri_to_qr_png_bytes(data)?;
    crate::files::write_private(path, &bytes).map_err(|e| QrError::ImageSave(e.to_string()))
}

/// Build a `data:image/png;base64,…` URI for this otpauth URI's QR
/// code. Lets the desktop app embed QRs in the webview without going
/// through a temp file, and keeps the base64 / data-URI plumbing out
/// of the frontend (it was duplicated three times in commands.rs).
pub fn uri_to_qr_data_uri(data: &str) -> Result<String, QrError> {
    let bytes = uri_to_qr_png_bytes(data)?;
    Ok(format!("data:image/png;base64,{}", B64.encode(&bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_filename_strips_path_separators_and_colons() {
        assert_eq!(sanitize_filename("Issuer:account"), "Issuer_account");
        assert_eq!(sanitize_filename("a/b\\c"), "a_b_c");
        assert_eq!(sanitize_filename("plain"), "plain");
        assert_eq!(sanitize_filename("with space"), "with_space");
        assert_eq!(
            sanitize_filename("dot.kept-and_under"),
            "dot.kept-and_under"
        );
    }
}
