//! What is left in the clipboard once `tofa` has ended. These tests take over
//! the clipboard of the display they run on, so they only run when asked to:
//! `xvfb-run cargo test -p tofa --test clipboard -- --ignored`.
#![cfg(target_os = "linux")]

mod common;

use common::Sandbox;

#[test]
#[ignore = "takes over the clipboard"]
fn a_copied_code_outlives_the_command() {
    let sandbox = Sandbox::with(&["GitHub"]);
    let mut tofa = sandbox.tofa(["code", "GitHub", "--raw", "--copy"]);
    let printed = String::from_utf8(tofa.output().unwrap().stdout).unwrap();
    let pasted = arboard::Clipboard::new().unwrap().get_text();
    assert_eq!(pasted.ok().as_deref(), Some(printed.trim()));
}
