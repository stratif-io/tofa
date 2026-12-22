use crate::cli::{unlock, CliResult};
use clap::{Args, ValueEnum};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub enum ExportFormat {
    /// Native tofa JSON (re-importable, preserves all metadata).
    Json,
    /// Plain-text list of `otpauth://` URIs, one per line. Round-trips
    /// through `tofa import <file>.txt` and is what other apps tend to
    /// accept (Ente Auth, Aegis "scan from text", etc.).
    Uris,
}

#[derive(Args)]
pub struct ExportArgs {
    /// Where to write, or `-` for the standard output. Defaults to
    /// `tofa-export-<date>` in the current directory
    #[arg(long, value_name = "PATH")]
    pub output: Option<PathBuf>,
    /// Output format. Defaults to `json` for backwards compatibility.
    #[arg(long, value_enum, default_value_t = ExportFormat::Json)]
    pub format: ExportFormat,
}

pub fn run(args: ExportArgs, vault_path: PathBuf) -> CliResult {
    let (vault, _) = unlock(&vault_path)?;
    let (extension, body) = match args.format {
        ExportFormat::Json => ("json", serde_json::to_string_pretty(vault.entries())?),
        ExportFormat::Uris => ("txt", tofa_core::qr::entries_to_uri_list(vault.entries())),
    };
    let body = Zeroizing::new(body);
    let path = args.output.unwrap_or_else(|| {
        let date = tofa_core::today_iso();
        PathBuf::from(format!("tofa-export-{date}.{extension}"))
    });
    if path == Path::new("-") {
        println!("{}", body.trim_end());
        return Ok(());
    }

    tofa_core::write_private(&path, body.as_bytes())?;
    eprintln!("⚠  This file contains your secrets in plain text.");
    eprintln!("   Store it securely and delete it after use.");
    let count = vault.entries().len();
    println!("{count} account(s) exported to {}", path.display());
    Ok(())
}
