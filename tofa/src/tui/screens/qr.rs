use super::parts::{centred, panel};
use crate::theme::palette as theme;
use crate::tui::state::AppState;
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Paragraph},
    Frame,
};

/// One QR code at a time, under its title.
pub fn render(f: &mut Frame, area: Rect, state: &AppState) {
    f.render_widget(Block::default().style(Style::default().bg(theme::BG)), area);
    let Some((title, code)) = state.qrs.get(state.qr_index) else {
        return;
    };
    let muted = Style::default().fg(theme::TEXT_MUTED);
    let height = code.len() as u16;
    let width = code.first().map_or(0, |line| line.chars().count()) as u16;

    // Around it: the border, the title, how many there are, and the help.
    let (needed_width, needed_height) = (width.max(40) + 4, height + 5);
    if area.width < needed_width || area.height < needed_height {
        let inside = panel(f, centred(area, 52, 5), theme::DANGER);
        let need = format!("Need at least {needed_width}×{needed_height} — resize and retry");
        let text = vec![
            Line::styled(
                "Terminal too small",
                Style::default().fg(theme::DANGER).bold(),
            ),
            Line::styled(need, muted),
            Line::styled("[ Esc ] back", muted),
        ];
        f.render_widget(Paragraph::new(text).centered(), inside);
        return;
    }

    let inside = panel(f, centred(area, needed_width, needed_height), theme::BRAND);
    let [top, counter, middle, bottom] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(inside);
    let (count, keys) = match state.qrs.len() {
        1 => (String::new(), "[ Esc ] back"),
        all => (
            format!("{} of {all}", state.qr_index + 1),
            "[ ← → ] navigate   [ Esc ] back",
        ),
    };
    let title = Line::styled(title.as_str(), Style::default().fg(theme::TEXT).bold());
    f.render_widget(title.centered(), top);
    f.render_widget(Line::styled(count, muted).centered(), counter);
    f.render_widget(Line::styled(keys, muted).centered(), bottom);
    let lines: Vec<Line> = code.iter().map(|line| Line::from(line.as_str())).collect();
    f.render_widget(
        Paragraph::new(lines).style(Style::default().fg(Color::Black).bg(Color::White)),
        centred(middle, width, height),
    );
}
