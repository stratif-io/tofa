pub mod camera;
pub mod crypto;
pub mod files;
pub mod import;
pub mod memory;
mod open;
mod percent;
pub mod qr;
pub mod screen;
pub mod secret;
pub mod store;
pub mod totp;

pub use crypto::CryptoError;
pub use files::{default_vault_path, expand_home, write_private};
pub use import::{Import, Skipped};
pub use open::OpenVault;
pub use qr::{
    build_masked_otpauth_uri, build_otpauth_uri, build_selection_uri, generate_demo_migration_uri,
    generate_migration_uri, uri_to_qr_lines, uri_to_qr_png, MigrationAccount, OtpSecret, QrError,
    SelectionExportError,
};
pub use store::{
    today_iso, ImportReport, StoreError, Vault, VaultEntry, DEFAULT_ALGORITHM, DEFAULT_DIGITS,
    DEFAULT_PERIOD,
};
pub use totp::{
    generate_code_at, generate_code_now, seconds_remaining, seconds_remaining_now, TotpError,
};

/// Crate version, surfaced to consumers (e.g. the Mac app's About panel).
///
/// ```
/// assert!(!tofa_core::VERSION.is_empty());
/// assert_eq!(tofa_core::VERSION.split('.').count(), 3);
/// ```
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
