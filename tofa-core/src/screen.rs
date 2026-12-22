//! Reading the QR codes that are on screen.
//!
//! The cross-platform screenshot crates bring the whole desktop graphics stack
//! with them. The tools that come with the system are enough for a still
//! picture.

use crate::import::{parse_qr_contents, Import};
use crate::qr::{scan_all_qr_uris_with_progress, QrError};
use std::path::{Path, PathBuf};

/// Pictures of every screen. They may show anything, so they are kept where
/// nobody else can look, and deleted when this is dropped.
pub struct Capture {
    pictures: Vec<PathBuf>,
    _folder: tempfile::TempDir,
}

impl Capture {
    pub fn take() -> Result<Self, String> {
        let folder = tempfile::tempdir().map_err(|e| e.to_string())?;
        Ok(Self {
            pictures: take_pictures(folder.path())?,
            _folder: folder,
        })
    }

    /// The accounts on screen. A large screen can take a while, so `progress`
    /// is told about each step.
    pub fn read(&self, mut progress: impl FnMut(String)) -> Result<Import, String> {
        let mut contents: Vec<String> = Vec::new();
        for (index, picture) in self.pictures.iter().enumerate() {
            let screen = match self.pictures.len() {
                1 => String::new(),
                all => format!("screen {}/{all} • ", index + 1),
            };
            let before = contents.len();
            let found = scan_all_qr_uris_with_progress(picture, |pass| {
                let found = before + pass.found;
                progress(format!(
                    "{screen}pass @ {}px • {found} found",
                    pass.pass_width
                ));
            });
            match found {
                Ok(found) => contents.extend(found),
                Err(QrError::NoQrFound) => {}
                Err(error) => return Err(error.to_string()),
            }
        }
        if contents.is_empty() {
            return Err("No QR code found on screen.".to_string());
        }
        contents.sort();
        contents.dedup();
        parse_qr_contents(&contents)
    }
}

/// Run `tool` with these options and the path of the picture to write.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn wrote_picture(tool: &str, options: &[&str], picture: &Path) -> bool {
    use std::process::{Command, Stdio};

    Command::new(tool)
        .args(options)
        .arg(picture)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
        && picture.exists()
}

/// `screencapture` takes one display at a time, and fails past the last one.
#[cfg(target_os = "macos")]
fn take_pictures(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let pictures: Vec<PathBuf> = (1..)
        .map(|display| (display, folder.join(format!("{display}.png"))))
        .take_while(|(display, picture)| {
            let options = ["-x", "-t", "png", "-D", &display.to_string()];
            wrote_picture("screencapture", &options, picture)
        })
        .map(|(_, picture)| picture)
        .collect();
    if pictures.is_empty() {
        return Err("Could not take a picture of the screen.".to_string());
    }
    Ok(pictures)
}

/// These put every screen in one picture.
#[cfg(target_os = "linux")]
fn take_pictures(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let picture = folder.join("screens.png");
    let wayland = std::env::var("XDG_SESSION_TYPE").is_ok_and(|kind| kind == "wayland")
        || std::env::var_os("WAYLAND_DISPLAY").is_some();
    let (done, tools) = if wayland {
        (wrote_picture("grim", &[], &picture), "grim")
    } else {
        let done = wrote_picture("scrot", &["-m"], &picture)
            || wrote_picture("gnome-screenshot", &["-f"], &picture);
        (done, "scrot or gnome-screenshot")
    };
    if !done {
        return Err(format!(
            "Could not take a picture of the screen: install {tools}."
        ));
    }
    Ok(vec![picture])
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn take_pictures(_: &Path) -> Result<Vec<PathBuf>, String> {
    Err("Reading the screen is not supported on this platform.".to_string())
}
