use crate::crypto::{decrypt, encrypt, CryptoError, Format};
use crate::files;
use crate::import::{Import, Skipped};
use crate::open::last_written;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use thiserror::Error;
use zeroize::{Zeroize, Zeroizing};

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum StoreError {
    #[error(transparent)]
    Crypto(#[from] CryptoError),
    #[error("could not access the vault: {0}")]
    Io(#[from] std::io::Error),
    #[error("the vault opened but could not be read: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("there is already a vault at {}", .0.display())]
    AlreadyExists(PathBuf),
    #[error("the passphrase cannot be empty")]
    EmptyPassphrase,
}

impl StoreError {
    /// Whether another passphrase could be the answer.
    #[must_use]
    pub fn is_wrong_passphrase(&self) -> bool {
        matches!(self, Self::Crypto(CryptoError::Decrypt))
    }
}

impl From<StoreError> for String {
    fn from(error: StoreError) -> Self {
        error.to_string()
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultEntry {
    /// Stable unique identifier: `{name}@{unix_ts}` or `{name}@{unix_ts}#{n}` on collision.
    #[serde(default)]
    pub id: String,
    pub name: String,
    pub secret: String,
    pub created_at: String,
    #[serde(default = "default_period")]
    pub period: u32,
    #[serde(default = "default_digits")]
    pub digits: u8,
    #[serde(default = "default_algorithm")]
    pub algorithm: String,
}

/// Default TOTP period (seconds) used when an import or paste doesn't
/// specify one. Matches RFC 6238's default and Google Authenticator's
/// migration protobuf, which has no period field.
pub const DEFAULT_PERIOD: u32 = 30;

/// Default TOTP digit count used when an import or paste doesn't
/// specify one. RFC 6238 default; 8 is the only other widely-supported
/// alternative.
pub const DEFAULT_DIGITS: u8 = 6;

/// Default TOTP algorithm used when an import or paste doesn't specify
/// one. Every authenticator we've seen defaults to SHA1; the migration
/// protobuf encodes 1 = SHA1.
pub const DEFAULT_ALGORITHM: &str = "SHA1";

/// Today's date, `2026-01-31`, as `VaultEntry::created_at` expects it. Use
/// this everywhere a new entry is being added so the field is shaped
/// the same way regardless of which surface (CLI / TUI / app) created
/// the entry.
#[must_use]
pub fn today_iso() -> String {
    jiff::ZonedDateTime::now().date().to_string()
}

fn default_period() -> u32 {
    DEFAULT_PERIOD
}
fn default_digits() -> u8 {
    DEFAULT_DIGITS
}
fn default_algorithm() -> String {
    DEFAULT_ALGORITHM.to_string()
}

impl Drop for VaultEntry {
    fn drop(&mut self) {
        self.secret.zeroize();
    }
}

impl std::fmt::Debug for VaultEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VaultEntry")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("secret", &"[hidden]")
            .field("created_at", &self.created_at)
            .field("period", &self.period)
            .field("digits", &self.digits)
            .field("algorithm", &self.algorithm)
            .finish()
    }
}

impl VaultEntry {
    #[must_use]
    pub fn new(name: String, secret: String, created_at: String) -> Self {
        Self {
            id: String::new(),
            name,
            secret,
            created_at,
            period: DEFAULT_PERIOD,
            digits: DEFAULT_DIGITS,
            algorithm: DEFAULT_ALGORITHM.to_string(),
        }
    }
}

/// The version of the JSON inside the file. An older tofa would drop what it
/// does not know when it saves, so it must refuse anything newer.
const DATA_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct VaultData {
    version: u32,
    entries: Vec<VaultEntry>,
}

#[derive(Clone, Debug)]
pub struct Vault {
    data: VaultData,
    format: Format,
    /// When the file was written that holds just this. Taken before reading it,
    /// or before letting go of the lock, so that no later change goes unseen.
    pub(crate) as_of: Option<SystemTime>,
}

impl Default for Vault {
    fn default() -> Self {
        Self::new()
    }
}

/// What became of an [`Import`] once it reached the vault.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct ImportReport {
    pub added: Vec<String>,
    /// Accounts the vault already held.
    pub duplicates: Vec<String>,
    /// Accounts tofa cannot use.
    pub skipped: Vec<Skipped>,
}

impl std::fmt::Display for ImportReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Imported {} account(s).", self.added.len())?;
        if !self.duplicates.is_empty() {
            write!(f, " Skipped {} duplicate(s).", self.duplicates.len())?;
        }
        if !self.skipped.is_empty() {
            let left_out = crate::import::list(&self.skipped);
            write!(f, " Left out {}: {left_out}.", self.skipped.len())?;
        }
        Ok(())
    }
}

