mod audio;
mod hints;
mod history;

use crate::app::{App, PaneContent};
use crate::theme;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

pub use hints::{get_center_spans, get_mode_badge};

pub fn render(f: &mut Frame, app: &App, area: Rect) {
    if area.width < 10 || area.height == 0 {
        return;
    }

    let active_pane = app.active_pane();

    let (badge_text, badge_color) = get_mode_badge(app);
    let left_spans = vec![Span::styled(
        badge_text,
        Style::default()
            .fg(theme::current().bg)
            .bg(badge_color)
            .add_modifier(Modifier::BOLD),
    )];
    let pane_status = get_right_segment(active_pane);
    let status_width = crate::ui::display_width(&pane_status);
    let left_width = (crate::ui::display_width(badge_text) + 2)
        .min((area.width as usize).saturating_sub(status_width + 3)) as u16;
    let remaining = (area.width - left_width) as usize;
    let right_budget = (remaining / 2).max(status_width + 3).min(remaining);
    let right_text = format_right_segment(
        &pane_status,
        app.auth.username(),
        right_budget.saturating_sub(3),
    );
    let right_spans = vec![Span::styled(
        format!(" {} ", right_text),
        Style::default()
            .fg(theme::current().grey)
            .add_modifier(Modifier::ITALIC),
    )];
    let right_width = (crate::ui::display_width(&right_text) + 3) as u16;

    let side_width = left_width.max(right_width);
    let center_width = (area.width as usize).saturating_sub(side_width as usize * 2);

    let center_spans = if let Some(msg) = app.status_message.get() {
        let color = if app.status_message.is_warning {
            theme::current().yellow
        } else {
            theme::current().lime
        };
        vec![Span::styled(
            msg.to_string(),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        )]
    } else {
        get_center_spans(app, active_pane, center_width)
    };

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(side_width),
            Constraint::Min(0),
            Constraint::Length(side_width),
        ])
        .split(area);

    f.render_widget(
        Paragraph::new(Line::from(left_spans)).alignment(Alignment::Left),
        chunks[0],
    );
    f.render_widget(
        Paragraph::new(Line::from(center_spans)).alignment(Alignment::Center),
        chunks[1],
    );
    f.render_widget(
        Paragraph::new(Line::from(right_spans)).alignment(Alignment::Right),
        chunks[2],
    );
}

fn format_right_segment(status: &str, username: Option<&str>, width: usize) -> String {
    let status = crate::ui::truncate_to_width(status, width);
    if let Some(username) = username {
        let separator = if status.is_empty() { "" } else { " · " };
        let username_width = width.saturating_sub(
            crate::ui::display_width(&status) + crate::ui::display_width(separator) + 3,
        );
        if username_width >= 2 {
            let username = crate::ui::truncate_with_ellipsis(username, username_width, "…");
            return format!("as {username}{separator}{status}");
        }
    }
    status
}

fn get_right_segment(active_pane: &crate::app::Pane) -> String {
    match &active_pane.content {
        PaneContent::ArticleText { parsed_doc, .. } => {
            let total_lines = parsed_doc.lines.len();
            let scroll = active_pane.scroll_offset;
            let viewport = active_pane.viewport_height.max(1);
            let max_scroll = total_lines.saturating_sub(viewport);

            if total_lines <= viewport {
                "ALL".to_string()
            } else if scroll == 0 {
                "TOP".to_string()
            } else if scroll >= max_scroll {
                "BOT".to_string()
            } else {
                let pct = (((scroll as f64) / (max_scroll as f64)) * 100.0)
                    .round()
                    .clamp(1.0, 99.0) as usize;
                format!("{}%", pct)
            }
        }
        PaneContent::SearchResults { items, .. } => {
            if !items.is_empty() {
                format!("{}/{}", active_pane.selected_idx + 1, items.len())
            } else {
                String::new()
            }
        }
        PaneContent::Empty => {
            format!("v{}", env!("CARGO_PKG_VERSION"))
        }
        PaneContent::Error(_) => "ERR".to_string(),
    }
}
