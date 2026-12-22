use crate::cli::commands::add;
use crate::cli::{unlock, CliResult};
use clap::Args;
use std::path::PathBuf;
use tofa_core::camera::{CameraServer, PATIENCE};

#[derive(Args)]
pub struct CamArgs {
    /// Which camera to use when there are several, starting at 0
    #[arg(long, default_value = "0", value_name = "INDEX")]
    pub camera: u32,
    /// Override the account name (default: derived from QR metadata)
    #[arg(long, value_name = "NAME")]
    pub name: Option<String>,
}

pub fn run(args: CamArgs, vault_path: PathBuf) -> CliResult {
    let (_, pass) = unlock(&vault_path)?;
    let server = CameraServer::bind(args.camera)?;
    let url = server.url()?;

    eprintln!("Opening browser… if it does not open automatically visit:");
    eprintln!("  {url}");
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    // Without it, the address above is still there to be opened by hand.
    let _ = std::process::Command::new(opener).arg(&url).spawn();

    let import = server.wait(PATIENCE)?;
    add::add(import, args.name.as_deref(), &vault_path, &pass)
}
