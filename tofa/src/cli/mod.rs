pub mod commands;

use clap::{Parser, Subcommand};
use rpassword::prompt_password;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use tofa_core::{Vault, VaultEntry};
use zeroize::Zeroizing;

pub type CliResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Parser)]
#[command(
    name = "tofa",
    about = "Eye-candy terminal OTP manager",
    long_about = "tofa manages TOTP codes in an encrypted vault.\n\nRun without arguments to launch the interactive TUI.",
    version,
    arg_required_else_help = false
)]
pub struct Cli {
    /// Path to the vault file (overrides TOFA_VAULT env var)
    #[arg(long, global = true, env = "TOFA_VAULT", value_name = "PATH")]
    pub vault: Option<PathBuf>,

    /// Lock the interactive TUI after this long without a key (0 = never)
    #[arg(
        long,
        env = "TOFA_LOCK_AFTER",
        value_name = "SECONDS",
        default_value_t = 600
    )]
    pub lock_after: u64,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Create a new encrypted vault
    Init(commands::init::InitArgs),
    /// Permanently delete the vault
    Destroy,
    /// List all accounts
    List(commands::list::ListArgs),
    /// Show the current TOTP code for an account
    Code(commands::code::CodeArgs),
    /// Add a new account
    Add(commands::add::AddArgs),
    /// Remove an account
    Remove(commands::remove::RemoveArgs),
    /// Rename an account
    Rename(commands::rename::RenameArgs),
    /// Show or save the QR code of one account, or of all of them
    Qr(commands::qr::QrArgs),
    /// Change the vault passphrase
    Rekey,
    /// Print shell completions
    Completions(commands::completions::CompletionsArgs),
    /// Export all accounts in plain text, as JSON or as otpauth:// URIs
    Export(commands::export::ExportArgs),
    /// Import accounts from a file: the export of another app, or a picture of QR codes
    Import(commands::import::ImportArgs),
    /// Add the accounts whose QR codes are on screen
    Scan(commands::scan::ScanArgs),
    /// Add an account by showing its QR code to the camera
    Cam(commands::cam::CamArgs),
}

pub fn resolve_vault_path(flag: Option<PathBuf>) -> PathBuf {
    flag.map_or_else(tofa_core::default_vault_path, tofa_core::expand_home)
}

pub fn read_passphrase(prompt: &str) -> Result<Zeroizing<String>, Box<dyn std::error::Error>> {
    if let Ok(pass) = std::env::var("TOFA_PASSPHRASE") {
        eprintln!("⚠  Passphrase read from TOFA_PASSPHRASE. Avoid this in production.");
        return Ok(pass.into());
    }
    Ok(prompt_password(prompt)?.into())
}

/// Ask for a passphrase twice, since nobody can recover it from a typo.
pub fn choose_passphrase(prompt: &str) -> Result<Zeroizing<String>, Box<dyn std::error::Error>> {
    let chosen = Zeroizing::new(prompt_password(format!("{prompt}: "))?);
    let again = Zeroizing::new(prompt_password(format!(
        "Confirm {}: ",
        prompt.to_lowercase()
    ))?);
    if chosen != again {
        return Err("Passphrases do not match.".into());
    }
    Ok(chosen)
}

/// Ask for the passphrase and open the vault with it.
pub fn unlock(path: &Path) -> Result<(Vault, Zeroizing<String>), Box<dyn std::error::Error>> {
    let passphrase = read_passphrase("Passphrase: ")?;
    Ok((Vault::load(path, &passphrase)?, passphrase))
}

pub fn confirm(question: &str) -> io::Result<bool> {
    eprint!("{question} [y/N] ");
    io::stderr().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    Ok(answer.trim().eq_ignore_ascii_case("y"))
}

/// The entry that `query` designates: by its id, by its name, or else by the
/// beginning of its id or a part of its name.
pub fn find_entry<'a>(
    vault: &'a Vault,
    query: &str,
) -> Result<(usize, &'a VaultEntry), Box<dyn std::error::Error>> {
    let lower = query.to_lowercase();
    let from_strict_to_loose: [&dyn Fn(&VaultEntry) -> bool; 4] = [
        &|e| e.id == query,
        &|e| e.name == query,
        &|e| e.id.starts_with(query),
        &|e| e.name.to_lowercase().contains(&lower),
    ];
    let entries = || vault.entries().iter().enumerate();
    let matches = from_strict_to_loose
        .iter()
        .map(|designates| entries().filter(|(_, e)| designates(e)).collect::<Vec<_>>())
        .find(|matches| !matches.is_empty())
        .unwrap_or_default();
    match matches[..] {
        [] => Err(format!("no account matching \"{query}\".").into()),
        [found] => Ok(found),
        _ => {
            let list: String = matches
                .iter()
                .map(|(_, e)| format!("  {} (id: {})\n", e.name, e.id))
                .collect();
            Err(format!(
                "\"{query}\" matches multiple accounts:\n{list}Use the full id to disambiguate."
            )
            .into())
        }
    }
}

pub fn dispatch(cmd: Commands, vault_flag: Option<PathBuf>) -> CliResult {
    let vault_path = resolve_vault_path(vault_flag);
    let needs_vault = !matches!(cmd, Commands::Init(_) | Commands::Completions(_));
    if needs_vault && !vault_path.exists() {
        return Err(format!(
            "no vault at {}. Run 'tofa init' to create one.",
            vault_path.display()
        )
        .into());
    }
    match cmd {
        Commands::Init(args) => commands::init::run(args, vault_path),
        Commands::Destroy => commands::destroy::run(vault_path),
        Commands::List(args) => commands::list::run(args, vault_path),
        Commands::Code(args) => commands::code::run(args, vault_path),
        Commands::Add(args) => commands::add::run(args, vault_path),
        Commands::Remove(args) => commands::remove::run(args, vault_path),
        Commands::Rename(args) => commands::rename::run(args, vault_path),
        Commands::Qr(args) => commands::qr::run(args, vault_path),
        Commands::Rekey => commands::rekey::run(vault_path),
        Commands::Completions(args) => commands::completions::run(args),
        Commands::Export(args) => commands::export::run(args, vault_path),
        Commands::Import(args) => commands::import::run(args, vault_path),
        Commands::Scan(args) => commands::scan::run(args, vault_path),
        Commands::Cam(args) => commands::cam::run(args, vault_path),
    }
}
