use crate::app::{App, InputMode};
use crate::ui::modals::{
    DailyFeedKind, OnThisDayTab, get_ongoing_links, get_recent_deaths_links, parse_onthisday_event,
    parse_story_html,
};
use crossterm::event::{KeyCode, KeyEvent};

fn get_modal_row_links(app: &App, kind: DailyFeedKind, cursor_idx: usize) -> Vec<String> {
    let feed = match &app.daily_feed {
        Some(f) => f,
        None => return Vec::new(),
    };
    match kind {
        DailyFeedKind::News => {
            if cursor_idx < feed.news.len()
                && let Some(item) = feed.news.get(cursor_idx)
            {
                let raw = item.story.as_deref().unwrap_or("");
                let (_, links) = parse_story_html(raw);
                return links;
            }
            let ongoing_row = feed.news.len();
            if !feed.ongoing.is_empty() && cursor_idx == ongoing_row {
                return get_ongoing_links(&feed.ongoing)
                    .into_iter()
                    .map(|(target, _)| target)
                    .collect();
            }
            let deaths_row = feed.news.len() + (if !feed.ongoing.is_empty() { 1 } else { 0 });
            if !feed.recent_deaths.is_empty() && cursor_idx == deaths_row {
                return get_recent_deaths_links(&feed.recent_deaths)
                    .into_iter()
                    .map(|(target, _)| target)
                    .collect();
            }
            Vec::new()
        }
        DailyFeedKind::OnThisDay => {
            let otd_tab = app
                .modals
                .daily_feed_modal
                .as_ref()
                .map(|m| m.otd_tab)
                .unwrap_or_default();
            if let Some(event) = otd_tab.events(feed).get(cursor_idx) {
                let (_, links) = parse_onthisday_event(&event.text, &event.pages);
                return links;
            }
            Vec::new()
        }
        DailyFeedKind::MostRead => Vec::new(),
    }
}

fn keep_most_read_selection_visible(app: &mut App, term_width: u16, term_height: u16) {
    let size = ratatui::layout::Rect::new(0, 0, term_width, term_height);
    let Some(modal) = &mut app.modals.daily_feed_modal else {
        return;
    };
    let viewport_height = crate::ui::modals::compute_daily_feed_modal_area(size, modal.kind)
        .height
        .saturating_sub(2) as usize;
    if viewport_height == 0 {
        return;
    }
    let total = app
        .daily_feed
        .as_ref()
        .map_or(0, |feed| modal.entry_count(feed));
    if total == 0 {
        modal.scroll = 0;
        return;
    }

    let selected = modal.cursor_idx.min(total - 1);
    let max_scroll = total.saturating_sub(viewport_height);
    modal.scroll = modal.scroll.min(max_scroll);
    if selected < modal.scroll {
        modal.scroll = selected;
    } else if selected >= modal.scroll + viewport_height {
        modal.scroll = (selected + 1).saturating_sub(viewport_height);
    }
    modal.scroll = modal.scroll.min(max_scroll);
}

fn keep_on_this_day_selection_visible(app: &mut App, term_width: u16, term_height: u16) {
    let Some(modal) = &app.modals.daily_feed_modal else {
        return;
    };
    let area = crate::ui::modals::compute_daily_feed_modal_area(
        ratatui::layout::Rect::new(0, 0, term_width, term_height),
        modal.kind,
    );
    let (_, body) = crate::ui::modals::daily_feed::on_this_day_regions(area);
    let target = crate::ui::modals::get_modal_item_line_offset(app, modal.kind, modal.cursor_idx);
    let total: usize = modal
        .cache
        .borrow()
        .otd_wrapped
        .iter()
        .map(|item| item.wrapped_lines.len() + 1)
        .sum();
    let height = body.height as usize;
    if height == 0 {
        return;
    }
    if let Some(modal) = &mut app.modals.daily_feed_modal {
        modal.scroll = modal.scroll.min(total.saturating_sub(height));
        if target < modal.scroll {
            modal.scroll = target;
        } else if target >= modal.scroll + height {
            modal.scroll = (target + 1).saturating_sub(height);
        }
    }
}

