//! The camera page runs in a browser full of other websites, any of which can
//! reach a server on this machine.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};
use tofa_core::camera::CameraServer;
use tofa_core::Import;

const ACCOUNT: &str = "otpauth://totp/Good:alice?secret=GOODAAAAAAAAAAAA";

/// A server waiting in the background: its address, and what it ends up with.
fn waiting(timeout: Duration) -> (String, Receiver<Result<Import, String>>) {
    let server = CameraServer::bind(3).unwrap();
    let url = server.url().unwrap();
    let (done, outcome) = channel();
    std::thread::spawn(move || done.send(server.wait(timeout)));
    (url, outcome)
}

/// `http://HOST/PATH` → (HOST, /PATH)
fn split(url: &str) -> (&str, String) {
    let (host, path) = url["http://".len()..].split_once('/').unwrap();
    (host, format!("/{path}"))
}

/// Send a request and return the whole answer.
fn ask(host: &str, method: &str, path: &str, body: &str) -> String {
    let mut stream = TcpStream::connect(host).unwrap();
    let timeout = Some(Duration::from_secs(2));
    stream.set_read_timeout(timeout).unwrap();
    let length = body.len();
    write!(
        stream,
        "{method} {path} HTTP/1.1\r\nhost: {host}\r\ncontent-length: {length}\r\n\r\n{body}"
    )
    .unwrap();
    let mut answer = String::new();
    let _ = stream.read_to_string(&mut answer);
    answer
}

#[test]
fn the_page_is_served_at_its_own_address() {
    let (url, _outcome) = waiting(Duration::from_secs(5));
    let (host, path) = split(&url);
    let page = ask(host, "GET", &path, "");
    assert!(page.starts_with("HTTP/1.1 200 "), "{page:.80}");
    assert!(page.contains("const CAMERA = 3;"));
}

#[test]
fn the_page_finds_its_qr_decoder_next_to_it() {
    let (url, _outcome) = waiting(Duration::from_secs(5));
    let (host, path) = split(&url);
    let script = ask(host, "GET", &format!("{path}jsQR.min.js"), "");
    assert!(script.contains("jsQR"), "{script:.80}");
}

#[test]
fn a_website_that_guesses_the_port_gets_nothing() {
    let (url, outcome) = waiting(Duration::from_millis(500));
    let (host, _) = split(&url);
    assert!(ask(host, "GET", "/", "").starts_with("HTTP/1.1 404 "));
    assert!(ask(host, "POST", "/result", ACCOUNT).starts_with("HTTP/1.1 404 "));
    assert!(outcome.recv().unwrap().is_err());
}

#[test]
fn an_account_read_by_the_page_ends_the_wait() {
    let (url, outcome) = waiting(Duration::from_secs(5));
    let (host, path) = split(&url);
    let answer = ask(host, "POST", &format!("{path}result"), ACCOUNT);
    assert!(answer.starts_with("HTTP/1.1 200 "), "{answer:.80}");
    assert_eq!(outcome.recv().unwrap().unwrap().accounts.len(), 1);
}

#[test]
fn a_code_that_is_no_account_is_refused_and_the_wait_goes_on() {
    let (url, outcome) = waiting(Duration::from_secs(5));
    let (host, path) = split(&url);
    let refused = ask(
        host,
        "POST",
        &format!("{path}result"),
        "https://example.com",
    );
    assert!(refused.starts_with("HTTP/1.1 422 "), "{refused:.80}");
    ask(host, "POST", &format!("{path}result"), ACCOUNT);
    assert!(outcome.recv().unwrap().is_ok());
}

#[test]
fn a_connection_that_says_nothing_holds_nobody_up() {
    let (url, _outcome) = waiting(Duration::from_secs(5));
    let (host, path) = split(&url);
    let _silent = TcpStream::connect(host).unwrap();
    assert!(ask(host, "GET", &path, "").starts_with("HTTP/1.1 200 "));
}

#[test]
fn a_connection_that_says_nothing_does_not_delay_the_end() {
    let (url, outcome) = waiting(Duration::from_secs(5));
    let (host, path) = split(&url);
    let _silent = TcpStream::connect(host).unwrap();
    ask(host, "POST", &format!("{path}result"), ACCOUNT);
    let soon = Duration::from_secs(1);
    assert!(outcome.recv_timeout(soon).unwrap().is_ok());
}

#[test]
fn an_endless_request_is_not_read_to_its_end() {
    let (url, _outcome) = waiting(Duration::from_secs(5));
    let (host, path) = split(&url);
    let endless = format!("{ACCOUNT}\n{}", "x".repeat(100_000));
    let answer = ask(host, "POST", &format!("{path}result"), &endless);
    assert!(!answer.starts_with("HTTP/1.1 200 "));
}

#[test]
fn nobody_waits_forever() {
    let (_, outcome) = waiting(Duration::from_millis(50));
    let outcome = outcome.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(outcome.unwrap_err().contains("No QR code"));
}

/// The desktop app lets the user give up: the browser tab may be long closed.
#[test]
fn a_scan_nobody_wants_any_more_ends_at_once() {
    let server = CameraServer::bind(0).unwrap();
    let start = Instant::now();
    assert!(server.wait_while(Duration::from_secs(5), || false).is_err());
    assert!(start.elapsed() < Duration::from_secs(1));
}
