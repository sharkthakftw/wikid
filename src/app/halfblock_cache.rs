use crate::config::HalfblockFilter;
use ratatui::text::Line;
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

pub(super) type HalfblockLines = Arc<Vec<Line<'static>>>;

#[derive(Clone, Debug)]
struct CachedImage {
    variants: Vec<(usize, usize, HalfblockFilter, HalfblockLines)>,
    last_used: Cell<Instant>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct HalfblockCache {
    images: HashMap<String, CachedImage>,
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
        let (_, _, _, lines) = image
            .variants
            .iter()
            .find(|(c, r, f, _)| *c == cols && *r == rows && *f == filter)?;
        image.last_used.set(Instant::now());
        Some(lines.as_slice())
    }

    pub fn contains(&self, url: &str, cols: usize, rows: usize, filter: HalfblockFilter) -> bool {
        self.images.get(url).is_some_and(|image| {
            image
                .variants
                .iter()
                .any(|(c, r, f, _)| *c == cols && *r == rows && *f == filter)
        })
    }

    pub fn insert(
        &mut self,
        url: String,
        cols: usize,
        rows: usize,
        filter: HalfblockFilter,
        lines: HalfblockLines,
    ) {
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
            variants: Vec::new(),
            last_used: Cell::new(Instant::now()),
        });
        image.last_used.set(Instant::now());
        if let Some(existing) = image
            .variants
            .iter_mut()
            .find(|(c, r, f, _)| *c == cols && *r == rows && *f == filter)
        {
            existing.3 = lines;
        } else {
            image.variants.push((cols, rows, filter, lines));
        }
    }

    pub fn clear(&mut self) {
        self.images.clear();
    }
}
