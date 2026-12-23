use super::{get_recent_article_at_row, get_search_result_at_row, rect_contains};
use crate::app::{App, InputMode, PaneContent};
use ratatui::layout::Rect;

pub fn handle_middle_click(app: &mut App, col: u16, row: u16, term_width: u16, term_height: u16) {
    let size = Rect::new(0, 0, term_width, term_height);

    if row == 0 {
        if let Some(tab_idx) = crate::ui::tab_bar::get_tab_at_col(app, term_width, col) {
            app.close_tab(tab_idx);
        }
        return;
    }

    if app.user_data.feed.active {
        if let Some(item) = app.user_data.feed.current_item().cloned() {
            app.open_article_in_background_tab(&item.title);
        }
        return;
    }

    if app.input_mode == InputMode::DailyFeedModal {
        if let Some((_, _, target)) = crate::ui::modals::get_daily_feed_item_at(app, col, row, size)
        {
            app.open_article_in_background_tab(&target);
        }
        return;
    }

    if app.input_mode != InputMode::Normal {
        return;
    }

    if app.workspace.zen_mode {
        let zen_rect = crate::ui::compute_zen_area(Rect::new(0, 0, term_width, term_height));
        if rect_contains(zen_rect, col, row) {
            let pane = app.active_pane_mut();
            if let PaneContent::ArticleText { parsed_doc, .. } = &pane.content
                && let Some(link_idx) = crate::ui::pane_view::get_link_at_coord(
                    parsed_doc,
                    pane.scroll_offset,
                    zen_rect,
                    col,
                    row,
                )
            {
                pane.selected_link_idx = Some(link_idx);
                app.activate_selected_in_background_tab();
            }
        }
        return;
    }

    if row >= 1 && row < term_height.saturating_sub(1) {
        let main_rect = Rect::new(0, 1, term_width, term_height.saturating_sub(2));
        let tab = app.active_tab_mut();
        let rects = tab.layout_root.compute_rects(main_rect);

        for (pane_idx, rect) in rects {
            if rect_contains(rect, col, row) {
                tab.active_pane_idx = pane_idx;
                let pane = &mut tab.panes[pane_idx];
                match &pane.content {
                    PaneContent::SearchResults { items, .. } => {
                        if let Some((item_idx, title)) = get_search_result_at_row(
                            rect,
                            row,
                            pane.scroll_offset,
                            items,
                            pane.selected_idx,
                        ) {
                            pane.selected_idx = item_idx;
                            app.open_article_in_background_tab(&title);
                        }
                    }
                    PaneContent::Empty => {
                        let recent_articles = app.get_continue_reading_articles();
                        if let Some(title) = get_recent_article_at_row(
                            rect,
                            row,
                            &recent_articles,
                            app.recent_display_limit(),
                            app.user_data.config.ui.stats,
                        ) {
                            app.open_article_in_background_tab(title);
                        }
                    }
                    PaneContent::ArticleText { parsed_doc, .. } => {
                        if let Some(link_idx) = crate::ui::pane_view::get_link_at_coord(
                            parsed_doc,
                            pane.scroll_offset,
                            rect,
                            col,
                            row,
                        ) {
                            pane.selected_link_idx = Some(link_idx);
                            app.activate_selected_in_background_tab();
                        }
                    }
                    _ => {}
                }
                break;
            }
        }
    }
}
