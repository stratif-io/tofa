use crate::cli::commands::add::{save, show_last_code};
use crate::cli::{unlock, CliResult};
use clap::Args;
use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tofa_core::screen::Capture;

/// Tells people who look at a terminal that something is going on. The message
/// can change without stopping the animation, and the line is cleared at the
/// end, even when an error cuts the work short.
struct Spinner {
    message: Arc<Mutex<String>>,
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Spinner {
    fn start(message: &str) -> Self {
        let message = Arc::new(Mutex::new(message.to_string()));
        let stop = Arc::new(AtomicBool::new(false));
        let handle = std::io::stderr().is_terminal().then(|| {
            let (message, stop) = (Arc::clone(&message), Arc::clone(&stop));
            std::thread::spawn(move || Self::spin(&message, &stop))
        });
        Self {
            message,
            stop,
            handle,
        }
    }

    fn spin(message: &Mutex<String>, stop: &AtomicBool) {
        for frame in "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏".chars().cycle() {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            let message = message.lock().map(|m| m.clone()).unwrap_or_default();
            // \x1b[2K clears the whole line so a shorter new message
            // doesn't leave trailing characters from a longer one.
            eprint!("\r\x1b[2K{frame} {message}");
            let _ = std::io::stderr().flush();
            std::thread::sleep(Duration::from_millis(80));
        }
        eprint!("\r\x1b[2K");
        let _ = std::io::stderr().flush();
    }

    fn say(&self, message: String) {
        if let Ok(mut current) = self.message.lock() {
            *current = message;
        }
    }
}

impl Drop for Spinner {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

#[derive(Args)]
pub struct ScanArgs {
    /// Override the account name (only applied when exactly one entry is found)
    #[arg(long, value_name = "NAME")]
    pub name: Option<String>,
}

pub fn run(args: ScanArgs, vault_path: PathBuf) -> CliResult {
    let (_, pass) = unlock(&vault_path)?;
    let import = {
        let spinner = Spinner::start("Capturing screens…");
        let capture = Capture::take()?;
        spinner.say("Scanning for QR codes…".to_string());
        capture.read(|step| spinner.say(step))?
    };
    let (vault, report) = save(import, args.name.as_deref(), &vault_path, &pass)?;
    println!("{report}");
    if report.added.len() == 1 {
        show_last_code(&vault);
    }
    eprintln!("If a QR code is missing, zoom in on it and scan again.");
    Ok(())
}
