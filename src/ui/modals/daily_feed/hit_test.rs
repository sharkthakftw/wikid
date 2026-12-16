use super::entries::most_read_articles;
use super::layout::wrapped_item_offsets;
use super::news_layout::NewsLayout;
use super::{DailyFeedKind, SpanStyle, compute_daily_feed_modal_area};
use crate::app::App;
use ratatui::layout::Rect;

pub fn get_daily_feed_item_at(
    app: &App,
    col: u16,
    row: u16,
    size: Rect,
) -> Option<(usize, usize, String)> {
    let feed = app.daily_feed.as_ref()?;
    let modal = app.modals.daily_feed_modal.as_ref()?;
    let modal_area = compute_daily_feed_modal_area(size, modal.kind);

    let inner_x = modal_area.x + 1;
    let inner_w = modal_area.width.saturating_sub(2);
    let inner_y = modal_area.y + 1;
    let inner_h = modal_area.height.saturating_sub(2);

    if col < inner_x || col >= inner_x + inner_w || row < inner_y || row >= inner_y + inner_h {
        return None;
    }

    match modal.kind {
        DailyFeedKind::MostRead => {
            let entries = most_read_articles(feed);
            let scroll = modal
                .scroll
                .min(entries.len().saturating_sub(inner_h as usize));
            let clicked_idx = (row - inner_y) as usize + scroll;
            entries
                .get(clicked_idx)
                .map(|e| (clicked_idx, 0, e.title.clone()))
        }
        DailyFeedKind::News => {
            let cache_ref = modal.cache.borrow();
            let layout = NewsLayout::new(
                &cache_ref.news_wrapped,
                !feed.ongoing.is_empty(),
                !feed.recent_deaths.is_empty(),
            );
            let ongoing_row = feed.news.len();
            let deaths_row = feed.news.len() + usize::from(!feed.ongoing.is_empty());
            let clicked_line =
                (row - inner_y) as usize + layout.scroll(modal.scroll, inner_h as usize);
            if layout.separator.contains(&clicked_line) {
                return None;
            }

            for (item_idx, item) in cache_ref.news_wrapped.iter().enumerate() {
                let start_line = layout.item_offsets[item_idx];
                let end_line = start_line + item.wrapped_lines.len();
                if clicked_line >= start_line && clicked_line < end_line {
                    let line_in_item = clicked_line - start_line;
                    if let Some(words) = item.wrapped_lines.get(line_in_item) {
                        let mut cur_x = inner_x + 3;
                        for (text, style) in words {
                            let span_w =
                                unicode_width::UnicodeWidthStr::width(text.as_str()) as u16;
                            if col >= cur_x && col < cur_x + span_w {
                                match style {
                                    SpanStyle::Link {
                                        link_idx: l_idx,
                                        title,
                                    }
                                    | SpanStyle::BoldLink {
                                        link_idx: l_idx,
                                        title,
                                    } => {
                                        return Some((item_idx, *l_idx, title.clone()));
                                    }
                                    _ => {}
                                }
                            }
                            cur_x += span_w;
                        }
                    }
                    return item.links.first().map(|l| (item_idx, 0, l.clone()));
                }
            }

            if let Some(off) = layout.ongoing
                && clicked_line == off
            {
                let mut cur_x = inner_x + 12;
                let mut link_counter = 0;
                for (idx, og) in feed.ongoing.iter().enumerate() {
                    if idx > 0 {
                        cur_x += 3;
                    }
                    let og_l_idx = link_counter;
                    link_counter += 1;
                    let og_w = unicode_width::UnicodeWidthStr::width(og.display.as_str()) as u16;
                    if col >= cur_x && col < cur_x + og_w {
                        return Some((ongoing_row, og_l_idx, og.target.clone()));
                    }
                    cur_x += og_w;
                    for (sub_target, sub_display) in &og.sub_events {
                        cur_x += 2;
                        let sub_l_idx = link_counter;
                        link_counter += 1;
                        let sub_w =
                            unicode_width::UnicodeWidthStr::width(sub_display.as_str()) as u16;
                        if col >= cur_x && col < cur_x + sub_w {
                            return Some((ongoing_row, sub_l_idx, sub_target.clone()));
                        }
                        cur_x += sub_w + 1;
                    }
                }
                return feed
                    .ongoing
                    .first()
                    .map(|o| (ongoing_row, 0, o.target.clone()));
            }

            if let Some(off) = layout.deaths
                && clicked_line == off
            {
                let mut cur_x = inner_x + 18;
                for (d_idx, death) in feed.recent_deaths.iter().enumerate() {
                    if idx_offset_matches(d_idx) {
                        cur_x += 3;
                    }
                    let death_w = unicode_width::UnicodeWidthStr::width(death.name.as_str()) as u16;
                    if col >= cur_x && col < cur_x + death_w {
                        return Some((deaths_row, d_idx, death.target.clone()));
                    }
                    cur_x += death_w;
                }
                return feed
                    .recent_deaths
                    .first()
                    .map(|d| (deaths_row, 0, d.target.clone()));
            }

            None
        }
        DailyFeedKind::OnThisDay => {
            let cache_ref = modal.cache.borrow();
            let (line_offsets, line_count) = wrapped_item_offsets(&cache_ref.otd_wrapped, 0);
            let (_, body) = super::on_this_day_regions(modal_area);
            if body.height == 0 || row < body.y || row >= body.bottom() {
                return None;
            }
            let scroll = modal
                .scroll
                .min(line_count.saturating_sub(body.height as usize));
            let clicked_line = (row - body.y) as usize + scroll;

            for (item_idx, item) in cache_ref.otd_wrapped.iter().enumerate() {
                let start_line = line_offsets[item_idx];
                let end_line = start_line + item.wrapped_lines.len();
                if clicked_line >= start_line && clicked_line < end_line {
                    let line_in_item = clicked_line - start_line;
                    if let Some(words) = item.wrapped_lines.get(line_in_item) {
                        let badge_len = format!("[ {} ] {}", item.year_str, item.elapsed_str)
                            .chars()
                            .count();
                        let prefix_w = (3 + badge_len) as u16;
                        let mut cur_x = inner_x + prefix_w;
                        for (text, style) in words {
                            let span_w =
                                unicode_width::UnicodeWidthStr::width(text.as_str()) as u16;
                            if col >= cur_x && col < cur_x + span_w {
                                match style {
                                    SpanStyle::Link {
                                        link_idx: l_idx,
                                        title,
                                    }
                                    | SpanStyle::BoldLink {
                                        link_idx: l_idx,
                                        title,
                                    } => {
                                        return Some((item_idx, *l_idx, title.clone()));
                                    }
                                    _ => {}
                                }
                            }
                            cur_x += span_w;
                        }
                    }
                    return item.links.first().map(|l| (item_idx, 0, l.clone()));
                }
            }

            None
        }
    }
}

pub fn get_daily_feed_link_at(app: &App, col: u16, row: u16, size: Rect) -> Option<String> {
    get_daily_feed_item_at(app, col, row, size).map(|(_, _, target)| target)
}

fn idx_offset_matches(idx: usize) -> bool {
    idx > 0
}
