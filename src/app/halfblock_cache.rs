use crate::config::HalfblockFilter;
use ratatui::text::Line;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

pub(super) type HalfblockLines = Arc<Vec<Line<'static>>>;

#[derive(Clone, Debug)]
struct CachedImage {
    variants: HashMap<(usize, usize, HalfblockFilter), HalfblockLines>,
    last_used: Cell<Instant>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct HalfblockCache {
    images: HashMap<String, CachedImage>,
    failures: HashMap<String, HashSet<(usize, usize, HalfblockFilter)>>,
}

impl HalfblockCache {
    const MAX_URLS: usize = 50;

    pub fn get(
        &self,
        url: &str,
        cols: usize,
        rows: usize,
        filter: HalfblockFilter,
    ) -> Option<&[Line<'static>]> {
        let image = self.images.get(url)?;
        let lines = image.variants.get(&(cols, rows, filter))?;
        image.last_used.set(Instant::now());
        Some(lines.as_slice())
    }

    pub fn has_result(&self, url: &str, cols: usize, rows: usize, filter: HalfblockFilter) -> bool {
        let key = (cols, rows, filter);
        self.failures.get(url).is_some_and(|variants| variants.contains(&key))
            || self.images.get(url).is_some_and(|image| image.variants.contains_key(&key))
    }

    pub fn insert(
        &mut self,
        url: String,
        cols: usize,
        rows: usize,
        filter: HalfblockFilter,
        lines: HalfblockLines,
    ) {
        if let Some(variants) = self.failures.get_mut(&url) {
            variants.remove(&(cols, rows, filter));
            if variants.is_empty() {
                self.failures.remove(&url);
            }
        }
        if !self.images.contains_key(&url) && self.images.len() >= Self::MAX_URLS {
            let oldest = self
                .images
                .iter()
                .min_by_key(|(_, image)| image.last_used.get())
                .map(|(url, _)| url.clone());
            if let Some(oldest) = oldest {
                self.images.remove(&oldest);
            }
        }
        let image = self.images.entry(url).or_insert_with(|| CachedImage {
            variants: HashMap::new(),
            last_used: Cell::new(Instant::now()),
        });
        image.last_used.set(Instant::now());
        image.variants.insert((cols, rows, filter), lines);
    }

    pub fn mark_failed(&mut self, url: String, cols: usize, rows: usize, filter: HalfblockFilter) {
        self.failures.entry(url).or_default().insert((cols, rows, filter));
    }

    pub fn clear_failures_for(&mut self, url: &str) {
        self.failures.remove(url);
    }

    pub fn clear(&mut self) {
        self.failures.clear();
        self.images.clear();
    }
}
