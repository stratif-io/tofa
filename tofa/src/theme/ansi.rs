//! Colours for the CLI output.

use crate::theme::palette::{
    BOX_RGB, BRAND_RGB, DANGER_RGB, SUCCESS_RGB, TEXT_MUTED_RGB, WARNING_RGB,
};
use std::fmt::Display;
use std::io::IsTerminal;

/// Colours text for a terminal, and only for a terminal: a pipe, a file or
/// someone who set `NO_COLOR` gets the text alone.
#[derive(Clone, Copy)]
pub struct Paint {
    colours: bool,
}

impl Paint {
    #[must_use]
    pub fn stdout() -> Self {
        Self::when(std::io::stdout().is_terminal())
    }

    #[must_use]
    pub fn stderr() -> Self {
        Self::when(std::io::stderr().is_terminal())
    }

    fn when(terminal: bool) -> Self {
        let refused = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
        Self {
            colours: terminal && !refused,
        }
    }

    #[must_use]
    pub fn brand(self, text: impl Display) -> String {
        self.paint(BRAND_RGB, text)
    }

    #[must_use]
    pub fn success(self, text: impl Display) -> String {
        self.paint(SUCCESS_RGB, text)
    }

    #[must_use]
    pub fn danger(self, text: impl Display) -> String {
        self.paint(DANGER_RGB, text)
    }

    #[must_use]
    pub fn muted(self, text: impl Display) -> String {
        self.paint(TEXT_MUTED_RGB, text)
    }

    /// The lines of a table.
    #[must_use]
    pub fn frame(self, text: impl Display) -> String {
        self.paint(BOX_RGB, text)
    }

    /// The colour of a code with this many seconds left, as in the TUI.
    #[must_use]
    pub fn timer(self, seconds: u64, text: impl Display) -> String {
        let colour = match seconds {
            0..5 => DANGER_RGB,
            5..10 => WARNING_RGB,
            _ => BRAND_RGB,
        };
        self.paint(colour, text)
    }

    fn paint(self, (r, g, b): (u8, u8, u8), text: impl Display) -> String {
        if self.colours {
            format!("\x1b[38;2;{r};{g};{b}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TERMINAL: Paint = Paint { colours: true };
    const PIPE: Paint = Paint { colours: false };

    #[test]
    fn a_terminal_gets_colours() {
        assert_eq!(TERMINAL.brand("ok"), "\x1b[38;2;184;158;255mok\x1b[0m");
    }

    #[test]
    fn anything_else_gets_the_text_alone() {
        assert_eq!(PIPE.brand("ok"), "ok");
    }

    #[test]
    fn a_code_about_to_expire_stands_out() {
        assert_eq!(TERMINAL.timer(4, "4s"), TERMINAL.danger("4s"));
        assert_eq!(TERMINAL.timer(10, "10s"), TERMINAL.brand("10s"));
    }
}