impl Vault {
    #[must_use]
    pub fn new() -> Self {
        Self {
            data: VaultData {
                version: DATA_VERSION,
                entries: Vec::new(),
            },
            format: Format::default(),
            as_of: None,
        }
    }

    /// Create an empty vault on disk, where there is none yet.
    pub fn create(path: &Path, passphrase: &str) -> Result<Self, StoreError> {
        check_passphrase(passphrase)?;
        let _lock = lock(path)?;
        if path.exists() {
            return Err(StoreError::AlreadyExists(path.to_path_buf()));
        }
        let mut vault = Self::new();
        vault.save(path, passphrase)?;
        vault.as_of = last_written(path);
        Ok(vault)
    }

    pub fn load(path: &Path, passphrase: &str) -> Result<Self, StoreError> {
        let as_of = last_written(path);
        let blob = std::fs::read(path)?;
        let (plaintext, format) = decrypt(passphrase, &blob)?;
        let data: VaultData = serde_json::from_slice(&plaintext)?;
        if data.version > DATA_VERSION {
            return Err(CryptoError::TooRecent.into());
        }
        let mut vault = Self {
            data,
            format,
            as_of,
        };
        vault.name_old_entries();
        Ok(vault)
    }

    /// Change the vault on disk, and return it as it now is.
    ///
    /// The terminal and the desktop app may have the same vault open. So the
    /// file is read again and written back under a lock: whatever another tofa
    /// saved in the meantime is kept. Nothing is written when `change` fails.
    pub fn update<T, E: From<StoreError>>(
        path: &Path,
        passphrase: &str,
        change: impl FnOnce(&mut Self) -> Result<T, E>,
    ) -> Result<(Self, T), E> {
        let _lock = lock(path)?;
        let mut vault = Self::load(path, passphrase)?;
        let outcome = change(&mut vault)?;
        vault.save(path, passphrase)?;
        vault.as_of = last_written(path);
        Ok((vault, outcome))
    }

    /// Change the passphrase. The file moves to the latest format on the way.
    pub fn rekey(path: &Path, current: &str, new: &str) -> Result<(), StoreError> {
        check_passphrase(new)?;
        let _lock = lock(path)?;
        let mut vault = Self::load(path, current)?;
        vault.format = Format::default();
        vault.save(path, new)
    }

    /// Delete the vault for good: the file itself, not just a link to it.
    pub fn destroy(path: &Path) -> Result<(), StoreError> {
        let lock = lock_path(path);
        std::fs::remove_file(files::follow_link(path))?;
        for leftover in [path, &lock] {
            let _ = std::fs::remove_file(leftover);
        }
        Ok(())
    }

    /// Write this vault over whatever the file holds. To change a vault that
    /// already exists, use [`Vault::update`].
    pub fn save(&self, path: &Path, passphrase: &str) -> Result<(), StoreError> {
        // Large enough from the start: a buffer that grows leaves copies of the
        // secrets behind.
        let size = 256 + 512 * self.data.entries.len();
        let mut plaintext = Zeroizing::new(Vec::with_capacity(size));
        serde_json::to_writer(&mut *plaintext, &self.data)?;
        files::write_private(path, &encrypt(self.format, passphrase, &plaintext)?)?;
        Ok(())
    }

    /// Entries written before ids existed have none, and could not be told
    /// apart. The one they get here depends only on what the file holds, so it
    /// stays the same until the vault is next saved.
    fn name_old_entries(&mut self) {
        for index in 0..self.data.entries.len() {
            let entry = &self.data.entries[index];
            if entry.id.is_empty() {
                let base = format!("{}@{}", entry.name, entry.created_at);
                self.data.entries[index].id = self.unused_id(base);
            }
        }
    }