pub fn handle_daily_feed_mode(app: &mut App, key: KeyEvent, term_width: u16, term_height: u16) {
    let Some(state) = &app.modals.daily_feed_modal else {
        app.input_mode = InputMode::Normal;
        return;
    };

    let entry_count = || {
        app.daily_feed
            .as_ref()
            .map_or(0, |feed| state.entry_count(feed))
    };

    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => {
            app.close_daily_feed_modal();
        }
        KeyCode::Char('j') | KeyCode::Down => {
            let total = entry_count();
            if total > 0 {
                let kind = state.kind;
                if let Some(modal) = &mut app.modals.daily_feed_modal
                    && modal.cursor_idx + 1 < total
                {
                    modal.cursor_idx += 1;
                    modal.link_idx = 0;
                }
                if kind == DailyFeedKind::MostRead {
                    keep_most_read_selection_visible(app, term_width, term_height);
                } else if kind == DailyFeedKind::OnThisDay {
                    keep_on_this_day_selection_visible(app, term_width, term_height);
                } else {
                    let target_line = crate::ui::modals::get_modal_item_line_offset(
                        app,
                        kind,
                        app.modals
                            .daily_feed_modal
                            .as_ref()
                            .map(|m| m.cursor_idx)
                            .unwrap_or(0),
                    );
                    if let Some(modal) = &mut app.modals.daily_feed_modal
                        && target_line >= modal.scroll + 12
                    {
                        modal.scroll = target_line.saturating_sub(8);
                    }
                }
            }
        }
        KeyCode::Char('k') | KeyCode::Up => {
            if entry_count() > 0 {
                let kind = state.kind;
                if let Some(modal) = &mut app.modals.daily_feed_modal
                    && modal.cursor_idx > 0
                {
                    modal.cursor_idx -= 1;
                    modal.link_idx = 0;
                }
                if kind == DailyFeedKind::MostRead {
                    keep_most_read_selection_visible(app, term_width, term_height);
                } else if kind == DailyFeedKind::OnThisDay {
                    keep_on_this_day_selection_visible(app, term_width, term_height);
                } else {
                    let target_line = crate::ui::modals::get_modal_item_line_offset(
                        app,
                        kind,
                        app.modals
                            .daily_feed_modal
                            .as_ref()
                            .map(|m| m.cursor_idx)
                            .unwrap_or(0),
                    );
                    if let Some(modal) = &mut app.modals.daily_feed_modal
                        && target_line < modal.scroll
                    {
                        modal.scroll = target_line;
                    }
                }
            }
        }
        KeyCode::Char('g') | KeyCode::Home => {
            if let Some(modal) = &mut app.modals.daily_feed_modal {
                modal.reset_position();
            }
        }
        KeyCode::Char('G') | KeyCode::End => {
            let total = entry_count();
            if total > 0 {
                let kind = state.kind;
                if let Some(modal) = &mut app.modals.daily_feed_modal {
                    modal.cursor_idx = total.saturating_sub(1);
                    modal.link_idx = 0;
                }
                if kind == DailyFeedKind::MostRead {
                    keep_most_read_selection_visible(app, term_width, term_height);
                } else if kind == DailyFeedKind::OnThisDay {
                    keep_on_this_day_selection_visible(app, term_width, term_height);
                } else {
                    let target_line = crate::ui::modals::get_modal_item_line_offset(
                        app,
                        kind,
                        app.modals
                            .daily_feed_modal
                            .as_ref()
                            .map(|m| m.cursor_idx)
                            .unwrap_or(0),
                    );
                    if let Some(modal) = &mut app.modals.daily_feed_modal {
                        modal.scroll = target_line.saturating_sub(6);
                    }
                }
            }
        }
        KeyCode::Tab | KeyCode::Char('l') | KeyCode::Right => {
            if state.kind == DailyFeedKind::News || state.kind == DailyFeedKind::OnThisDay {
                let links = get_modal_row_links(app, state.kind, state.cursor_idx);
                let total_links = links.len();
                if total_links > 0
                    && let Some(modal) = &mut app.modals.daily_feed_modal
                {
                    modal.link_idx = (modal.link_idx + 1) % total_links;
                }
            }
        }
        KeyCode::BackTab | KeyCode::Char('h') | KeyCode::Left => {
            if state.kind == DailyFeedKind::News || state.kind == DailyFeedKind::OnThisDay {
                let links = get_modal_row_links(app, state.kind, state.cursor_idx);
                let total_links = links.len();
                if total_links > 0
                    && let Some(modal) = &mut app.modals.daily_feed_modal
                {
                    modal.link_idx = if modal.link_idx == 0 {
                        total_links - 1
                    } else {
                        modal.link_idx - 1
                    };
                }
            }
        }
        KeyCode::Enter | KeyCode::Char('t') => {
            let links = get_modal_row_links(app, state.kind, state.cursor_idx);
            let link_idx = if state.link_idx < links.len() {
                state.link_idx
            } else {
                0
            };
            let target = links.into_iter().nth(link_idx).or_else(|| {
                state
                    .selected_target(app.daily_feed.as_ref()?)
                    .map(str::to_owned)
            });

            if let Some(target) = target.filter(|title| !title.is_empty()) {
                app.close_daily_feed_modal();
                if key.code == KeyCode::Char('t')
                    && !matches!(app.active_pane().content, crate::app::PaneContent::Empty)
                {
                    app.new_tab();
                }
                app.open_article(&target);
            }
        }
        KeyCode::Char(c) if state.kind == DailyFeedKind::OnThisDay => {
            use OnThisDayTab::{Births, Deaths, Events, Holidays};
            let tab = match c {
                '1' => Events,
                '2' => Births,
                '3' => Deaths,
                '4' => Holidays,
                ']' => match state.otd_tab {
                    Events => Births,
                    Births => Deaths,
                    Deaths => Holidays,
                    Holidays => Events,
                },
                '[' => match state.otd_tab {
                    Events => Holidays,
                    Births => Events,
                    Deaths => Births,
                    Holidays => Deaths,
                },
                _ => return,
            };
            if let Some(modal) = &mut app.modals.daily_feed_modal {
                modal.select_otd_tab(tab);
            }
        }
        _ => {}
    }
}
