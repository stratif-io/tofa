//! The interactive terminal interface.

mod app;
mod screens;
mod state;

pub use app::{App, Clipboard};

use crate::clipboard;
use crossterm::{
    cursor::Show,
    event::{
        self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::{self, stdout};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// Often enough for the expiry bars to move smoothly: each step of the longest
/// one lasts 30 s / 160.
const FRAME: Duration = Duration::from_millis(190);

/// Run until the user quits. The vault locks itself once nobody has touched the
/// keyboard for `lock_after`.
pub fn run(vault_path: PathBuf, lock_after: Option<Duration>) -> io::Result<()> {
    // A panic message printed on a terminal still in raw mode is unreadable,
    // and leaves a shell that echoes nothing.
    let report = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        if !tofa_core::qr::recovers_from(panic) {
            give_terminal_back();
        }
        report(panic);
    }));

    let app = App::new(vault_path, lock_after, Box::new(clipboard::copy));
    let outcome = take_terminal().and_then(|()| run_app(app));
    give_terminal_back();
    outcome
}

fn take_terminal() -> io::Result<()> {
    enable_raw_mode()?;
    execute!(
        stdout(),
        EnterAlternateScreen,
        EnableMouseCapture,
        EnableBracketedPaste
    )
}

fn give_terminal_back() {
    let _ = execute!(
        stdout(),
        DisableBracketedPaste,
        DisableMouseCapture,
        LeaveAlternateScreen,
        Show
    );
    let _ = disable_raw_mode();
}

fn run_app(mut app: App) -> io::Result<()> {
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let mut mouse_captured = true;
    while !app.finished() {
        if app.wants_mouse() != mouse_captured {
            mouse_captured = app.wants_mouse();
            if mouse_captured {
                execute!(stdout(), EnableMouseCapture)?;
            } else {
                execute!(stdout(), DisableMouseCapture)?;
            }
        }
        terminal.draw(|f| app.draw(f))?;
        if app.work() {
            continue;
        }
        if event::poll(FRAME)? {
            app.on_event(event::read()?);
        }
        app.tick(SystemTime::now());
    }
    Ok(())
}
