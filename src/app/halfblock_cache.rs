use crate::config::HalfblockFilter;
use ratatui::text::Line;
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

pub(super) type HalfblockLines = Arc<Vec<Line<'static>>>;

type VariantKey = (usize, usize, HalfblockFilter);

#[derive(Clone, Debug)]
struct CachedVariant {
    lines: HalfblockLines,
    last_used: Cell<Instant>,
}

#[derive(Clone, Debug)]
struct CachedImage {
    variants: HashMap<VariantKey, CachedVariant>,
    last_used: Cell<Instant>,
}

#[derive(Clone, Debug)]
struct FailedVariants {
    variants: HashMap<VariantKey, Cell<Instant>>,
    last_used: Cell<Instant>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct HalfblockCache {
    images: HashMap<String, CachedImage>,
    failures: HashMap<String, FailedVariants>,
}

impl HalfblockCache {
    const MAX_URLS: usize = 50;
    const MAX_VARIANTS_PER_URL: usize = 8;
    const MAX_FAILED_URLS: usize = 50;
    const MAX_FAILED_VARIANTS_PER_URL: usize = 8;

    pub fn get(
        &self,
        url: &str,
        cols: usize,
        rows: usize,
        filter: HalfblockFilter,
    ) -> Option<&[Line<'static>]> {
        let image = self.images.get(url)?;
        let variant = image.variants.get(&(cols, rows, filter))?;
        let now = Instant::now();
        variant.last_used.set(now);
        image.last_used.set(now);
        Some(variant.lines.as_slice())
    }

    pub fn has_result(&self, url: &str, cols: usize, rows: usize, filter: HalfblockFilter) -> bool {
        let key = (cols, rows, filter);
        self.failures
            .get(url)
            .is_some_and(|failed| failed.variants.contains_key(&key))
            || self
                .images
                .get(url)
                .is_some_and(|image| image.variants.contains_key(&key))
    }

    pub fn insert(
        &mut self,
        url: String,
        cols: usize,
        rows: usize,
        filter: HalfblockFilter,
        lines: HalfblockLines,
    ) {
        if let Some(failed) = self.failures.get_mut(&url) {
            failed.variants.remove(&(cols, rows, filter));
            if failed.variants.is_empty() {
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
        let now = Instant::now();
        let image = self.images.entry(url).or_insert_with(|| CachedImage {
            variants: HashMap::new(),
            last_used: Cell::new(now),
        });
        let key = (cols, rows, filter);
        if !image.variants.contains_key(&key) && image.variants.len() >= Self::MAX_VARIANTS_PER_URL
        {
            let oldest = image
                .variants
                .iter()
                .min_by_key(|(_, variant)| variant.last_used.get())
                .map(|(key, _)| *key);
            if let Some(oldest) = oldest {
                image.variants.remove(&oldest);
            }
        }
        image.last_used.set(now);
        image.variants.insert(
            key,
            CachedVariant {
                lines,
                last_used: Cell::new(now),
            },
        );
    }

    pub fn mark_failed(&mut self, url: String, cols: usize, rows: usize, filter: HalfblockFilter) {
        if !self.failures.contains_key(&url) && self.failures.len() >= Self::MAX_FAILED_URLS {
            let oldest = self
                .failures
                .iter()
                .min_by_key(|(_, failed)| failed.last_used.get())
                .map(|(url, _)| url.clone());
            if let Some(oldest) = oldest {
                self.failures.remove(&oldest);
            }
        }
        let now = Instant::now();
        let failed = self.failures.entry(url).or_insert_with(|| FailedVariants {
            variants: HashMap::new(),
            last_used: Cell::new(now),
        });
        let key = (cols, rows, filter);
        if !failed.variants.contains_key(&key)
            && failed.variants.len() >= Self::MAX_FAILED_VARIANTS_PER_URL
        {
            let oldest = failed
                .variants
                .iter()
                .min_by_key(|(_, last_used)| last_used.get())
                .map(|(key, _)| *key);
            if let Some(oldest) = oldest {
                failed.variants.remove(&oldest);
            }
        }
        failed.last_used.set(now);
        failed.variants.insert(key, Cell::new(now));
    }

    pub fn clear_failures_for(&mut self, url: &str) {
        self.failures.remove(url);
    }

    pub fn clear(&mut self) {
        self.failures.clear();
        self.images.clear();
    }
}
