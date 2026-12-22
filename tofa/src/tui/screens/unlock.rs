use super::parts::{tail, wrap};
use crate::theme::palette as theme;
use crate::tui::state::AppState;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};
use std::path::Path;

pub fn render(f: &mut Frame, area: Rect, state: &AppState, vault_path: &Path) {
    f.render_widget(Block::default().style(Style::default().bg(theme::BG)), area);

    // Vault path — bottom of screen, very discreet
    let in_home = dirs::home_dir().and_then(|home| vault_path.strip_prefix(home).ok());
    let path = match in_home {
        Some(rest) => format!("~/{}", rest.display()),
        None => vault_path.display().to_string(),
    };
    let shown_path = tail(&path, usize::from(area.width.saturating_sub(20)));
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(shown_path, Style::default().fg(theme::SURFACE)),
            Span::styled("  [ Tab ] copy", Style::default().fg(theme::SURFACE)),
        ]))
        .alignment(Alignment::Center),
        Rect {
            x: area.x,
            y: area.y + area.height.saturating_sub(1),
            width: area.width,
            height: 1,
        },
    );

    // Centred modal content
    let content_w: u16 = area.width.min(54);
    let is_new = state.is_new_vault;

    let extra: u16 = if is_new { 3 } else { 0 } + if state.unlock_confirming { 4 } else { 0 };
    let content_h: u16 = 12 + extra;

    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(content_h),
            Constraint::Fill(1),
        ])
        .split(area);

    let x = area.x + (area.width.saturating_sub(content_w)) / 2;
    let content = Rect {
        x,
        y: vert[1].y,
        width: content_w,
        height: content_h,
    };

    let mut constraints = vec![
        Constraint::Length(1), // title
        Constraint::Length(1), // tagline
        Constraint::Length(1), // separator
        Constraint::Length(1), // gap
    ];
    if is_new {
        constraints.push(Constraint::Length(1)); // warning line 1
        constraints.push(Constraint::Length(1)); // warning line 2
        constraints.push(Constraint::Length(1)); // gap
    }
    constraints.push(Constraint::Length(1)); // passphrase label
    constraints.push(Constraint::Length(3)); // passphrase input
    if state.unlock_confirming {
        constraints.push(Constraint::Length(1)); // confirm label
        constraints.push(Constraint::Length(3)); // confirm input
    }
    constraints.push(Constraint::Length(2)); // error
    constraints.push(Constraint::Length(1)); // gap
    constraints.push(Constraint::Length(1)); // footer

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(content);

    let mut idx = 0;

    // Title
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "TOFA",
            Style::default()
                .fg(theme::BRAND)
                .add_modifier(Modifier::BOLD),
        )))
        .alignment(Alignment::Center),
        rows[idx],
    );
    idx += 1;

    // Tagline
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "Leave your phone in your pocket.",
            Style::default().fg(theme::TEXT_MUTED),
        )))
        .alignment(Alignment::Center),
        rows[idx],
    );
    idx += 1;

    // Separator
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "─".repeat("TOFA".len() + 4),
            Style::default().fg(theme::BRAND),
        )))
        .alignment(Alignment::Center),
        rows[idx],
    );
    idx += 1;

    // Gap
    idx += 1;

    // Warning (new vault only)
    if is_new {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "⚠  Creating a new vault.",
                Style::default()
                    .fg(theme::DANGER)
                    .add_modifier(Modifier::BOLD),
            )))
            .alignment(Alignment::Center),
            rows[idx],
        );
        idx += 1;
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "Remember your passphrase — it cannot be recovered.",
                Style::default().fg(theme::DANGER),
            )))
            .alignment(Alignment::Center),
            rows[idx],
        );
        idx += 1;
        idx += 1; // gap
    }

    // Passphrase label + input
    let pass_label = if is_new {
        "Choose a passphrase"
    } else {
        "Passphrase"
    };
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            pass_label,
            Style::default().fg(theme::TEXT_MUTED),
        ))),
        rows[idx],
    );
    idx += 1;

    let input_dots = "•".repeat(state.passphrase_input.chars().count());
    let pass_active = !state.unlock_confirming;
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(input_dots, Style::default().fg(theme::TEXT_MUTED)),
            Span::styled(
                if pass_active { "▌" } else { "" },
                Style::default().fg(theme::BRAND),
            ),
        ]))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(
                    Style::default().fg(if state.unlock_error.is_some() && pass_active {
                        theme::DANGER
                    } else {
                        theme::BORDER
                    }),
                )
                .style(Style::default().bg(theme::BG)),
        ),
        rows[idx],
    );
    idx += 1;

    // Confirm passphrase (new vault, second step)
    if state.unlock_confirming {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "Confirm passphrase",
                Style::default().fg(theme::TEXT_MUTED),
            ))),
            rows[idx],
        );
        idx += 1;

        let confirm_dots = "•".repeat(state.passphrase_confirm.chars().count());
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(confirm_dots, Style::default().fg(theme::TEXT_MUTED)),
                Span::styled("▌", Style::default().fg(theme::BRAND)),
            ]))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(if state.unlock_error.is_some() {
                        theme::DANGER
                    } else {
                        theme::BORDER
                    }))
                    .style(Style::default().bg(theme::BG)),
            ),
            rows[idx],
        );
        idx += 1;
    }

    // Error message, which may need two lines
    if let Some(error) = &state.unlock_error {
        let lines = wrap(error, usize::from(content_w));
        f.render_widget(
            Paragraph::new(lines.join("\n"))
                .style(Style::default().fg(theme::DANGER))
                .alignment(Alignment::Center),
            rows[idx],
        );
    }
    idx += 1;

    // Gap
    idx += 1;

    // Footer
    let footer = if state.unlock_confirming {
        "⏎ confirm · Esc back · ^C quit"
    } else if is_new {
        "⏎ continue · ^C quit"
    } else {
        "⏎ unlock · ^C quit"
    };
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            footer,
            Style::default().fg(theme::SURFACE),
        )))
        .alignment(Alignment::Center),
        rows[idx],
    );
}
