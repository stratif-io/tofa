use super::parts::{centred, panel};
use crate::theme::palette as theme;
use ratatui::{
    layout::{Alignment, Rect},
    style::Style,
    widgets::Paragraph,
    Frame,
};

/// Tells what is about to keep the TUI from answering for a moment.
pub fn render(f: &mut Frame, area: Rect, message: &str) {
    let inside = panel(f, centred(area, 36, 3), theme::BRAND);
    f.render_widget(
        Paragraph::new(format!("⟳ {message}"))
            .alignment(Alignment::Center)
            .style(Style::default().fg(theme::TEXT_MUTED)),
        inside,
    );
}
