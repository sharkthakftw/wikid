use super::utils::{
    compute_centered_scroll, compute_two_column_modal_areas, create_modal_block,
    create_selectable_line, render_selectable_list_column,
};
use crate::app::App;
use crate::theme;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Style, Stylize},
    text::{Line, Span},
};

pub fn compute_highlights_modal_areas(size: Rect) -> (Rect, Rect, Rect) {
    compute_two_column_modal_areas(80, 80, 35, size)
}

pub fn get_highlights_item_at(
    app: &App,
    is_right: bool,
    area: Rect,
    target_y: u16,
) -> Option<usize> {
    if target_y <= area.y || target_y >= area.y + area.height.saturating_sub(1) {
        return None;
    }
    let modal = &app.modals.highlights_modal;
    let store = &app.user_data.highlights;
    let (cursor_idx, total) = if is_right {
        (modal.highlight_idx, modal.selected_article(store)?.1.len())
    } else {
        (modal.article_idx, store.articles.len())
    };
    let visible_rows = area.height.saturating_sub(2) as usize;
    let scroll = compute_centered_scroll(cursor_idx, visible_rows, total);
    let idx = scroll + (target_y - (area.y + 1)) as usize;
    (idx < total).then_some(idx)
}

pub fn render_highlights_modal(f: &mut Frame, app: &App, size: Rect) {
    let modal = &app.modals.highlights_modal;
    let store = &app.user_data.highlights;
    let rounded = app.user_data.config.ui.rounded_borders;
    let icon = if app.user_data.config.ui.icons {
        "󰸱"
    } else {
        ""
    };
    let border_color = |focused: bool| {
        if focused {
            theme::current().lime
        } else {
            theme::current().grey
        }
    };

    let (container_area, left_area, right_area) = compute_highlights_modal_areas(size);
    f.render_widget(ratatui::widgets::Clear, container_area);
    f.render_widget(
        create_modal_block(icon, "highlights", theme::current().lime, rounded),
        container_area,
    );

    let text_width = |area: Rect, reserved: usize| (area.width as usize).saturating_sub(reserved);
    let mut article_lines = Vec::new();
    for (idx, (title, highlights)) in store.articles.iter().enumerate() {
        let suffix = format!(" ({})", highlights.len());
        article_lines.push(create_selectable_line(
            &crate::ui::truncate_with_ellipsis(title, text_width(left_area, 5 + suffix.len()), "…"),
            idx == modal.article_idx,
            !modal.focus_right,
            theme::current().lime,
            Some(&suffix),
        ));
    }
    if article_lines.is_empty() {
        article_lines.push(Line::from(Span::styled(
            " no highlights yet.",
            Style::default().fg(theme::current().grey).italic(),
        )));
    }
    render_selectable_list_column(
        f,
        left_area,
        create_modal_block("", "articles", border_color(!modal.focus_right), rounded),
        article_lines,
        modal.article_idx,
        store.articles.len(),
    );

    let (right_title, highlights) = match modal.selected_article(store) {
        Some((title, highlights)) => (format!("from '{}'", title.to_lowercase()), highlights),
        None => ("text".to_string(), [].as_slice()),
    };
    let mut highlight_lines = Vec::new();
    for (idx, highlight) in highlights.iter().enumerate() {
        highlight_lines.push(create_selectable_line(
            &crate::ui::truncate_with_ellipsis(&highlight.text, text_width(right_area, 5), "…"),
            idx == modal.highlight_idx,
            modal.focus_right,
            theme::current().lime,
            None,
        ));
    }
    if highlight_lines.is_empty() {
        highlight_lines.push(Line::from(Span::styled(
            " select text in an article and press h.",
            Style::default().fg(theme::current().grey).italic(),
        )));
    }
    render_selectable_list_column(
        f,
        right_area,
        create_modal_block("", &right_title, border_color(modal.focus_right), rounded),
        highlight_lines,
        modal.highlight_idx,
        highlights.len(),
    );
}
