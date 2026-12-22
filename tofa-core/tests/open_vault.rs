//! A vault that stays open while other programs may change its file.

use tempfile::TempDir;
use tofa_core::{OpenVault, StoreError, Vault, VaultEntry};

const PASSPHRASE: &str = "correct horse";

/// An open vault that holds one account, and the folder it lives in.
fn open() -> (OpenVault, TempDir) {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("vault.enc");
    let mut vault = OpenVault::create(path, PASSPHRASE.to_string().into()).unwrap();
    add(&mut vault, "AWS").unwrap();
    (vault, folder)
}

fn add(vault: &mut OpenVault, name: &str) -> Result<(), StoreError> {
    vault.change(|vault| {
        vault.add_entry(account(name));
        Ok(())
    })
}

fn account(name: &str) -> VaultEntry {
    VaultEntry::new(name.into(), "JBSWY3DPEHPK3PXP".into(), "2026-01-01".into())
}

fn from_elsewhere(folder: &TempDir) -> OpenVault {
    let path = folder.path().join("vault.enc");
    OpenVault::open(path, PASSPHRASE.to_string().into()).unwrap()
}

fn names(vault: &OpenVault) -> Vec<&str> {
    vault.entries().iter().map(|e| e.name.as_str()).collect()
}

#[test]
fn a_change_is_on_disk_and_in_the_open_vault() {
    let (vault, folder) = open();
    assert_eq!(names(&vault), ["AWS"]);
    assert_eq!(names(&from_elsewhere(&folder)), ["AWS"]);
}

#[test]
fn an_account_added_elsewhere_shows_once_refreshed() {
    let (mut vault, folder) = open();
    add(&mut from_elsewhere(&folder), "GitHub").unwrap();
    assert!(vault.refresh().unwrap());
    assert_eq!(names(&vault), ["AWS", "GitHub"]);
}

#[test]
fn an_account_added_elsewhere_survives_a_change_here() {
    let (mut vault, folder) = open();
    add(&mut from_elsewhere(&folder), "GitHub").unwrap();
    add(&mut vault, "GitLab").unwrap();
    assert_eq!(names(&vault), ["AWS", "GitHub", "GitLab"]);
}

/// Reading a vault takes a key derivation, which is slow on purpose.
#[test]
fn a_vault_nobody_changed_is_not_read_again() {
    let (mut vault, folder) = open();
    assert!(!vault.refresh().unwrap());
    assert!(!from_elsewhere(&folder).refresh().unwrap());
}

#[test]
fn a_passphrase_changed_elsewhere_is_reported() {
    let (mut vault, folder) = open();
    Vault::rekey(&folder.path().join("vault.enc"), PASSPHRASE, "new").unwrap();
    assert!(vault.refresh().unwrap_err().is_wrong_passphrase());
}

/// Nobody wants to be told every second.
#[test]
fn a_file_that_went_missing_is_reported_once() {
    let (mut vault, folder) = open();
    std::fs::remove_file(folder.path().join("vault.enc")).unwrap();
    assert!(vault.refresh().is_err());
    assert!(!vault.refresh().unwrap());
    assert_eq!(names(&vault), ["AWS"]);
}
