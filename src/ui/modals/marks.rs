use super::utils::render_modal_container_at;
use crate::app::{App, PaneContent};
use crate::theme;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::Paragraph,
};

pub fn compute_marks_modal_area(size: Rect, row_count: usize) -> Rect {
    let width = size.width.saturating_sub(4).clamp(32, 64);
    let height = ((row_count.max(1) as u16) + 2).min(size.height.saturating_sub(4));
    let x = size.x + size.width.saturating_sub(width) / 2;
    let y = size.y + size.height.saturating_sub(height) / 2;
    Rect::new(x, y, width, height)
}

pub fn render_marks_modal(f: &mut Frame, app: &App, size: Rect) {
    let pane = app.active_pane();
    let mut entries: Vec<(char, usize)> = pane.marks.iter().map(|(&k, &v)| (k, v)).collect();
    entries.sort_by_key(|&(k, _)| k);

    let area = compute_marks_modal_area(size, entries.len());
    let icon = if app.user_data.config.ui.icons {
        "󰃀"
    } else {
        ""
    };
    let inner = render_modal_container_at(
        f,
        area,
        icon,
        "marks",
        theme::current().yellow,
        app.user_data.config.ui.rounded_borders,
    );

    if inner.width < 4 || inner.height == 0 {
        return;
    }

    let lines = if entries.is_empty() {
        vec![Line::from(Span::styled(
            " no marks set (ctrl-m <a-z> to set)",
            Style::default().fg(theme::current().grey).italic(),
        ))]
    } else {
        let max_rows = inner.height as usize;
        let max_line_w = inner.width as usize;
        let selected_idx = app.workspace.mark_cursor_idx.min(entries.len() - 1);
        entries
            .into_iter()
            .take(max_rows)
            .enumerate()
            .map(|(idx, (k, line_idx))| {
                let prefix = format!(" {}: {} ", k, line_idx + 1);
                let avail = max_line_w.saturating_sub(crate::ui::display_width(&prefix));
                let preview = if let PaneContent::ArticleText { parsed_doc, .. } = &pane.content {
                    parsed_doc
                        .lines
                        .iter()
                        .skip(line_idx)
                        .find_map(|l| {
                            let raw: String = l.spans.iter().map(|s| s.content.as_ref()).collect();
                            let trimmed = raw.trim();
                            (!trimmed.is_empty())
                                .then(|| crate::ui::truncate_with_ellipsis(trimmed, avail, "…"))
                        })
                        .unwrap_or_default()
                } else {
                    String::new()
                };

                let underline = if idx == selected_idx {
                    Modifier::UNDERLINED
                } else {
                    Modifier::empty()
                };

                Line::from(vec![
                    Span::styled(
                        format!(" {}: ", k),
                        Style::default()
                            .fg(theme::current().yellow)
                            .bold()
                            .add_modifier(underline),
                    ),
                    Span::styled(
                        format!("{} ", line_idx + 1),
                        Style::default()
                            .fg(theme::current().teal)
                            .add_modifier(underline),
                    ),
                    Span::styled(
                        preview,
                        Style::default()
                            .fg(theme::current().fg)
                            .add_modifier(underline),
                    ),
                ])
            })
            .collect()
    };

    f.render_widget(
        Paragraph::new(lines).style(Style::default().bg(theme::current().bg)),
        inner,
    );
}
