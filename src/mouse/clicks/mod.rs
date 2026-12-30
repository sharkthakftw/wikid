use crate::app::App;
use ratatui::layout::Rect;

mod dictionary;
mod hover;
mod middle;
mod modal;
mod workspace;

#[inline]
pub(super) fn rect_contains(rect: Rect, col: u16, row: u16) -> bool {
    col >= rect.x && col < rect.x + rect.width && row >= rect.y && row < rect.y + rect.height
}

// returns first row containing a recent article
pub(super) fn get_recent_article_at_row(
    rect: Rect,
    row: u16,
    recent_articles: &[String],
    limit: usize,
    show_stats: bool,
) -> Option<&str> {
    let inner_height = (rect.height as usize).saturating_sub(2);
    if recent_articles.is_empty()
        || limit == 0
        || inner_height < (crate::ui::launch_screen::LOGO.len() + 8)
    {
        return None;
    }
    let displayed_count = limit;
    let stats_height = if show_stats { 2 } else { 0 };
    let logo_height = crate::ui::launch_screen::LOGO.len();
    let total_content_height = logo_height + 4 + stats_height + displayed_count + 2;
    let v_pad = inner_height.saturating_sub(total_content_height) / 2;
    let start_row = rect.y + 1 + (v_pad + logo_height + stats_height + 6) as u16;

    if row >= start_row && row < start_row + (displayed_count as u16) {
        let idx = (row - start_row) as usize;
        recent_articles.get(idx).map(|s| s.as_str())
    } else {
        None
    }
}

pub(super) fn get_search_result_at_row(
    rect: Rect,
    row: u16,
    scroll_offset: usize,
    items: &[crate::api::SearchResultItem],
    selected_idx: usize,
) -> Option<(usize, String)> {
    let inner_y = rect.y + 1;
    if row >= inner_y && row < rect.y + rect.height.saturating_sub(1) {
        let row_in_pane = (row - inner_y) as usize;
        let clicked_line = scroll_offset + row_in_pane;
        let inner_width = (rect.width as usize).saturating_sub(4);
        if let Some(item_idx) = crate::ui::pane_view::get_search_result_at_line(
            items,
            selected_idx,
            inner_width,
            clicked_line,
        ) {
            return Some((item_idx, items[item_idx].title.clone()));
        }
    }
    None
}

pub fn handle_left_click(
    app: &mut App,
    col: u16,
    row: u16,
    term_width: u16,
    term_height: u16,
    alt: bool,
) {
    let size = Rect::new(0, 0, term_width, term_height);

    if modal::handle_modal_left_click(app, col, row, size, term_width, term_height, alt) {
        return;
    }

    workspace::handle_workspace_left_click(app, col, row, term_width, term_height, alt);
}

pub(super) use dictionary::handle_dictionary_click;

pub fn handle_mouse_move(
    app: &mut App,
    col: u16,
    row: u16,
    term_width: u16,
    term_height: u16,
    ctrl: bool,
) {
    hover::handle_mouse_move(app, col, row, term_width, term_height, ctrl);
}

pub use middle::handle_middle_click;
