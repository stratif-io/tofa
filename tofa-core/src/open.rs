//! A vault that stays open. The TUI and the desktop app show one for minutes or
//! hours, during which another tofa may change the file.

use crate::store::{StoreError, Vault, VaultEntry};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use zeroize::Zeroizing;

#[derive(Clone)]
pub struct OpenVault {
    path: PathBuf,
    passphrase: Zeroizing<String>,
    vault: Vault,
    /// When the file was last written, as far as `vault` goes.
    as_of: Option<SystemTime>,
}

impl OpenVault {
    /// Create an empty vault on disk, where there is none yet.
    pub fn create(path: PathBuf, passphrase: Zeroizing<String>) -> Result<Self, StoreError> {
        let vault = Vault::create(&path, &passphrase)?;
        Ok(Self::new(path, passphrase, vault))
    }

    pub fn open(path: PathBuf, passphrase: Zeroizing<String>) -> Result<Self, StoreError> {
        let vault = Vault::load(&path, &passphrase)?;
        Ok(Self::new(path, passphrase, vault))
    }

    fn new(path: PathBuf, passphrase: Zeroizing<String>, vault: Vault) -> Self {
        Self {
            as_of: vault.as_of,
            path,
            passphrase,
            vault,
        }
    }

    #[must_use]
    pub fn entries(&self) -> &[VaultEntry] {
        self.vault.entries()
    }

    #[must_use]
    pub fn entry(&self, id: &str) -> Option<&VaultEntry> {
        self.vault.entry_by_id(id)
    }

    /// Whether this is the passphrase that opened the vault.
    #[must_use]
    pub fn opens_with(&self, passphrase: &str) -> bool {
        *self.passphrase == passphrase
    }

    /// Read the file again if it was written since, and return whether it was.
    /// When it cannot be read, the vault stays as it was and the next call only
    /// tries again once the file has changed.
    pub fn refresh(&mut self) -> Result<bool, StoreError> {
        let written = last_written(&self.path);
        if written == self.as_of {
            return Ok(false);
        }
        self.as_of = written;
        self.vault = Vault::load(&self.path, &self.passphrase)?;
        Ok(true)
    }

    /// Change the vault on disk, and show it as it is from then on. Nothing
    /// moves when `change` fails. See [`Vault::update`].
    pub fn change<T, E: From<StoreError>>(
        &mut self,
        change: impl FnOnce(&mut Vault) -> Result<T, E>,
    ) -> Result<T, E> {
        let (vault, outcome) = Vault::update(&self.path, &self.passphrase, change)?;
        self.as_of = vault.as_of;
        self.vault = vault;
        Ok(outcome)
    }
}

pub(crate) fn last_written(path: &Path) -> Option<SystemTime> {
    path.metadata().and_then(|file| file.modified()).ok()
}
