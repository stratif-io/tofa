use crate::cli::{confirm, unlock, CliResult};
use std::path::PathBuf;
use tofa_core::Vault;

pub fn run(vault_path: PathBuf) -> CliResult {
    unlock(&vault_path)?;
    if !confirm(&format!("Destroy vault at {}?", vault_path.display()))? {
        eprintln!("Aborted.");
        return Ok(());
    }
    Vault::destroy(&vault_path)?;
    eprintln!("Vault destroyed.");
    Ok(())
}
