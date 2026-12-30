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
        let Some(selected) = index.selected_range(doc, &candidate) else {
            return HighlightChange::Unchanged;
        };
        let stored_len = self.get(title).len();
        let mut resolved: Vec<_> = self
            .get(title)
            .iter()
            .enumerate()
            .filter_map(|(stored_idx, highlight)| {
                index.find(highlight).map(|range| (stored_idx, range))
            })
            .collect();
        if let Some(&(stored_idx, _)) = resolved
            .iter()
            .find(|(_, range)| range.start <= selected.start && range.end >= selected.end)
        {
            return self
                .remove(title, stored_idx)
                .map_or(HighlightChange::Unchanged, HighlightChange::Removed);
        }
        if selection.is_none() {
            return HighlightChange::Unchanged;
        }
        resolved.sort_by_key(|(_, range)| (range.start, range.end));
        let mut intervals: Vec<_> = resolved
            .into_iter()
            .map(|(stored_idx, range)| (range, Some(stored_idx)))
            .collect();
        intervals.push((selected, None));
        intervals.sort_by_key(|(range, _)| (range.start, range.end));

        let mut merged = 0..0;
        let mut remove_flags = vec![false; stored_len];
        let mut current: Option<(usize, usize, Vec<usize>, bool)> = None;
        for (range, stored_idx) in intervals {
            if let Some((_, end, indices, has_selection)) = current.as_mut()
                && range.start < *end
            {
                *end = (*end).max(range.end);
                if let Some(stored_idx) = stored_idx {
                    indices.push(stored_idx);
                } else {
                    *has_selection = true;
                }
                continue;
            }
            if let Some((start, end, indices, has_selection)) = current.take()
                && has_selection
            {
                merged = start..end;
                for stored_idx in indices {
                    remove_flags[stored_idx] = true;
                }
            }
            let has_selection = stored_idx.is_none();
            let indices = stored_idx.into_iter().collect();
            current = Some((range.start, range.end, indices, has_selection));
        }
        if let Some((start, end, indices, true)) = current {
            merged = start..end;
            for stored_idx in indices {
                remove_flags[stored_idx] = true;
            }
        }

        let highlights = self.articles.entry(Self::key(title)).or_default();
        let mut stored_idx = 0;
        highlights.retain(|_| {
            let keep = !remove_flags[stored_idx];
            stored_idx += 1;
            keep
        });
        highlights.push(index.highlight(merged));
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
