//! What the user chose, kept in `tofa-app-settings.json`.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tofa_core::{default_vault_path, expand_home, write_private};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// As it was typed. See [`Settings::vault_file`].
    pub vault_path: String,
    /// `system`, `dark` or `light`.
    pub theme: String,
    /// How long the vault stays open when nobody uses it. `None` is for ever.
    pub lock_after_seconds: Option<u64>,
    pub check_for_updates: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            vault_path: default_vault_path().to_string_lossy().into_owned(),
            theme: "system".to_string(),
            lock_after_seconds: Some(10 * 60),
            check_for_updates: true,
        }
    }
}

impl Settings {
    #[must_use]
    pub fn load() -> Self {
        Self::read(&settings_path())
    }

    fn read(path: &Path) -> Self {
        let json = std::fs::read(path).unwrap_or_default();
        serde_json::from_slice(&json).unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        write_private(&settings_path(), &json).map_err(|e| e.to_string())
    }

    /// The vault these settings point to. A folder stands for the `vault.enc`
    /// it holds, and `~` for the user's home.
    #[must_use]
    pub fn vault_file(&self) -> PathBuf {
        let typed = self.vault_path.trim();
        if typed.is_empty() {
            return default_vault_path();
        }
        let path = expand_home(PathBuf::from(typed));
        if path.is_dir() {
            path.join("vault.enc")
        } else {
            path
        }
    }
}

fn settings_path() -> PathBuf {
    default_vault_path().with_file_name("tofa-app-settings.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> Settings {
        serde_json::from_str(json).unwrap()
    }

    fn pointing_to(vault_path: &str) -> Settings {
        Settings {
            vault_path: vault_path.to_string(),
            ..Settings::default()
        }
    }

    #[test]
    fn settings_from_older_versions_get_the_missing_defaults() {
        let expected = Settings {
            theme: "dark".to_string(),
            lock_after_seconds: Some(600),
            check_for_updates: true,
            ..pointing_to("/tmp/v.enc")
        };
        let old = parse(r#"{ "vault_path": "/tmp/v.enc", "theme": "dark" }"#);
        assert_eq!(old, expected);
    }

    #[test]
    fn no_delay_means_the_vault_never_locks_by_itself() {
        let settings = parse(r#"{ "lock_after_seconds": null }"#);
        assert_eq!(settings.lock_after_seconds, None);
    }

    #[test]
    fn a_chosen_delay_is_kept() {
        let settings = parse(r#"{ "lock_after_seconds": 60 }"#);
        assert_eq!(settings.lock_after_seconds, Some(60));
    }

    /// "Browse…" picks folders, and used to save them as they were.
    #[test]
    fn a_folder_stands_for_the_vault_inside() {
        let folder = std::env::temp_dir();
        let settings = pointing_to(folder.to_str().unwrap());
        assert_eq!(settings.vault_file(), folder.join("vault.enc"));
    }

    #[test]
    fn a_path_may_start_at_home() {
        let home = expand_home(PathBuf::from("~"));
        let settings = pointing_to(" ~/sync/tofa.enc ");
        assert_eq!(settings.vault_file(), home.join("sync/tofa.enc"));
    }

    #[test]
    fn no_path_means_the_usual_one() {
        assert_eq!(pointing_to("").vault_file(), default_vault_path());
    }
}
