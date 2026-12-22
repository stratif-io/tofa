use super::parts::{centred, panel, wrap};
use crate::theme::palette as theme;
use crate::tui::state::{Toast, Tone};
use ratatui::{
    layout::{Alignment, Rect},
    style::{Style, Stylize},
    text::Line,
    widgets::Paragraph,
    Frame,
};

pub fn render(f: &mut Frame, area: Rect, toast: &Toast) {
    let (colour, mark) = match toast.tone {
        Tone::Good => (theme::BRAND, "✓  "),
        Tone::Mixed => (theme::WARNING, ""),
        Tone::Bad => (theme::DANGER, ""),
    };
    let width = area.width.min(76).saturating_sub(6);
    let mut lines = wrap(&format!("{mark}{}", toast.text), usize::from(width));
    let room = usize::from(area.height.saturating_sub(4)).max(1);
    if lines.len() > room {
        lines.truncate(room - 1);
        lines.push("…".to_string());
    }
    let lines: Vec<Line> = lines.into_iter().map(Line::from).collect();
    let widest = lines.iter().map(Line::width).max().unwrap_or(0) as u16;
    let inside = panel(f, centred(area, widest + 6, lines.len() as u16 + 2), colour);
    f.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .style(Style::default().fg(colour).bold()),
        inside,
    );
}
