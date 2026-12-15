use super::rect_contains;
use crate::app::{App, InputMode, PaneContent};
use ratatui::layout::Rect;

pub fn handle_mouse_move(
    app: &mut App,
    col: u16,
    row: u16,
    term_width: u16,
    term_height: u16,
    ctrl: bool,
) {
    if app.input_mode == InputMode::DailyFeedModal {
        let size = Rect::new(0, 0, term_width, term_height);
        if let Some((item_idx, l_idx, _)) =
            crate::ui::modals::get_daily_feed_item_at(app, col, row, size)
            && let Some(modal) = &mut app.modals.daily_feed_modal
        {
            modal.cursor_idx = item_idx;
            modal.link_idx = l_idx;
        }
        return;
    }

    if app.input_mode != InputMode::Normal && app.input_mode != InputMode::LinkPeek {
        return;
    }

    let mut hovered_link = None;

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
                if let Some(link) = parsed_doc.links.get(link_idx)
                    && !link.is_external()
                    && !link.title.starts_with("#cite_ref")
                    && link.text.trim() != "^"
                {
                    hovered_link = Some((link.title.clone(), link.text.clone()));
                }
            }
        }
    } else if row >= 1 && row < term_height.saturating_sub(1) {
        let main_rect = Rect::new(0, 1, term_width, term_height.saturating_sub(2));
        let tab = app.active_tab_mut();
        let rects = tab.layout_root.compute_rects(main_rect);

        for (pane_idx, rect) in rects {
            if rect_contains(rect, col, row) {
                let pane = &mut tab.panes[pane_idx];
                if let PaneContent::ArticleText { parsed_doc, .. } = &pane.content
                    && let Some(link_idx) = crate::ui::pane_view::get_link_at_coord(
                        parsed_doc,
                        pane.scroll_offset,
                        rect,
                        col,
                        row,
                    )
                {
                    pane.selected_link_idx = Some(link_idx);
                    if let Some(link) = parsed_doc.links.get(link_idx)
                        && !link.is_external()
                        && !link.title.starts_with("#cite_ref")
                        && link.text.trim() != "^"
                    {
                        hovered_link = Some((link.title.clone(), link.text.clone()));
                    }
                }
                break;
            }
        }
    }

    if ctrl {
        if let Some((title, raw_target)) = hovered_link {
            if app.modals.link_peek.as_ref().map(|p| &p.raw_target) != Some(&raw_target) {
                app.open_link_peek(title, raw_target, col, row);
            }
        } else if app.input_mode == InputMode::LinkPeek {
            app.close_link_peek();
        }
    } else if app.input_mode == InputMode::LinkPeek {
        app.close_link_peek();
    }
}
