//! Copying to the clipboard, and keeping it there until it is pasted.

#[cfg(target_os = "linux")]
pub use linux::{copy, hold, HOLD};

/// Put `text` in the clipboard, and tell whether it could.
#[cfg(not(target_os = "linux"))]
#[must_use]
pub fn copy(text: &str) -> bool {
    arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.set_text(text))
        .is_ok()
}

/// On Linux nothing keeps the clipboard but the program that filled it: once it
/// ends, there is nothing left to paste. So this leaves a second `tofa` behind,
/// as `xclip` and `wl-copy` do.
#[cfg(target_os = "linux")]
mod linux {
    use arboard::{Clipboard, SetExtLinux};
    use std::error::Error;
    use std::io::{self, Read, Write};
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::thread;
    use std::time::Duration;
    use zeroize::Zeroizing;

    /// The argument that starts `tofa` as the one that holds the clipboard.
    pub const HOLD: &str = "__hold-clipboard";

    /// Secrets have no reason to stay longer.
    const HELD_FOR: Duration = Duration::from_secs(10 * 60);

    /// What the holder says once the text can be pasted.
    const READY: &[u8] = b"ready\n";

    /// Put `text` in the clipboard, and tell whether it could.
    #[must_use]
    pub fn copy(text: &str) -> bool {
        start_holder(text).is_ok()
    }

    fn start_holder(text: &str) -> io::Result<()> {
        // This path still works when tofa was updated since it started.
        let mut holder = Command::new("/proc/self/exe")
            .arg0("tofa")
            .arg(HOLD)
            .current_dir("/")
            .process_group(0) // Ctrl+C in this terminal is not meant for it.
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let (stdin, stdout) = (holder.stdin.take(), holder.stdout.take());
        thread::spawn(move || holder.wait());

        // Not an argument, which other users could read.
        stdin.unwrap().write_all(text.as_bytes())?;
        stdout.unwrap().read_exact(&mut [0; READY.len()])
    }

    /// Hold the clipboard with what comes from stdin, until something else is
    /// copied.
    pub fn hold() -> Result<(), Box<dyn Error>> {
        // Or it would go by the name of "exe" in the list of processes.
        let _ = std::fs::write("/proc/self/comm", "tofa");

        let mut text = Zeroizing::new(String::new());
        io::stdin().read_to_string(&mut text)?;
        let mut clipboard = Clipboard::new()?;
        clipboard.set_text(text.as_str())?;
        io::stdout().write_all(READY)?;

        thread::spawn(|| {
            thread::sleep(HELD_FOR);
            std::process::exit(0);
        });
        clipboard.set().wait().text(text.as_str())?;
        Ok(())
    }
}
