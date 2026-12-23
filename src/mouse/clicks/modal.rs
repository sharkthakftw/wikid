use super::super::scrollbar::active_pane_rect;
use super::rect_contains;
use crate::app::{App, InputMode, PaneContent};
use ratatui::layout::{Constraint, Direction, Layout, Rect};

pub(super) fn handle_modal_left_click(
    app: &mut App,
    col: u16,
    row: u16,
    size: Rect,
    term_width: u16,
    term_height: u16,
    alt: bool,
) -> bool {
    if app.workspace.pending_mark == Some(crate::app::PendingMark::Jump) {
        let mut keys: Vec<char> = app.active_pane().marks.keys().copied().collect();
        keys.sort_unstable();
        let area = crate::ui::modals::compute_marks_modal_area(size, keys.len());
        if !rect_contains(area, col, row) {
            app.workspace.pending_mark = None;
            return true;
        }
        let inner_y = area.y + 1;
        if row >= inner_y && row < area.y + area.height.saturating_sub(1) {
            let idx = (row - inner_y) as usize;
            if let Some(&mark_key) = keys.get(idx) {
                app.workspace.pending_mark = None;
                if let Some(&target) = app.active_pane().marks.get(&mark_key) {
                    let cur = app.active_pane().scroll_offset;
                    let pane = app.active_pane_mut();
                    pane.intra_jump_back.push(cur);
                    pane.intra_jump_forward.clear();
                    pane.scroll_offset = target;
                    app.clamp_link_selection_to_viewport(term_height);
                    app.set_status_message(format!("jumped to mark '{}'", mark_key));
                }
            }
        }
        return true;
    }

    if app.user_data.feed.active {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(1)])
            .split(size);
        let inner_area = chunks[0];
        let card_area = crate::ui::feed::compute_feed_card_area(inner_area);

        if row == card_area.y + card_area.height.saturating_sub(1)
            && col >= card_area.x + card_area.width.saturating_sub(14)
        {
            app.toggle_feed_like();
        } else if let Some(item) = app.user_data.feed.current_item().cloned() {
            app.user_data.feed.active = false;
            if alt {
                app.new_tab();
            }
            app.open_article(&item.title);
        }
        return true;
    }

    if app.input_mode == InputMode::DailyFeedModal {
        if let Some(modal) = &mut app.modals.daily_feed_modal {
            let area = crate::ui::modals::compute_daily_feed_modal_area(size, modal.kind);
            if !rect_contains(area, col, row) {
                app.close_daily_feed_modal();
                return true;
            }

            if modal.kind == crate::ui::modals::DailyFeedKind::OnThisDay
                && let Some(tab) =
                    crate::ui::modals::get_otd_tab_at(area, col, row, app.daily_feed.as_ref())
            {
                if modal.otd_tab != tab {
                    modal.select_otd_tab(tab);
                }
                return true;
            }

            if let Some(target) = crate::ui::modals::get_daily_feed_link_at(app, col, row, size)
                && !target.is_empty()
            {
                app.close_daily_feed_modal();
                if alt {
                    app.new_tab();
                }
                app.open_article(&target);
                return true;
            }
        }
        return true;
    }

    match app.input_mode {
        InputMode::Help
            if !rect_contains(crate::ui::modals::compute_help_modal_area(size), col, row) =>
        {
            app.input_mode = InputMode::Normal;
            return true;
        }
        InputMode::QrModal
            if !rect_contains(crate::ui::modals::compute_qr_modal_area(size), col, row) =>
        {
            app.close_qr_modal();
            return true;
        }
        InputMode::ImageModal
            if !rect_contains(crate::ui::modals::compute_image_modal_area(size), col, row) =>
        {
            app.close_image_modal();
            return true;
        }
        InputMode::Search
            if !rect_contains(
                crate::ui::modals::search::compute_search_modal_area(size),
                col,
                row,
            ) =>
        {
            app.input_mode = InputMode::Normal;
            return true;
        }
        InputMode::Help | InputMode::QrModal | InputMode::ImageModal | InputMode::Search => {
            return true;
        }
        _ => {}
    }

    if matches!(
        app.input_mode,
        InputMode::CreateNewList | InputMode::SleepTimerPrompt
    ) {
        let area = crate::ui::modals::compute_search_modal_area(size);
        if !rect_contains(area, col, row) {
            app.modals.search_modal.input.clear();
            app.modals.search_modal.cursor_pos = 0;
            app.input_mode = if app.input_mode == InputMode::CreateNewList {
                app.modals.lists_modal.create_return_mode.clone()
            } else {
                InputMode::Normal
            };
        }
        return true;
    }

    if app.input_mode == InputMode::Settings {
        let area = crate::ui::modals::compute_settings_modal_area(size);
        let inner = Rect::new(
            area.x + 1,
            area.y + 1,
            area.width.saturating_sub(2),
            area.height.saturating_sub(2),
        );

        if !rect_contains(area, col, row) {
            app.input_mode = InputMode::Normal;
            return true;
        }

        if let Some((idx, item, val_start_x)) = crate::ui::modals::settings::get_setting_row_at(
            inner,
            row,
            app.modals.settings_modal.cursor_idx,
        ) {
            app.modals.settings_modal.cursor_idx = idx;
            let is_numeric = matches!(
                item,
                crate::app::SettingItem::ScrollLines
                    | crate::app::SettingItem::SearchLimit
                    | crate::app::SettingItem::NetworkTimeout
                    | crate::app::SettingItem::CacheLifetime
                    | crate::app::SettingItem::ScrollSpeed
            );
            if is_numeric {
                if col >= val_start_x {
                    let rel_col = col - val_start_x;
                    if rel_col <= 3 {
                        app.adjust_selected_setting(-1);
                    } else if rel_col >= 11 {
                        app.adjust_selected_setting(1);
                    } else {
                        app.adjust_selected_setting(0);
                    }
                }
            } else {
                app.adjust_selected_setting(0);
            }
        }
        return true;
    }

    if app.input_mode == InputMode::CategoryOnboarding {
        let area = crate::ui::modals::compute_onboarding_modal_area(size);
        if !rect_contains(area, col, row) {
            app.input_mode = InputMode::Normal;
            return true;
        }
        match crate::ui::modals::onboarding::get_onboarding_row_at(area, row) {
            Some(crate::ui::modals::onboarding::OnboardingHit::Category(idx)) => {
                app.modals.onboarding.cursor_idx = idx;
                if let Some(val) = app.modals.onboarding.selected.get_mut(idx) {
                    *val = !*val;
                }
            }
            Some(crate::ui::modals::onboarding::OnboardingHit::Submit) => {
                app.submit_category_onboarding();
            }
            None => {}
        }
        return true;
    }

    if app.input_mode == InputMode::Categories {
        let (container_area, left_area, right_area) =
            crate::ui::modals::compute_categories_modal_areas(size);

        if !rect_contains(container_area, col, row) {
            app.input_mode = InputMode::Normal;
            return true;
        }

        if rect_contains(left_area, col, row) {
            app.modals.categories_modal.focus_right = false;
            if let Some(clicked_cat_idx) =
                crate::ui::modals::get_category_item_at(app, false, left_area, row)
            {
                app.modals.categories_modal.cursor_idx = clicked_cat_idx;
                app.modals.categories_modal.article_cursor_idx = 0;
                let pane = app.active_pane();
                if let PaneContent::ArticleText { parsed_doc, .. } = &pane.content
                    && let Some(cat) = parsed_doc.categories.get(clicked_cat_idx)
                {
                    let cat = cat.clone();
                    app.fetch_category_members_if_needed(&cat);
                }
            }
        } else if rect_contains(right_area, col, row) {
            app.modals.categories_modal.focus_right = true;
            if let Some(clicked_art_idx) =
                crate::ui::modals::get_category_item_at(app, true, right_area, row)
            {
                let pane = app.active_pane();
                let target_title =
                    if let PaneContent::ArticleText { parsed_doc, .. } = &pane.content {
                        let selected_cat_idx = app
                            .modals
                            .categories_modal
                            .cursor_idx
                            .min(parsed_doc.categories.len().saturating_sub(1));
                        parsed_doc.categories.get(selected_cat_idx).and_then(|cat| {
                            app.modals
                                .categories_modal
                                .cached_members
                                .get(cat)
                                .and_then(|members| members.get(clicked_art_idx).cloned())
                        })
                    } else {
                        None
                    };

                if let Some(title) = target_title {
                    app.modals.categories_modal.article_cursor_idx = clicked_art_idx;
                    app.input_mode = InputMode::Normal;
                    if alt {
                        app.new_tab();
                    }
                    app.open_article(&title);
                }
            }
        }
        return true;
    }

    if app.input_mode == InputMode::Highlights {
        let (container_area, left_area, right_area) =
            crate::ui::modals::compute_highlights_modal_areas(size);

        if !rect_contains(container_area, col, row) {
            app.input_mode = InputMode::Normal;
            return true;
        }

        if rect_contains(left_area, col, row) {
            app.modals.highlights_modal.focus_right = false;
            if let Some(idx) = crate::ui::modals::get_highlights_item_at(app, false, left_area, row)
            {
                app.modals.highlights_modal.article_idx = idx;
                app.modals.highlights_modal.highlight_idx = 0;
            }
        } else if rect_contains(right_area, col, row) {
            app.modals.highlights_modal.focus_right = true;
            if let Some(idx) = crate::ui::modals::get_highlights_item_at(app, true, right_area, row)
            {
                app.modals.highlights_modal.highlight_idx = idx;
                app.open_selected_highlight(alt, term_height);
            }
        }
        return true;
    }

    if app.input_mode == InputMode::SaveToList {
        let area = crate::ui::modals::compute_save_to_list_modal_area(size);
        if !rect_contains(area, col, row) {
            app.input_mode = InputMode::Normal;
            return true;
        }
        match crate::ui::modals::lists::get_save_to_list_item_at(app, area, row) {
            Some(crate::ui::modals::lists::SaveToListHit::Toggle(idx)) => {
                app.modals.lists_modal.save_cursor_idx = idx;
                let custom_lists: Vec<_> = app
                    .user_data
                    .saved_lists
                    .lists
                    .iter()
                    .filter(|l| l.id != "liked")
                    .cloned()
                    .collect();
                if let Some(list) = custom_lists.get(idx) {
                    let list_id = list.id.clone();
                    let target_title = app.modals.lists_modal.target_title.clone();
                    app.user_data
                        .saved_lists
                        .toggle_article_in_list(&list_id, &target_title);
                }
            }
            Some(crate::ui::modals::lists::SaveToListHit::CreateNew) => {
                let custom_lists_count = app
                    .user_data
                    .saved_lists
                    .lists
                    .iter()
                    .filter(|l| l.id != "liked")
                    .count();
                app.modals.lists_modal.save_cursor_idx = custom_lists_count;
                app.modals.search_modal.input.clear();
                app.modals.search_modal.cursor_pos = 0;
                app.modals.lists_modal.create_return_mode = InputMode::SaveToList;
                app.input_mode = InputMode::CreateNewList;
            }
            None => {}
        }
        return true;
    }

    if app.input_mode == InputMode::Confirm {
        let area = crate::ui::modals::compute_confirm_modal_area(size);
        if !rect_contains(area, col, row) {
            app.input_mode = InputMode::Normal;
            app.modals.confirm_action = None;
            return true;
        }
        if let Some(c) = crate::ui::modals::lists::get_confirm_button_at(app, area, col, row) {
            crate::keybinds::confirm::handle_confirm_mode(
                app,
                crossterm::event::KeyEvent::new(
                    crossterm::event::KeyCode::Char(c),
                    crossterm::event::KeyModifiers::empty(),
                ),
            );
        }
        return true;
    }

    if app.active_pane().toc_focused {
        let container_rect = active_pane_rect(app, term_width, term_height);
        let toc_area = crate::ui::modals::compute_toc_modal_area(container_rect);
        if !rect_contains(toc_area, col, row) {
            app.active_pane_mut().toc_focused = false;
            return true;
        }
        let pane = app.active_pane_mut();
        if let PaneContent::ArticleText { parsed_doc, .. } = &pane.content {
            let current_scroll = pane.scroll_offset;
            let active_heading_idx = parsed_doc
                .headings
                .iter()
                .rposition(|h| h.line_idx <= current_scroll)
                .unwrap_or(0);
            let selected_idx = pane.selected_toc_idx.unwrap_or(active_heading_idx);

            if let Some(clicked_idx) =
                crate::ui::modals::toc::get_toc_heading_at(parsed_doc, selected_idx, toc_area, row)
            {
                pane.selected_toc_idx = Some(clicked_idx);
                app.activate_toc_selection(term_height);
            }
        }
        return true;
    }

    if app.input_mode == InputMode::SavedListsViewer {
        let (container_area, left_area, right_area) =
            crate::ui::modals::lists::compute_saved_lists_viewer_areas(size);

        if !rect_contains(container_area, col, row) {
            app.input_mode = InputMode::Normal;
            return true;
        }

        if rect_contains(left_area, col, row) {
            app.modals.lists_modal.viewer_focus_right = false;
            if let Some(clicked_list_idx) =
                crate::ui::modals::lists::get_saved_lists_viewer_item_at(app, false, left_area, row)
            {
                app.modals.lists_modal.viewer_list_idx = clicked_list_idx;
                app.modals.lists_modal.viewer_article_idx = 0;
            }
        } else if rect_contains(right_area, col, row) {
            app.modals.lists_modal.viewer_focus_right = true;
            if let Some(clicked_art_idx) =
                crate::ui::modals::lists::get_saved_lists_viewer_item_at(app, true, right_area, row)
                && let Some(list) = app
                    .user_data
                    .saved_lists
                    .lists
                    .get(app.modals.lists_modal.viewer_list_idx)
                && clicked_art_idx < list.articles.len()
            {
                app.modals.lists_modal.viewer_article_idx = clicked_art_idx;
                let title = list.articles[clicked_art_idx].clone();
                app.input_mode = InputMode::Normal;
                if alt {
                    app.new_tab();
                }
                app.open_article(&title);
            }
        }
        return true;
    }

    false
}
