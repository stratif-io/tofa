use crate::cli::{read_passphrase, CliResult};
use crate::theme::ansi::Paint;
use crate::theme::voice;
use clap::Args;
use std::path::{Path, PathBuf};
use tofa_core::{
    import::{parse_file, parse_input},
    totp::{format_code, generate_code_now, seconds_remaining_now},
    Import, ImportReport, StoreError, Vault,
};

#[derive(Args)]
#[command(group = clap::ArgGroup::new("source").required(true))]
pub struct AddArgs {
    /// Account name (required when using --secret)
    #[arg(long, value_name = "NAME")]
    pub name: Option<String>,
    /// Base32-encoded TOTP secret
    #[arg(long, value_name = "BASE32", group = "source", requires = "name")]
    pub secret: Option<String>,
    /// One or several otpauth:// or otpauth-migration:// URIs
    #[arg(long, value_name = "URI", group = "source")]
    pub uri: Option<String>,
    /// Path to a picture of one or several QR codes
    #[arg(long, value_name = "PATH", group = "source")]
    pub qr: Option<PathBuf>,
}

pub fn run(args: AddArgs, vault_path: PathBuf) -> CliResult {
    let import = match (&args.qr, args.uri.or(args.secret)) {
        (Some(picture), _) => parse_file(picture)?,
        (None, Some(typed)) => parse_input(&typed)?,
        (None, None) => return Err("Provide --secret, --uri, or --qr.".into()),
    };
    let pass = read_passphrase("Passphrase: ")?;
    add(import, args.name.as_deref(), &vault_path, &pass)
}

/// Save accounts that were shown or typed one by one: having it already is then
/// a mistake worth stopping at.
pub fn add(import: Import, name: Option<&str>, path: &Path, pass: &str) -> CliResult {
    let (vault, report) = save(import, name, path, pass)?;
    match &report {
        ImportReport {
            added, duplicates, ..
        } if added.is_empty() && duplicates.len() == 1 => {
            Err(format!("\"{}\" is already in the vault.", duplicates[0]).into())
        }
        ImportReport { added, .. } if added.len() == 1 => {
            println!("{}", Paint::stdout().success(voice::ADDED_OK));
            show_last_code(&vault);
            show_left_out(&report);
            Ok(())
        }
        _ => {
            println!("{report}");
            Ok(())
        }
    }
}

pub fn save(
    import: Import,
    name: Option<&str>,
    path: &Path,
    pass: &str,
) -> Result<(Vault, ImportReport), StoreError> {
    Vault::update(path, pass, |vault| Ok(vault.import(import, name)))
}

/// The code of the account that was just added, to finish its setup with.
pub fn show_last_code(vault: &Vault) {
    let Some(entry) = vault.entries().last() else {
        return;
    };
    let paint = Paint::stdout();
    let code = generate_code_now(entry).unwrap_or_else(|_| "------".into());
    let seconds = seconds_remaining_now(entry);
    println!(
        "{}  {}",
        paint.brand(format_code(&code)),
        paint.muted(format!("({seconds}s)"))
    );
}

fn show_left_out(report: &ImportReport) {
    if !report.skipped.is_empty() {
        println!("{report}");
    }
}
