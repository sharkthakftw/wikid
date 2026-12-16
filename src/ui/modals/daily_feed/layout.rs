use super::news_layout::NewsLayout;
use super::{CachedWrappedItem, DailyFeedKind};
use crate::app::App;
use crate::ui::modals::utils::centered_rect;
use ratatui::layout::Rect;

pub fn compute_daily_feed_modal_area(container_rect: Rect, kind: DailyFeedKind) -> Rect {
    match kind {
        DailyFeedKind::MostRead => centered_rect(50, 57, container_rect),
        DailyFeedKind::OnThisDay => centered_rect(75, 69, container_rect),
        DailyFeedKind::News => centered_rect(75, 65, container_rect),
    }
}

pub(super) fn wrapped_item_offsets(
    items: &[CachedWrappedItem],
    first_line: usize,
) -> (Vec<usize>, usize) {
    let mut offsets = Vec::with_capacity(items.len());
    let mut line = first_line;
    for item in items {
        offsets.push(line);
        line += item.wrapped_lines.len() + 1;
    }
    (offsets, line)
}

pub fn get_modal_item_line_offset(app: &App, kind: DailyFeedKind, cursor_idx: usize) -> usize {
    match kind {
        DailyFeedKind::MostRead => cursor_idx,
        DailyFeedKind::News => {
            let Some(modal) = &app.modals.daily_feed_modal else {
                return 0;
            };
            let cache_ref = modal.cache.borrow();
            let feed = app.daily_feed.as_ref();
            let layout = NewsLayout::new(
                &cache_ref.news_wrapped,
                feed.is_some_and(|f| !f.ongoing.is_empty()),
                feed.is_some_and(|f| !f.recent_deaths.is_empty()),
            );
            layout.item_offsets.get(cursor_idx).copied().unwrap_or(0)
        }
        DailyFeedKind::OnThisDay => {
            let Some(modal) = &app.modals.daily_feed_modal else {
                return 0;
            };
            let cache_ref = modal.cache.borrow();
            let (line_offsets, _) = wrapped_item_offsets(&cache_ref.otd_wrapped, 0);
            line_offsets.get(cursor_idx).copied().unwrap_or(0)
        }
    }
}

pub(crate) fn on_this_day_regions(area: Rect) -> (Rect, Rect) {
    let inner = area.inner(&ratatui::layout::Margin::new(1, 1));
    let header_height = inner.height.min(3);
    let header = Rect::new(inner.x, inner.y, inner.width, header_height);
    let body = Rect::new(
        inner.x,
        inner.y + header_height,
        inner.width,
        inner.height - header_height,
    );
    (header, body)
}