    /// Add every account of `import` that the vault does not hold yet. `name`
    /// replaces the name found in the source, when there is a single account.
    pub fn import(&mut self, import: Import, name: Option<&str>) -> ImportReport {
        let name = name.filter(|_| import.accounts.len() == 1);
        let mut report = ImportReport {
            skipped: import.skipped,
            ..ImportReport::default()
        };
        for account in import.accounts {
            let name = name.map_or_else(|| account.meta.derive_name(), str::to_string);
            if self.add_entry_if_unique(account.into_vault_entry(name.clone(), today_iso())) {
                report.added.push(name);
            } else {
                report.duplicates.push(name);
            }
        }
        report
    }

    pub fn add_entry(&mut self, mut entry: VaultEntry) {
        entry.id = self.generate_id(&entry.name);
        self.data.entries.push(entry);
    }

    /// Add `entry` to the vault unless an existing entry already
    /// matches both `name` and `secret`. Returns `true` if it was
    /// inserted, `false` if it was a duplicate. Single source of
    /// truth for the dedup rule used by every import surface (CLI,
    /// TUI, desktop app drop / picker / paste).
    ///
    /// Why `(name, secret)` and not one or the other:
    /// - Same name, different secret → user rotated the OTP and
    ///   wants both rows until the new one is verified.
    /// - Same secret, different name → user filed the same account
    ///   under two labels intentionally.
    ///
    /// Both are kept; only an exact duplicate is dropped.
    pub fn add_entry_if_unique(&mut self, entry: VaultEntry) -> bool {
        if self
            .data
            .entries
            .iter()
            .any(|e| e.name == entry.name && same_secret(&e.secret, &entry.secret))
        {
            return false;
        }
        self.add_entry(entry);
        true
    }

    fn generate_id(&self, name: &str) -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        self.unused_id(format!("{name}@{ts}"))
    }

    /// `base`, or `base#2`, `base#3`… when it is taken.
    fn unused_id(&self, base: String) -> String {
        let taken = |id: &str| self.data.entries.iter().any(|e| e.id == id);
        if !taken(&base) {
            return base;
        }
        (2..)
            .map(|n| format!("{base}#{n}"))
            .find(|id| !taken(id))
            .expect("there are more numbers than entries")
    }

    pub fn remove_entry(&mut self, index: usize) {
        if index < self.data.entries.len() {
            self.data.entries.remove(index);
        }
    }

    pub fn remove_by_id(&mut self, id: &str) -> bool {
        if let Some(idx) = self.data.entries.iter().position(|e| e.id == id) {
            self.data.entries.remove(idx);
            true
        } else {
            false
        }
    }

    #[must_use]
    pub fn entry_by_id(&self, id: &str) -> Option<&VaultEntry> {
        self.data.entries.iter().find(|e| e.id == id)
    }

    pub fn rename_entry(&mut self, index: usize, new_name: String) {
        if let Some(entry) = self.data.entries.get_mut(index) {
            entry.name = new_name;
        }
    }

    #[must_use]
    pub fn entries(&self) -> &[VaultEntry] {
        &self.data.entries
    }
}

fn check_passphrase(passphrase: &str) -> Result<(), StoreError> {
    if passphrase.trim().is_empty() {
        return Err(StoreError::EmptyPassphrase);
    }
    Ok(())
}

/// Two spellings of one secret: older versions stored it as it was given.
fn same_secret(a: &str, b: &str) -> bool {
    a == b || (crate::secret::normalize(a).is_some_and(|a| Some(a) == crate::secret::normalize(b)))
}

/// `vault.enc.lock`, next to the vault itself. The vault cannot carry its own
/// lock, since saving replaces the file.
fn lock_path(vault: &Path) -> PathBuf {
    let mut path = files::follow_link(vault).into_os_string();
    path.push(".lock");
    path.into()
}

/// Wait until no other tofa is changing this vault. The lock is released when
/// the returned file is dropped, or when the process dies.
fn lock(vault: &Path) -> Result<std::fs::File, StoreError> {
    let path = lock_path(vault);
    if let Some(folder) = path.parent().filter(|f| *f != Path::new("")) {
        files::create_private_folder(folder)?;
    }
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)?;
    // Some network drives have no locks. Most refuse, each with its own error,
    // and WebDAV on macOS pretends. Going on is what tofa always did.
    while file
        .lock()
        .is_err_and(|e| e.kind() == std::io::ErrorKind::Interrupted)
    {}
    Ok(file)
}
