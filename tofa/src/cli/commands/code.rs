use crate::cli::{find_entry, unlock, CliResult};
use crate::clipboard;
use crate::theme::ansi::Paint;
use crate::theme::voice;
use clap::Args;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;
use tofa_core::{
    store::VaultEntry,
    totp::{format_code, generate_code_now, seconds_remaining_now},
};

#[derive(Args)]
pub struct CodeArgs {
    /// Entry id or name (partial match)
    pub name: String,
    /// Output bare digits without space (for scripting)
    #[arg(long)]
    pub raw: bool,
    /// Copy to clipboard (the code by default; the otpauth:// URI when --uri is set)
    #[arg(long)]
    pub copy: bool,
    /// Refresh every second until Ctrl+C
    #[arg(long)]
    pub watch: bool,
    /// Print/copy the entry's `otpauth://` URI instead of the current code.
    /// Useful for moving an account to another authenticator app or
    /// piping into `tofa add --uri`.
    #[arg(long)]
    pub uri: bool,
}

pub fn run(args: CodeArgs, vault_path: PathBuf) -> CliResult {
    let (vault, _) = unlock(&vault_path)?;
    let (_, entry) = find_entry(&vault, &args.name)?;

    if args.watch && !args.uri {
        return watch_loop(entry);
    }
    let (shown, copied) = if args.uri {
        let uri = tofa_core::qr::build_otpauth_uri(entry);
        (uri.clone(), uri)
    } else {
        let code = generate_code_now(entry)?;
        let shown = if args.raw {
            code.clone()
        } else {
            Paint::stdout().brand(format_code(&code))
        };
        (shown, code)
    };
    println!("{shown}");
    if args.copy {
        copy_to_clipboard(&copied, &args.name);
    }
    Ok(())
}

fn copy_to_clipboard(payload: &str, account: &str) {
    let paint = Paint::stderr();
    let outcome = if clipboard::copy(payload) {
        paint.success(voice::COPIED.replace("{account}", account))
    } else {
        paint.danger("Clipboard unavailable.")
    };
    eprintln!("{outcome}");
}

fn watch_loop(entry: &VaultEntry) -> CliResult {
    const BAR: usize = 20;
    loop {
        let code = generate_code_now(entry)?;
        let secs = seconds_remaining_now(entry);
        let filled = ((secs as usize * BAR) / entry.period as usize).min(BAR);
        let bar = format!("{}{}", "█".repeat(filled), "░".repeat(BAR - filled));
        let line = format!("{}   {}   {bar}   {secs}s", entry.name, format_code(&code));
        print!("\r\x1b[K{}", Paint::stdout().timer(secs, line));
        std::io::stdout().flush()?;
        std::thread::sleep(Duration::from_secs(1));
    }
}
