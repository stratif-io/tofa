//! What scripts, pipes and files receive.

mod common;

use common::Sandbox;
use predicates::str::{contains, is_match};
use std::collections::HashSet;
use unicode_width::UnicodeWidthStr;

#[test]
fn a_raw_code_is_six_digits_and_nothing_else() {
    let sandbox = Sandbox::with(&["GitHub"]);
    sandbox
        .tofa(["code", "GitHub", "--raw"])
        .assert()
        .success()
        .stdout(is_match(r"^\d{6}\n$").unwrap());
}

#[test]
fn an_exact_name_wins_over_the_longer_ones() {
    let sandbox = Sandbox::with(&["GitHub", "GitHub:work"]);
    sandbox.tofa(["code", "GitHub"]).assert().success();
}

#[test]
fn the_table_of_codes_fits_the_longest_name() {
    let name = "A company with a rather long name:someone@example.com";
    let sandbox = Sandbox::with(&["É", name]);
    let table = sandbox.tofa(["list", "--codes"]).output().unwrap().stdout;
    let table = String::from_utf8(table).unwrap();
    let widths: HashSet<_> = table.lines().map(UnicodeWidthStr::width).collect();
    assert_eq!(widths.len(), 1, "{table}");
}

#[cfg(unix)]
#[test]
fn an_export_can_go_to_a_device() {
    Sandbox::with(&["AWS"])
        .tofa(["export", "--format=uris", "--output=/dev/stdout"])
        .assert()
        .success()
        .stdout(contains("otpauth://totp/AWS"));
}

#[test]
fn an_export_can_go_through_a_pipe() {
    let sandbox = Sandbox::with(&["GitHub"]);
    let export = sandbox.tofa(["export", "--output", "-"]).output().unwrap();
    let accounts: serde_json::Value = serde_json::from_slice(&export.stdout).unwrap();
    assert_eq!(accounts[0]["name"], "GitHub");
}

#[cfg(unix)]
#[test]
fn an_export_is_for_its_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let sandbox = Sandbox::with(&["GitHub"]);
    sandbox
        .tofa(["export", "--output", "all.json"])
        .assert()
        .success();
    let mode = sandbox.path("all.json").metadata().unwrap().permissions();
    assert_eq!(mode.mode() & 0o777, 0o600);
}

#[test]
fn too_many_accounts_for_one_qr_code_is_an_error_with_a_way_out() {
    let sandbox = Sandbox::with(&[]);
    let uri = |n| format!("otpauth://totp/Company{n}:someone?secret=CLIACCOUNTAAAAAA\n");
    let uris: String = (0..100).map(uri).collect();
    std::fs::write(sandbox.path("many.txt"), uris).unwrap();
    sandbox.tofa(["import", "many.txt"]).assert().success();
    sandbox
        .tofa(["qr", "--all"])
        .assert()
        .failure()
        .stderr(contains("--multi --output-dir"));
}
