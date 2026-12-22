//! What gets into the vault, from every command that can add an account.

mod common;

use common::Sandbox;
use predicates::str::contains;

const ALICE: &str = "otpauth://totp/AWS:alice?secret=CLIALICEAAAAAAAA";
const BOB: &str = "otpauth://totp/Bank:bob?secret=CLIBOBAAAAAAAAAA";
const COUNTER: &str = "otpauth://hotp/Old:carol?secret=CLICAROLAAAAAAAA&counter=1";

#[test]
fn uris_pasted_together_are_all_added() {
    let sandbox = Sandbox::with(&[]);
    sandbox
        .tofa(["add", "--uri", &format!("{ALICE}\n{BOB}")])
        .assert()
        .success();
    assert_eq!(sandbox.names(), ["AWS:alice", "Bank:bob"]);
}

#[test]
fn every_qr_code_of_a_picture_is_added() {
    let sandbox = Sandbox::with(&[]);
    sandbox.picture("codes.png", &[ALICE, BOB]);
    sandbox
        .tofa(["add", "--qr", "codes.png"])
        .assert()
        .success();
    let mut names = sandbox.names();
    names.sort();
    assert_eq!(names, ["AWS:alice", "Bank:bob"]);
}

#[test]
fn a_secret_that_gives_no_code_is_refused() {
    let sandbox = Sandbox::with(&[]);
    sandbox
        .tofa(["add", "--name", "GitHub", "--secret", "not base32!"])
        .assert()
        .failure()
        .stderr(contains("Base32"));
    assert_eq!(sandbox.names(), [""; 0]);
}

#[test]
fn an_account_can_only_come_from_one_place() {
    let sandbox = Sandbox::with(&[]);
    sandbox
        .tofa(["add", "--uri", ALICE, "--qr", "codes.png"])
        .assert()
        .failure()
        .stderr(contains("cannot be used with"));
}

#[test]
fn adding_an_account_twice_is_an_error() {
    let sandbox = Sandbox::with(&[]);
    sandbox.tofa(["add", "--uri", ALICE]).assert().success();
    sandbox
        .tofa(["add", "--uri", ALICE])
        .assert()
        .failure()
        .stderr(contains("\"AWS:alice\" is already in the vault."));
}

#[test]
fn an_import_names_the_accounts_it_leaves_out() {
    let sandbox = Sandbox::with(&[]);
    std::fs::write(sandbox.path("codes.txt"), format!("{ALICE}\n{COUNTER}")).unwrap();
    sandbox
        .tofa(["import", "codes.txt"])
        .assert()
        .success()
        .stdout(
            "Imported 1 account(s). Left out 1: \
             Old:carol (counter-based codes are not supported).\n",
        );
}

#[cfg(unix)]
mod with_other_programs {
    use super::*;
    use std::time::Duration;

    /// Neither is ever waited for longer than this.
    const PATIENCE: Duration = Duration::from_secs(20);

    /// macOS asks `screencapture` for one display after the other, Linux asks
    /// `scrot` for all of them at once.
    fn screen_showing(sandbox: &Sandbox, contents: &[&str]) {
        sandbox.picture("screen.png", contents);
        let capture = "case \"$*\" in *'-D 2'*) exit 1;; esac\n\
                       for last; do :; done\n\
                       cp screen.png \"$last\"";
        sandbox.program("screencapture", capture);
        sandbox.program("scrot", capture);
    }

    fn browser_doing(sandbox: &Sandbox, commands: &str) {
        sandbox.program("open", commands);
        sandbox.program("xdg-open", commands);
    }

    #[test]
    fn a_scan_ignores_the_codes_that_are_not_accounts() {
        let sandbox = Sandbox::with(&[]);
        screen_showing(&sandbox, &["https://example.com/menu", ALICE]);
        sandbox
            .tofa(["scan"])
            .env("XDG_SESSION_TYPE", "x11")
            .env_remove("WAYLAND_DISPLAY")
            .assert()
            .success();
        assert_eq!(sandbox.names(), ["AWS:alice"]);
    }

    #[test]
    fn a_scan_leaves_no_picture_of_the_screen_behind() {
        let sandbox = Sandbox::with(&[]);
        screen_showing(&sandbox, &[ALICE]);
        sandbox
            .tofa(["scan"])
            .env("XDG_SESSION_TYPE", "x11")
            .env_remove("WAYLAND_DISPLAY")
            .assert()
            .success();
        assert_eq!(sandbox.path("tmp").read_dir().unwrap().count(), 0);
    }

    #[test]
    fn an_account_shown_to_the_camera_is_added() {
        let sandbox = Sandbox::with(&[]);
        browser_doing(
            &sandbox,
            &format!("curl --silent --data-binary '{ALICE}' \"$1result\""),
        );
        sandbox.tofa(["cam"]).timeout(PATIENCE).assert().success();
        assert_eq!(sandbox.names(), ["AWS:alice"]);
    }

    #[test]
    fn a_wrong_passphrase_is_reported_before_the_camera_opens() {
        let sandbox = Sandbox::with(&[]);
        browser_doing(&sandbox, "touch opened");
        sandbox
            .tofa(["cam"])
            .env("TOFA_PASSPHRASE", "wrong")
            .timeout(PATIENCE)
            .assert()
            .failure()
            .stderr(contains("wrong passphrase"));
        assert!(!sandbox.path("opened").exists());
    }

    #[test]
    fn a_wrong_passphrase_is_reported_before_the_screen_is_read() {
        let sandbox = Sandbox::with(&[]);
        sandbox.program("screencapture", "touch captured; exit 1");
        sandbox.program("scrot", "touch captured; exit 1");
        sandbox
            .tofa(["scan"])
            .env("TOFA_PASSPHRASE", "wrong")
            .assert()
            .failure()
            .stderr(contains("wrong passphrase"));
        assert!(!sandbox.path("captured").exists());
    }
}
