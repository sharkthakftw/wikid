use super::{Highlight, HighlightChange, HighlightsStore, index::TextIndex};
use crate::{app::TextSelection, parser::ParsedDocument};

impl HighlightsStore {
    pub fn find_at(
        &self,
        title: &str,
        doc: &ParsedDocument,
        selection: &TextSelection,
    ) -> Option<usize> {
        let index = TextIndex::new(doc);
        let selected = index.selected_range(doc, selection)?;
        self.get(title).iter().position(|highlight| {
            index
                .find(highlight)
                .is_some_and(|r| r.start <= selected.start && r.end >= selected.end)
        })
    }

    pub fn toggle(
        &mut self,
        title: &str,
        doc: &ParsedDocument,
        selection: Option<TextSelection>,
        clicked: Option<TextSelection>,
    ) -> HighlightChange {
        let Some(candidate) = selection.or(clicked) else {
            return HighlightChange::Unchanged;
        };
        let index = TextIndex::new(doc);
        let Some(mut selected) = index.selected_range(doc, &candidate) else {
            return HighlightChange::Unchanged;
        };
        let ranges: Vec<_> = self.get(title).iter().map(|h| index.find(h)).collect();
        if let Some(idx) = ranges.iter().position(|range| {
            range
                .as_ref()
                .is_some_and(|r| r.start <= selected.start && r.end >= selected.end)
        }) {
            return self
                .remove(title, idx)
                .map_or(HighlightChange::Unchanged, HighlightChange::Removed);
        }
        if selection.is_none() {
            return HighlightChange::Unchanged;
        }
        let highlights = self.articles.entry(Self::key(title)).or_default();
        let mut ranges = ranges.into_iter();
        highlights.retain(|_| {
            let Some(range) = ranges.next().flatten() else {
                return true;
            };
            let overlaps = range.start < selected.end && range.end > selected.start;
            if overlaps {
                selected = range.start.min(selected.start)..range.end.max(selected.end);
            }
            !overlaps
        });
        highlights.push(index.highlight(selected));
        highlights.sort_by_key(|h| h.offset);
        self.save();
        HighlightChange::Added
    }

    pub fn remove(&mut self, title: &str, idx: usize) -> Option<Highlight> {
        let key = Self::key(title);
        let highlights = self.articles.get_mut(&key)?;
        if idx >= highlights.len() {
            return None;
        }
        let removed = highlights.remove(idx);
        if highlights.is_empty() {
            self.articles.remove(&key);
        }
        self.save();
        Some(removed)
    }

    pub fn remove_article(&mut self, title: &str) -> Option<Vec<Highlight>> {
        let removed = self.articles.remove(&Self::key(title))?;
        self.save();
        Some(removed)
    }

    pub fn restore(&mut self, title: &str, highlights: Vec<Highlight>) {
        let saved = self.articles.entry(Self::key(title)).or_default();
        for highlight in highlights {
            if !saved.contains(&highlight) {
                saved.push(highlight);
            }
        }
        saved.sort_by_key(|h| h.offset);
        self.save();
    }

}
