use super::rect_contains;
use super::{get_recent_article_at_row, get_search_result_at_row};
use crate::app::{App, InputMode, PaneContent};
use ratatui::layout::Rect;

pub(super) fn handle_workspace_left_click(
    app: &mut App,
    col: u16,
    row: u16,
    term_width: u16,
    term_height: u16,
    alt: bool,
) {
    if app.input_mode != InputMode::Normal {
        return;
    }

    if app.workspace.zen_mode {
        let zen_rect = crate::ui::compute_zen_area(Rect::new(0, 0, term_width, term_height));
        if rect_contains(zen_rect, col, row) {
            let pane = app.active_pane_mut();
            if let PaneContent::ArticleText { parsed_doc, .. } = &pane.content {
                if let Some(link_idx) = crate::ui::pane_view::get_link_at_coord(
                    parsed_doc,
                    pane.scroll_offset,
                    zen_rect,
                    col,
                    row,
                ) {
                    pane.selected_link_idx = Some(link_idx);
                    if alt {
                        app.activate_selected_in_new_tab();
                    } else {
                        app.activate_selected(term_height);
                    }
                } else if let Some(img) = crate::ui::pane_view::get_image_at_coord(
                    parsed_doc,
                    pane.scroll_offset,
                    zen_rect,
                    col,
                    row,
                ) {
                    let path = pane
                        .loaded_images
                        .get(&img.url)
                        .cloned()
                        .or_else(|| crate::graphics::cache::get_cached_image_path(&img.url));
                    app.open_image_modal(img.url, img.alt, img.caption, path);
                }
            }
        }
        return;
    }

    if row == 0 {
        if let Some(tab_idx) = crate::ui::tab_bar::get_tab_at_col(app, term_width, col) {
            app.switch_to_tab(tab_idx);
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
                            if alt {
                                app.new_tab();
                            }
                            app.open_article(&title);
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
                            let title = title.to_string();
                            if alt {
                                app.new_tab();
                            }
                            app.open_article(&title);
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
                            if alt {
                                app.activate_selected_in_new_tab();
                            } else {
                                app.activate_selected(term_height);
                            }
                        } else if let Some(img) = crate::ui::pane_view::get_image_at_coord(
                            parsed_doc,
                            pane.scroll_offset,
                            rect,
                            col,
                            row,
                        ) {
                            let path = pane.loaded_images.get(&img.url).cloned().or_else(|| {
                                crate::graphics::cache::get_cached_image_path(&img.url)
                            });
                            app.open_image_modal(img.url, img.alt, img.caption, path);
                        }
                    }
                    _ => {}
                }
                break;
            }
        }
    }
}
