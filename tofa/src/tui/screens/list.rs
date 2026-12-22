use super::parts::help;
use crate::theme::{palette as theme, voice};
use crate::tui::state::AppState;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};
use std::time::SystemTime;
use tofa_core::{
    qr::OtpMeta,
    totp::{format_code, generate_code_now, mask_code, seconds_remaining_now},
    VaultEntry,
};
use unicode_width::UnicodeWidthStr;

/// The accounts that `entries` lists, out of `total` in the vault.
pub fn render(
    f: &mut Frame,
    area: Rect,
    state: &mut AppState,
    entries: &[&VaultEntry],
    total: usize,
) {
    f.render_widget(Block::default().style(Style::default().bg(theme::BG)), area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(1),
            Constraint::Length(2),
        ])
        .split(area);

    render_header(f, chunks[0], state, entries, total);
    render_list(f, chunks[1], state, entries);
    render_footer(f, chunks[2], state);
}

fn render_header(
    f: &mut Frame,
    area: Rect,
    state: &AppState,
    entries: &[&VaultEntry],
    total: usize,
) {
    // Use the selected entry's period for the header timer, fall back to 30s
    let secs = entries
        .get(state.selected)
        .map_or(30, |entry| seconds_remaining_now(entry));
    let timer_col = theme::timer_color(secs);
    let brand = Style::default().fg(theme::BRAND);
    let searched = state.searching || !state.search.is_empty();
    let count = if searched {
        format!("[{}/{total}]", entries.len())
    } else {
        format!("[{total}]")
    };

    let mut left = Line::from(vec![
        Span::styled("TOFA", brand.add_modifier(Modifier::BOLD)),
        Span::raw(" "),
        Span::styled(count, brand.bg(theme::SURFACE)),
    ]);
    if searched {
        left.push_span(Span::styled("  / ", brand));
        left.push_span(Span::styled(
            state.search.clone(),
            Style::default().fg(theme::TEXT),
        ));
    }
    if state.searching {
        left.push_span(Span::styled("▌", brand));
    }
    let right = Line::from(vec![Span::styled(
        format!("{}s", secs),
        Style::default().fg(timer_col),
    )]);

    f.render_widget(
        Paragraph::new(left).style(Style::default().bg(theme::SURFACE)),
        Rect {
            x: area.x,
            y: area.y,
            width: area.width / 2,
            height: 1,
        },
    );
    f.render_widget(
        Paragraph::new(right)
            .alignment(Alignment::Right)
            .style(Style::default().bg(theme::SURFACE)),
        Rect {
            x: area.x + area.width / 2,
            y: area.y,
            width: area.width - area.width / 2,
            height: 1,
        },
    );
    f.render_widget(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::default().fg(theme::BORDER))
            .style(Style::default().bg(theme::SURFACE)),
        Rect {
            x: area.x,
            y: area.y,
            width: area.width,
            height: 2,
        },
    );
}

fn label(entry: &VaultEntry) -> String {
    let (issuer, account) = OtpMeta::split_name(&entry.name);
    if issuer.is_empty() || account.is_empty() {
        entry.name.clone()
    } else {
        format!("{issuer} · {account}")
    }
}

const BAR: u64 = 20;

/// How much of the period is left, `width` columns for a whole one.
fn expiry_bar(entry: &VaultEntry, now_ms: u64) -> String {
    const EIGHTHS: [&str; 8] = ["", "▏", "▎", "▍", "▌", "▋", "▊", "▉"];
    let period = u64::from(entry.period) * 1000;
    let left = now_ms.checked_rem(period).map_or(0, |past| period - past);
    let eighths = left * BAR * 8 / period.max(1);
    let full = "█".repeat((eighths / 8) as usize);
    let bar = format!("{full}{}", EIGHTHS[(eighths % 8) as usize]);
    format!("{bar:<width$}", width = BAR as usize)
}

