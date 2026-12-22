use crate::cli::{choose_passphrase, read_passphrase, CliResult};
use std::path::PathBuf;
use tofa_core::Vault;
use zeroize::Zeroizing;

pub fn run(vault_path: PathBuf) -> CliResult {
    let current = read_passphrase("Current passphrase: ")?;
    // Checked now rather than after the new one has been typed twice.
    Vault::load(&vault_path, &current)?;

    let new = if let Ok(new) = std::env::var("TOFA_NEW_PASSPHRASE") {
        eprintln!("⚠  New passphrase read from TOFA_NEW_PASSPHRASE.");
        Zeroizing::new(new)
    } else {
        choose_passphrase("New passphrase")?
    };
    Vault::rekey(&vault_path, &current, &new)?;
    eprintln!("Passphrase updated.");
    Ok(())
}
