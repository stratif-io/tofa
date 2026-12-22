//! The open vault, and for how long it stays so.

use crate::settings::Settings;
use std::time::{Duration, SystemTime};
use tofa_core::OpenVault;

pub struct AppState {
    pub settings: Settings,
    vault: Option<OpenVault>,
    /// By the clock rather than an `Instant`, which stops while the Mac sleeps.
    last_used: SystemTime,
}

impl AppState {
    #[must_use]
    pub fn new(settings: Settings) -> Self {
        Self {
            settings,
            vault: None,
            last_used: SystemTime::UNIX_EPOCH,
        }
    }

    pub fn unlock(&mut self, vault: OpenVault, now: SystemTime) {
        self.vault = Some(vault);
        self.last_used = now;
    }

    /// Forget the vault. Returns whether there was anything to forget.
    pub fn lock(&mut self) -> bool {
        self.vault.take().is_some()
    }

    /// The open vault, if any.
    pub fn vault(&mut self) -> Option<&mut OpenVault> {
        self.vault.as_mut()
    }

    /// Somebody is using the app.
    pub fn touch(&mut self, now: SystemTime) {
        self.last_used = now;
    }

    /// Lock the vault if nobody used it for long enough. Returns whether it did.
    pub fn lock_if_idle(&mut self, now: SystemTime) -> bool {
        let idle = now.duration_since(self.last_used).unwrap_or_default();
        let limit = self.settings.lock_after_seconds.map(Duration::from_secs);
        limit.is_some_and(|limit| idle >= limit) && self.lock()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: Duration = Duration::from_secs(60);

    /// A vault opened at `UNIX_EPOCH`, which locks after `lock_after_seconds`.
    fn open(lock_after_seconds: Option<u64>) -> AppState {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("vault.enc");
        let vault = OpenVault::create(path, "passphrase".to_string().into()).unwrap();
        let mut state = AppState::new(Settings {
            lock_after_seconds,
            ..Settings::default()
        });
        state.unlock(vault, SystemTime::UNIX_EPOCH);
        state
    }

    fn at(minutes: u32) -> SystemTime {
        SystemTime::UNIX_EPOCH + minutes * MINUTE
    }

    #[test]
    fn a_vault_left_alone_locks() {
        let mut state = open(Some(600));
        assert!(state.lock_if_idle(at(10)));
        assert!(state.vault().is_none());
    }

    #[test]
    fn a_vault_in_use_stays_open() {
        let mut state = open(Some(600));
        state.touch(at(9));
        assert!(!state.lock_if_idle(at(18)));
        assert!(state.vault().is_some());
    }

    #[test]
    fn a_vault_told_never_to_lock_stays_open() {
        let mut state = open(None);
        assert!(!state.lock_if_idle(at(100_000)));
        assert!(state.vault().is_some());
    }

    /// The page and the tray are told each time, and once is enough.
    #[test]
    fn a_locked_vault_does_not_lock_again() {
        let mut state = open(Some(600));
        state.lock();
        assert!(!state.lock_if_idle(at(10)));
    }
}
