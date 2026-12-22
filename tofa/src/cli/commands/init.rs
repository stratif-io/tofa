use crate::cli::{choose_passphrase, read_passphrase, CliResult};
use clap::Args;
use std::path::PathBuf;
use tofa_core::Vault;

#[derive(Args)]
pub struct InitArgs {}

pub fn run(_args: InitArgs, vault_path: PathBuf) -> CliResult {
    if vault_path.exists() {
        return Err(format!(
            "Vault already exists at {}. Use 'tofa rekey' to change the passphrase.",
            vault_path.display()
        )
        .into());
    }

    let pass = if std::env::var_os("TOFA_PASSPHRASE").is_some() {
        read_passphrase("")?
    } else {
        choose_passphrase("Passphrase")?
    };
    Vault::create(&vault_path, &pass)?;
    eprintln!("Vault created at {}", vault_path.display());
    Ok(())
}
