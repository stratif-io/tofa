use crate::cli::commands::add::save;
use crate::cli::{read_passphrase, CliResult};
use clap::Args;
use std::path::PathBuf;

#[derive(Args)]
pub struct ImportArgs {
    /// An export of another authenticator, a list of otpauth:// URIs, a picture
    /// of QR codes, or a zip archive of any of these
    pub file: PathBuf,
}

pub fn run(args: ImportArgs, vault_path: PathBuf) -> CliResult {
    let import = tofa_core::import::parse_file(&args.file)?;
    let pass = read_passphrase("Passphrase: ")?;
    let (_, report) = save(import, None, &vault_path, &pass)?;
    println!("{report}");
    Ok(())
}
