use crate::theme;
use ratatui::style::{Modifier, Style};
use ratatui::text::Span;

pub fn build_history_trail(pane: &crate::app::Pane, available_width: usize) -> Vec<Span<'static>> {
    let Some(cur_title) = pane.loading_title.as_deref().or_else(|| pane.title_ref()) else {
        return Vec::new();
    };

    let mut spans = Vec::new();
    let back_len = pane.history_back.len();
    let start_idx = back_len.saturating_sub(2);
    let back_items = &pane.history_back[start_idx..];
    let forward_count = pane.history_forward.len().min(2);
    let fwd_items = pane.history_forward.iter().rev().take(2);

    let total_items = 1 + back_items.len() + forward_count;
    let overhead = (back_items.len() + forward_count) * ratatui::text::Span::raw(" › ").width()
        + if start_idx > 0 {
            ratatui::text::Span::raw("… › ").width()
        } else {
            0
        }
        + if pane.history_forward.len() > 2 {
            ratatui::text::Span::raw(" › …").width()
        } else {
            0
        };
    let budget = available_width.saturating_sub(overhead);
    if budget < total_items {
        return vec![Span::styled(
            truncate_trail_title(cur_title, available_width),
            Style::default()
                .fg(theme::current().lime)
                .add_modifier(Modifier::BOLD),
        )];
    }
    let side_max = (budget / total_items).min(35);
    let current_item_count = 1;
    let side_item_count = total_items - current_item_count;
    let cur_max = (budget - side_max * side_item_count).min(45);

    if start_idx > 0 {
        spans.push(Span::styled(
            "…",
            Style::default().fg(theme::current().grey),
        ));
        spans.push(Span::styled(
            " › ",
            Style::default().fg(theme::current().grey),
        ));
    }

    for title in back_items {
        spans.push(Span::styled(
            truncate_trail_title(title, side_max),
            Style::default().fg(theme::current().grey),
        ));
        spans.push(Span::styled(
            " › ",
            Style::default().fg(theme::current().grey),
        ));
    }

    spans.push(Span::styled(
        truncate_trail_title(cur_title, cur_max),
        Style::default()
            .fg(theme::current().lime)
            .add_modifier(Modifier::BOLD),
    ));

    for title in fwd_items {
        spans.push(Span::styled(
            " › ",
            Style::default().fg(theme::current().grey),
        ));
        spans.push(Span::styled(
            truncate_trail_title(title, side_max),
            Style::default().fg(theme::current().grey),
        ));
    }

    if pane.history_forward.len() > 2 {
        spans.push(Span::styled(
            " › …",
            Style::default().fg(theme::current().grey),
        ));
    }

    spans
}

fn truncate_trail_title(title: &str, max_len: usize) -> String {
    let lower = title.to_lowercase();
    crate::ui::truncate_with_ellipsis(&lower, max_len, "…")
}
