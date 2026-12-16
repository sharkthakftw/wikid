use super::{CachedWrappedItem, wrapped_item_offsets};
use std::ops::Range;

pub(super) struct NewsLayout {
    pub item_offsets: Vec<usize>,
    pub separator: Range<usize>,
    pub ongoing: Option<usize>,
    pub deaths: Option<usize>,
    pub total_lines: usize,
}

impl NewsLayout {
    pub fn new(items: &[CachedWrappedItem], has_ongoing: bool, has_deaths: bool) -> Self {
        let (mut item_offsets, mut total_lines) = wrapped_item_offsets(items, 0);
        let separator_start = total_lines;
        if has_ongoing || has_deaths {
            total_lines += 2;
        }
        let separator = separator_start..total_lines;
        let ongoing = has_ongoing.then(|| {
            let offset = total_lines;
            item_offsets.push(offset);
            total_lines += 2;
            offset
        });
        let deaths = has_deaths.then(|| {
            let offset = total_lines;
            item_offsets.push(offset);
            total_lines += 1;
            offset
        });
        Self {
            item_offsets,
            separator,
            ongoing,
            deaths,
            total_lines,
        }
    }

    pub fn scroll(&self, requested: usize, height: usize) -> usize {
        requested.min(self.total_lines.saturating_sub(height))
    }
}
