//! A vault in a folder of its own, and the `tofa` that works on it.
#![allow(dead_code)] // Each test file uses its own share.

use assert_cmd::Command;
use std::path::PathBuf;
use tempfile::TempDir;
use tofa_core::Vault;

pub const PASSPHRASE: &str = "testpass";

pub struct Sandbox(TempDir);

impl Sandbox {
    /// A folder without a vault.
    pub fn empty() -> Self {
        let sandbox = Self(TempDir::new().unwrap());
        std::fs::create_dir(sandbox.path("bin")).unwrap();
        std::fs::create_dir(sandbox.path("tmp")).unwrap();
        sandbox
    }

    /// A vault that holds one account per name.
    pub fn with(names: &[&str]) -> Self {
        let sandbox = Self::empty();
        sandbox.tofa(["init"]).assert().success();
        names.iter().for_each(|name| sandbox.add(name));
        sandbox
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.0.path().join(name)
    }

    /// Nothing of the real machine is in reach: not the user's vault, and not
    /// the programs that open a browser or take a picture of the screen.
    pub fn tofa<const N: usize>(&self, args: [&str; N]) -> Command {
        let mut tofa = Command::cargo_bin("tofa").unwrap();
        tofa.current_dir(&self.0)
            .env("HOME", self.0.path())
            .env("TMPDIR", self.path("tmp"))
            .env("PATH", self.path("bin"))
            .env("TOFA_VAULT", self.path("vault.enc"))
            .env("TOFA_PASSPHRASE", PASSPHRASE)
            .args(args);
        tofa
    }

    pub fn add(&self, name: &str) {
        self.tofa(["add", "--name", name, "--secret", "CLIACCOUNTAAAAAA"])
            .assert()
            .success();
    }

    /// The names in the vault, in order.
    pub fn names(&self) -> Vec<String> {
        let vault = Vault::load(&self.path("vault.enc"), PASSPHRASE).unwrap();
        vault.entries().iter().map(|e| e.name.clone()).collect()
    }

    /// Let `tofa` find a program made of these shell commands.
    #[cfg(unix)]
    pub fn program(&self, name: &str, commands: &str) {
        use std::os::unix::fs::PermissionsExt;
        let path = self.path("bin").join(name);
        let script = format!("#!/bin/sh\nPATH=/usr/bin:/bin\n{commands}\n");
        std::fs::write(&path, script).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// A picture with these QR codes side by side.
    pub fn picture(&self, name: &str, contents: &[&str]) -> PathBuf {
        let codes: Vec<_> = contents
            .iter()
            .map(|content| tofa_core::qr::uri_to_qr_png_bytes(content).unwrap())
            .map(|png| image::load_from_memory(&png).unwrap().to_luma8())
            .collect();
        let width = codes.iter().map(|code| code.width()).sum();
        let height = codes.iter().map(|code| code.height()).max().unwrap();
        let mut picture = image::GrayImage::from_pixel(width, height, image::Luma([255]));
        codes.iter().fold(0, |x, code| {
            image::imageops::replace(&mut picture, code, x, 0);
            x + i64::from(code.width())
        });
        let path = self.path(name);
        picture.save(&path).unwrap();
        path
    }
}
