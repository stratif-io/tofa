use crate::cli::{confirm, find_entry, unlock, CliResult};
use clap::Args;
use std::path::PathBuf;
use tofa_core::{StoreError, Vault};

#[derive(Args)]
pub struct RemoveArgs {
    /// Entry id or name (partial match)
    pub id: String,
}

pub fn run(args: RemoveArgs, vault_path: PathBuf) -> CliResult {
    let (vault, pass) = unlock(&vault_path)?;
    let (_, entry) = find_entry(&vault, &args.id)?;

    if !confirm(&format!("Remove \"{}\"?", entry.name))? {
        eprintln!("Aborted.");
        return Ok(());
    }
    Vault::update(&vault_path, &pass, |vault| {
        Ok::<_, StoreError>(vault.remove_by_id(&entry.id))
    })?;
    eprintln!("Removed \"{}\".", entry.name);
    Ok(())
}