fn render_list(f: &mut Frame, area: Rect, state: &mut AppState, entries: &[&VaultEntry]) {
    if entries.is_empty() && !state.search.is_empty() {
        let message = voice::NO_MATCH.replace("{query}", &state.search);
        f.render_widget(
            Paragraph::new(message).style(Style::default().fg(theme::TEXT_MUTED)),
            area,
        );
    }
    let now_ms = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let labels: Vec<String> = entries.iter().map(|entry| label(entry)).collect();
    let label_width = labels.iter().map(|l| l.width()).max().unwrap_or(0);
    let codes: Vec<String> = entries
        .iter()
        .enumerate()
        .map(|(i, entry)| {
            if state.codes_hidden && i != state.selected {
                return mask_code(entry).to_string();
            }
            generate_code_now(entry).map_or_else(|_| "------".to_string(), |c| format_code(&c))
        })
        .collect();
    let code_width = codes.iter().map(|c| c.width()).max().unwrap_or(0);

    let mut width = 0;
    let items: Vec<ListItem> = entries
        .iter()
        .enumerate()
        .map(|(i, entry)| {
            let selected = i == state.selected;
            let shown = selected || !state.codes_hidden;
            let secs = seconds_remaining_now(entry);
            let timer = theme::timer_color(secs);
            let (cursor, label_style, code_colour, bar_colour) = if selected {
                let style = Style::default().fg(theme::TEXT).bold();
                ("› ", style, timer, timer)
            } else {
                let style = Style::default().fg(theme::TEXT_MUTED);
                let code = if shown {
                    theme::TEXT_MUTED
                } else {
                    theme::SURFACE
                };
                ("  ", style, code, theme::SURFACE)
            };
            let (bar, seconds) = if shown {
                (expiry_bar(entry, now_ms), format!("{secs:>2}s"))
            } else {
                (String::new(), String::new())
            };
            let pad = |text: &str, width: usize| " ".repeat(width - text.width());
            let content = Line::from(vec![
                Span::styled(cursor, Style::default().fg(theme::BRAND)),
                Span::styled(labels[i].clone(), label_style),
                Span::raw(pad(&labels[i], label_width) + "  "),
                Span::styled(codes[i].clone(), Style::default().fg(code_colour)),
                Span::raw(pad(&codes[i], code_width) + " "),
                Span::styled(bar, Style::default().fg(bar_colour)),
                Span::raw(" "),
                Span::styled(seconds, Style::default().fg(timer)),
            ]);
            width = width.max(content.width());
            let separator = Line::styled(
                "─".repeat(label_width + code_width + BAR as usize + 9),
                Style::default().fg(theme::BORDER),
            );
            ListItem::new(vec![content, separator])
        })
        .collect();

    state.list_area = Rect {
        width: area.width.min(width as u16),
        ..area
    };
    let selected = (!entries.is_empty()).then_some(state.selected);
    state.list_scroll.select(selected);
    f.render_stateful_widget(List::new(items), area, &mut state.list_scroll);
}

fn render_footer(f: &mut Frame, area: Rect, state: &AppState) {
    f.render_widget(
        Block::default()
            .borders(Borders::TOP)
            .border_style(Style::default().fg(theme::BORDER))
            .style(Style::default().bg(theme::BG)),
        area,
    );
    let keys: &[(&str, &str)] = if state.searching {
        &[("↑↓", "nav"), ("⏎", "keep"), ("esc", "show all")]
    } else {
        &[
            ("spc", "view"),
            ("/", "find"),
            ("h", if state.codes_hidden { "show" } else { "hide" }),
            ("a", "add"),
            ("d", "del"),
            ("y", "copy"),
            ("u", "URI"),
            ("e", "export"),
            ("l", "lock"),
            ("q", "quit"),
        ]
    };
    f.render_widget(
        help(keys),
        Rect {
            y: area.y + 1,
            height: 1,
            ..area
        },
    );
}
