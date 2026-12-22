//! Reading a QR code with the camera.
//!
//! Neither a terminal nor the desktop app's webview can open the camera, so a
//! page in the user's browser does it, served by a small HTTP server that lives
//! for one scan. Every other page open in that browser can reach the server too:
//! it only answers at an address nobody can guess.

use crate::import::{parse_qr_contents, Import};
use rand::{rngs::SysRng, TryRng};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How long people get to find their QR code and allow the camera.
pub const PATIENCE: Duration = Duration::from_secs(5 * 60);

/// More than any QR code can hold, with its headers.
const MAX_REQUEST: u64 = 16 * 1024;

/// A browser may open a connection ahead of time and never use it.
const MAX_SILENCE: Duration = Duration::from_secs(5);

const PAGE: &str = include_str!("page.html");
/// v1.4.0, embedded so that scanning never has to fetch anything from the web.
const JSQR: &str = include_str!("../../vendor/jsQR.min.js");

pub struct CameraServer {
    listener: TcpListener,
    folder: String,
    camera: u32,
}

impl CameraServer {
    /// `camera` is the rank of the camera to use, when there are several.
    pub fn bind(camera: u32) -> io::Result<Self> {
        let mut token = [0u8; 16];
        SysRng.try_fill_bytes(&mut token)?;
        Ok(Self {
            listener: TcpListener::bind("127.0.0.1:0")?,
            folder: format!("/{:032x}/", u128::from_be_bytes(token)),
            camera,
        })
    }

    /// The address to open in the browser.
    pub fn url(&self) -> io::Result<String> {
        let address = self.listener.local_addr()?;
        Ok(format!("http://{address}{}", self.folder))
    }

    /// Serve the page until it has read an account, or until `timeout`.
    pub fn wait(self, timeout: Duration) -> Result<Import, String> {
        self.wait_while(timeout, || true)
    }

    /// The same, for as long as the account is `wanted`.
    pub fn wait_while(
        self,
        timeout: Duration,
        wanted: impl Fn() -> bool,
    ) -> Result<Import, String> {
        self.listener
            .set_nonblocking(true)
            .map_err(|e| e.to_string())?;
        let server = Arc::new(self);
        let end = Instant::now() + timeout;
        let (found, account) = channel();
        while wanted() && Instant::now() < end {
            // One thread each, so that a connection left idle delays nothing.
            while let Ok((stream, _)) = server.listener.accept() {
                let (server, found) = (Arc::clone(&server), found.clone());
                std::thread::spawn(move || server.serve(stream, &found));
            }
            if let Ok(import) = account.recv_timeout(Duration::from_millis(20)) {
                return Ok(import);
            }
        }
        Err("No QR code was read in time.".to_string())
    }

    fn serve(&self, mut stream: TcpStream, found: &Sender<Import>) {
        let ready = stream
            .set_nonblocking(false)
            .and_then(|()| stream.set_read_timeout(Some(MAX_SILENCE)))
            .and_then(|()| stream.set_write_timeout(Some(MAX_SILENCE)));
        let Some((method, path, body)) = ready.ok().and_then(|()| read_request(&stream)) else {
            return;
        };
        let html = "text/html; charset=utf-8";
        let text = "text/plain; charset=utf-8";
        match (method.as_str(), path.strip_prefix(&self.folder)) {
            ("GET", Some("")) => {
                let page = PAGE.replace("{{CAMERA}}", &self.camera.to_string());
                answer(&mut stream, "200 OK", html, &page);
            }
            ("GET", Some("jsQR.min.js")) => {
                answer(
                    &mut stream,
                    "200 OK",
                    "text/javascript; charset=utf-8",
                    JSQR,
                );
            }
            ("POST", Some("result")) => match parse_qr_contents(&[body]) {
                Ok(import) => {
                    answer(&mut stream, "200 OK", text, "");
                    let _ = found.send(import);
                }
                Err(reason) => answer(&mut stream, "422 Unprocessable Content", text, &reason),
            },
            _ => answer(&mut stream, "404 Not Found", text, ""),
        }
    }
}

/// The method, path and body of a request, or `None` when it makes no sense.
fn read_request(stream: &TcpStream) -> Option<(String, String, String)> {
    let mut request = BufReader::new(stream.take(MAX_REQUEST));
    let mut line = String::new();
    request.read_line(&mut line).ok()?;
    let mut words = line.split_whitespace();
    let (method, path) = (words.next()?.to_string(), words.next()?.to_string());

    let mut length = 0;
    loop {
        let mut header = String::new();
        request.read_line(&mut header).ok()?;
        match header.trim().split_once(':') {
            Some((name, value)) if name.eq_ignore_ascii_case("content-length") => {
                length = value.trim().parse().ok()?;
            }
            Some(_) => {}
            None => break,
        }
    }
    let mut body = String::new();
    request.take(length).read_to_string(&mut body).ok()?;
    (body.len() as u64 == length).then_some((method, path, body))
}

/// The address of the page is a secret: it must not end up in a cache, nor
/// reach another site as a referrer.
fn answer(stream: &mut TcpStream, status: &str, kind: &str, body: &str) {
    let length = body.len();
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {length}\r\n\
         Cache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{body}"
    );
}
