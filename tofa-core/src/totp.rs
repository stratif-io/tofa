use crate::memory::leaving_no_trace;
use crate::store::VaultEntry;
use std::ops::RangeInclusive;
use thiserror::Error;
use totp_rs::{Algorithm, Builder};

/// Code lengths tofa can compute. RFC 4226 asks for 6 to 8, some services use
/// fewer, and past 9 the code no longer fits the 31 bits it is taken from.
pub const DIGITS: RangeInclusive<u8> = 4..=9;

/// Code lifetimes tofa can compute, in seconds.
pub const PERIODS: RangeInclusive<u32> = 1..=86_400;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum TotpError {
    #[error("the secret is not valid Base32")]
    InvalidSecret,
    #[error("codes of {0} digits are not supported")]
    UnsupportedDigits(u8),
    #[error("codes that last {0} seconds are not supported")]
    UnsupportedPeriod(u32),
    #[error("unsupported algorithm: {0}")]
    UnsupportedAlgorithm(String),
}

/// The one spelling tofa stores for an algorithm that exports also write
/// `sha-1` or `HmacSHA1`. `None` when tofa cannot compute it.
#[must_use]
pub fn canonical_algorithm(raw: &str) -> Option<&'static str> {
    let name = raw.trim().to_ascii_uppercase().replace(['-', '_'], "");
    ["SHA1", "SHA256", "SHA512"]
        .into_iter()
        .find(|known| *known == name.strip_prefix("HMAC").unwrap_or(&name))
}

fn parse_algorithm(raw: &str) -> Result<Algorithm, TotpError> {
    match canonical_algorithm(raw) {
        Some("SHA1") => Ok(Algorithm::SHA1),
        Some("SHA256") => Ok(Algorithm::SHA256),
        Some("SHA512") => Ok(Algorithm::SHA512),
        _ => Err(TotpError::UnsupportedAlgorithm(raw.to_string())),
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Generate a TOTP code for the given entry at a specific Unix timestamp.
pub fn generate_code_at(entry: &VaultEntry, timestamp: u64) -> Result<String, TotpError> {
    if !DIGITS.contains(&entry.digits) {
        return Err(TotpError::UnsupportedDigits(entry.digits));
    }
    if !PERIODS.contains(&entry.period) {
        return Err(TotpError::UnsupportedPeriod(entry.period));
    }
    let algo = parse_algorithm(&entry.algorithm)?;
    leaving_no_trace(|| {
        let key = crate::secret::decode(&entry.secret).ok_or(TotpError::InvalidSecret)?;
        // build_noncompliant skips the ≥128-bit check so short GA export secrets work
        let totp = Builder::new()
            .with_algorithm(algo)
            .with_digits(entry.digits)
            .with_step_duration(entry.period.into())
            .with_secret(key.as_slice())
            .build_noncompliant();
        Ok(totp.generate(timestamp).to_string())
    })
}

/// Generate a TOTP code for the given entry using the current system time.
pub fn generate_code_now(entry: &VaultEntry) -> Result<String, TotpError> {
    generate_code_at(entry, now_secs())
}

/// Format a raw TOTP code with a space in the middle.
/// 6 digits → "XXX XXX", 8 digits → "XXXX XXXX", others → as-is.
#[must_use]
pub fn format_code(raw: &str) -> String {
    match raw.len() {
        6 => format!("{} {}", &raw[..3], &raw[3..]),
        8 => format!("{} {}", &raw[..4], &raw[4..]),
        _ => raw.to_string(),
    }
}

/// Format a masked placeholder matching the entry's digit count.
#[must_use]
pub fn mask_code(entry: &VaultEntry) -> &'static str {
    if entry.digits == 8 {
        "•••• ••••"
    } else {
        "••• •••"
    }
}

/// Seconds remaining in the entry's TOTP window at a specific timestamp.
/// An entry with a period of zero has no window, hence no time left.
#[must_use]
pub fn seconds_remaining(entry: &VaultEntry, timestamp: u64) -> u64 {
    let period = u64::from(entry.period);
    timestamp
        .checked_rem(period)
        .map_or(0, |elapsed| period - elapsed)
}

/// Seconds remaining in the entry's TOTP window using the current system time.
#[must_use]
pub fn seconds_remaining_now(entry: &VaultEntry) -> u64 {
    seconds_remaining(entry, now_secs())
}
