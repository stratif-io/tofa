//! The vault file itself, seen from the command line.

mod common;

use common::Sandbox;
use predicates::prelude::*;
use predicates::str::contains;

#[test]
fn an_empty_passphrase_protects_nothing() {
    let sandbox = Sandbox::empty();
    sandbox
        .tofa(["init"])
        .env("TOFA_PASSPHRASE", "")
        .assert()
        .failure()
        .stderr(contains("passphrase cannot be empty"));
    assert!(!sandbox.path("vault.enc").exists());
}

#[test]
fn a_damaged_vault_is_not_blamed_on_the_passphrase() {
    let sandbox = Sandbox::empty();
    std::fs::write(sandbox.path("vault.enc"), "damaged").unwrap();
    sandbox
        .tofa(["list"])
        .assert()
        .failure()
        .stderr(contains("damaged").and(contains("passphrase.").not()));
}

#[test]
fn a_tilde_stands_for_the_home_folder() {
    let sandbox = Sandbox::empty();
    sandbox
        .tofa(["init"])
        .env("TOFA_VAULT", "~/vaults/mine.enc")
        .assert()
        .success();
    assert!(sandbox.path("vaults/mine.enc").exists());
}

#[cfg(unix)]
#[test]
fn what_another_tofa_saves_during_a_confirmation_is_kept() {
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};

    let sandbox = Sandbox::with(&["GitHub"]);
    let mut remove = Command::new(assert_cmd::cargo::cargo_bin("tofa"))
        .args(["remove", "GitHub"])
        .env("TOFA_VAULT", sandbox.path("vault.enc"))
        .env("TOFA_PASSPHRASE", common::PASSPHRASE)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut question = BufReader::new(remove.stderr.take().unwrap());
    question.read_until(b']', &mut Vec::new()).unwrap();
    sandbox.add("AWS");
    remove.stdin.take().unwrap().write_all(b"y\n").unwrap();
    remove.wait().unwrap();
    assert_eq!(sandbox.names(), ["AWS"]);
}
