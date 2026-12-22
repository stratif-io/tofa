//! What several screens draw.

use crate::theme::palette as theme;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear},
    Frame,
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// A rectangle of this size in the middle of `area`, or as large as fits.
#[must_use]
pub fn centred(area: Rect, width: u16, height: u16) -> Rect {
    let (width, height) = (width.min(area.width), height.min(area.height));
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}

/// Draw an empty box over whatever was there. Returns the room inside.
pub fn panel(f: &mut Frame, area: Rect, border: Color) -> Rect {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border))
        .style(Style::default().bg(theme::BG));
    let inside = block.inner(area);
    f.render_widget(Clear, area);
    f.render_widget(block, area);
    inside
}

/// `y copy  esc back`
#[must_use]
pub fn help(keys: &[(&'static str, &'static str)]) -> Line<'static> {
    let mut line = Line::default();
    for (key, effect) in keys {
        if !line.spans.is_empty() {
            line.push_span("  ");
        }
        line.push_span(Span::styled(*key, Style::default().fg(theme::BRAND)));
        line.push_span(" ");
        line.push_span(Span::styled(*effect, Style::default().fg(theme::TEXT)));
    }
    line
}

/// The end of `text`, when all of it does not fit in `width` columns.
#[must_use]
pub fn tail(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    let mut taken = 0;
    let mut fits = |c: char| {
        taken += c.width().unwrap_or(0);
        taken < width // One column goes to the ellipsis.
    };
    let kept = text.chars().rev().take_while(|c| fits(*c)).count();
    let skipped = text.chars().count() - kept;
    format!("…{}", text.chars().skip(skipped).collect::<String>())
}

/// `text` on lines of at most `width` columns, cut between words.
#[must_use]
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.width() + 1 + word.width() <= width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_text_keeps_its_end() {
        assert_eq!(tail("/home/zoé/été.png", 9), "…/été.png");
    }

    #[test]
    fn a_text_that_fits_is_left_alone() {
        assert_eq!(tail("été", 3), "été");
    }

    #[test]
    fn a_wide_character_takes_two_columns() {
        assert_eq!(tail("金庫金庫", 5), "…金庫");
    }

    #[test]
    fn a_message_is_cut_between_words() {
        assert_eq!(wrap("one two three", 7), ["one two", "three"]);
    }
}
