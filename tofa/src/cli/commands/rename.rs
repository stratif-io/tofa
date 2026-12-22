use crate::cli::{find_entry, read_passphrase, CliResult};
use clap::Args;
use std::path::PathBuf;
use tofa_core::Vault;

#[derive(Args)]
pub struct RenameArgs {
    /// Entry id or name (partial match)
    pub id: String,
    /// What to call it from now on
    pub new_name: String,
}

pub fn run(args: RenameArgs, vault_path: PathBuf) -> CliResult {
    let new_name = args.new_name;
    if new_name.trim().is_empty() {
        return Err("New name cannot be empty.".into());
    }
    let pass = read_passphrase("Passphrase: ")?;
    let (_, old_name) = Vault::update(&vault_path, &pass, |vault| {
        if vault.entries().iter().any(|e| e.name == new_name) {
            return Err(format!("\"{new_name}\" already exists.").into());
        }
        let (index, entry) = find_entry(vault, &args.id)?;
        let old_name = entry.name.clone();
        vault.rename_entry(index, new_name.clone());
        Ok::<_, Box<dyn std::error::Error>>(old_name)
    })?;
    println!("Renamed \"{old_name}\" → \"{new_name}\"");
    Ok(())
}
