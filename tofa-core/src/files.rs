//! Files that hold secrets, and where to find them.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Where the vault lives unless told otherwise.
#[must_use]
pub fn default_vault_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("tofa")
        .join("vault.enc")
}

/// `~/vault.enc` as a shell would read it. Settings and environment variables
/// never went through one.
#[must_use]
pub fn expand_home(path: PathBuf) -> PathBuf {
    match (path.strip_prefix("~"), dirs::home_dir()) {
        (Ok(rest), Some(home)) => home.join(rest),
        _ => path,
    }
}

/// Write `content` to `path` for its owner's eyes only.
///
/// The file is replaced in one step, so that a crash leaves either the old
/// content or the new one, and a symbolic link keeps pointing where it did.
///
/// A pipe or a device is no file to replace: it is written to.
pub fn write_private(path: &Path, content: &[u8]) -> io::Result<()> {
    let target = follow_link(path);
    // `/dev/fd` is where macOS shows what the shell has opened: `/dev/stdout`
    // sent to a file, for one.
    let special = path
        .metadata()
        .is_ok_and(|it| !it.is_file() && !it.is_dir());
    if special || target.starts_with("/dev/fd") {
        return std::fs::write(path, content);
    }
    let folder = folder_of(&target);
    create_private_folder(folder)?;
    // `tempfile` names the file at random and opens it for its owner only.
    let mut file = tempfile::Builder::new()
        .prefix(".tofa-")
        .tempfile_in(folder)?;
    file.write_all(content)?;
    flush(file.as_file())?;
    // Closed first: some network drives do not rename a file that is open.
    file.into_temp_path().persist(&target)?;
    // Some drives cannot flush a folder. A power cut may then bring back the
    // old content, but never a mix.
    #[cfg(unix)]
    let _ = std::fs::File::open(folder).and_then(|folder| folder.sync_all());
    Ok(())
}

/// Wait until the file is on the disk. macOS asks the disk itself to confirm,
/// which a network drive cannot do: `fsync` is all there is for these.
fn flush(file: &std::fs::File) -> io::Result<()> {
    let flushed = file.sync_all();
    #[cfg(target_os = "macos")]
    let flushed = flushed.or_else(|_| Ok(rustix::fs::fsync(file)?));
    flushed
}

/// The file behind a symbolic link, even when it does not exist yet.
pub(crate) fn follow_link(path: &Path) -> PathBuf {
    if let Ok(target) = std::fs::canonicalize(path) {
        return target;
    }
    match std::fs::read_link(path) {
        Ok(target) => folder_of(path).join(target),
        Err(_) => path.to_path_buf(),
    }
}

fn folder_of(path: &Path) -> &Path {
    match path.parent() {
        Some(folder) if folder != Path::new("") => folder,
        _ => Path::new("."),
    }
}

pub(crate) fn create_private_folder(folder: &Path) -> io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(folder)
}
