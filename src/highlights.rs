use crate::app::TextSelection;
use crate::parser::ParsedDocument;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashSet};
use std::ops::Range;
use std::path::PathBuf;

const CONTEXT_CHARS: usize = 32;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Highlight {
    pub text: String,
    pub before: String,
    pub offset: usize,
}

impl Highlight {
    pub fn markdown_quote(&self) -> String {
        format!("> {}", self.text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HighlightRange {
    pub line_idx: usize,
    pub start_byte: usize,
    pub end_byte: usize,
    pub is_start: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HighlightsStore {
    pub version: u32,
    pub articles: BTreeMap<String, Vec<Highlight>>,
}

impl Default for HighlightsStore {
    fn default() -> Self {
        Self {
            version: 1,
            articles: BTreeMap::new(),
        }
    }
}

pub enum HighlightChange {
    Added,
    Removed(Highlight),
    Unchanged,
}

impl HighlightsStore {
    pub fn file_path() -> PathBuf {
        crate::paths::config_dir().join("highlights.json")
    }

    pub fn load() -> Self {
        crate::persistence::read_json(&Self::file_path()).unwrap_or_default()
    }

    pub fn save(&self) {
        crate::persistence::write_json(&Self::file_path(), self);
    }

    pub fn key(title: &str) -> String {
        crate::api::article::normalize_title(title)
    }

    pub fn get(&self, title: &str) -> &[Highlight] {
        self.articles
            .get(&Self::key(title))
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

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

    pub fn to_markdown(&self, title: &str) -> String {
        let mut out = format!("# {}\n\n<{}>\n", title, crate::api::article_url(title));
        for highlight in self.get(title) {
            out.push('\n');
            out.push_str(&highlight.markdown_quote());
            out.push('\n');
        }
        out
    }
}

pub fn resolve_highlights(doc: &ParsedDocument, highlights: &[Highlight]) -> Vec<HighlightRange> {
    if highlights.is_empty() {
        return Vec::new();
    }
    let index = TextIndex::new(doc);
    let mut resolved: Vec<_> = highlights
        .iter()
        .filter_map(|h| index.find(h))
        .flat_map(|range| index.line_ranges(range))
        .collect();
    resolved.sort_by_key(|range| (range.line_idx, range.start_byte));
    resolved
}

pub fn find_highlight_line(doc: &ParsedDocument, highlight: &Highlight) -> Option<usize> {
    let index = TextIndex::new(doc);
    let range = index.find(highlight)?;
    index.chars.get(range.start).map(|c| c.line_idx)
}

struct IndexedChar {
    offset: usize,
    line_idx: usize,
    byte: usize,
    character: char,
    after_space: bool,
}

struct TextIndex {
    text: String,
    chars: Vec<IndexedChar>,
}

impl TextIndex {
    fn new(doc: &ParsedDocument) -> Self {
        let citation_spans: HashSet<(usize, usize)> = doc
            .links
            .iter()
            .filter(|link| link.is_citation())
            .flat_map(|link| link.span_indices.iter().copied())
            .collect();
        let mut text = String::new();
        let mut chars = Vec::new();
        for (line_idx, line) in doc.lines.iter().enumerate() {
            let mut span_start = 0;
            let mut after_space = true;
            for (span_idx, span) in line.spans.iter().enumerate() {
                if !citation_spans.contains(&(line_idx, span_idx)) {
                    for (byte, character) in span.content.char_indices() {
                        if character.is_whitespace() {
                            after_space = true;
                        } else if character != '▍' {
                            chars.push(IndexedChar {
                                offset: text.len(),
                                line_idx,
                                byte: span_start + byte,
                                character,
                                after_space,
                            });
                            text.push(character);
                            after_space = false;
                        }
                    }
                }
                span_start += span.content.len();
            }
        }
        Self { text, chars }
    }

    fn selected_range(
        &self,
        doc: &ParsedDocument,
        selection: &TextSelection,
    ) -> Option<Range<usize>> {
        let (start, end) = selection.normalized();
        let position = |(line_idx, col): (usize, usize)| {
            let byte: usize = doc
                .lines
                .get(line_idx)
                .into_iter()
                .flat_map(|line| line.spans.iter())
                .flat_map(|span| span.content.chars())
                .take(col)
                .map(char::len_utf8)
                .sum();
            self.chars
                .partition_point(|c| (c.line_idx, c.byte) < (line_idx, byte))
        };
        let range = position(start)..position(end);
        (!range.is_empty()).then_some(range)
    }

    fn highlight(&self, range: Range<usize>) -> Highlight {
        let mut text = String::new();
        for c in &self.chars[range.clone()] {
            if c.after_space && !text.is_empty() {
                text.push(' ');
            }
            text.push(c.character);
        }
        let context_start = range.start.saturating_sub(CONTEXT_CHARS);
        Highlight {
            text,
            before: self.chars[context_start..range.start]
                .iter()
                .map(|c| c.character)
                .collect(),
            offset: self.chars[range.start].offset,
        }
    }

    fn find(&self, highlight: &Highlight) -> Option<Range<usize>> {
        let needle: String = highlight.text.split_whitespace().collect();
        if needle.is_empty() {
            return None;
        }
        let (offset, _) = self
            .text
            .match_indices(&needle)
            .max_by_key(|&(offset, _)| {
                let context = self.text[..offset]
                    .chars()
                    .rev()
                    .zip(highlight.before.chars().rev())
                    .take_while(|(a, b)| a == b)
                    .count();
                (context, Reverse(offset.abs_diff(highlight.offset)))
            })?;
        let start = self.chars.partition_point(|c| c.offset < offset);
        let end = self
            .chars
            .partition_point(|c| c.offset < offset + needle.len());
        Some(start..end)
    }

    fn line_ranges(&self, range: Range<usize>) -> Vec<HighlightRange> {
        let Some(start) = self.chars.get(range.start).map(|c| (c.line_idx, c.byte)) else {
            return Vec::new();
        };
        self.chars[range]
            .chunk_by(|a, b| a.line_idx == b.line_idx)
            .filter_map(|line| {
                let (first, last) = (line.first()?, line.last()?);
                Some(HighlightRange {
                    line_idx: first.line_idx,
                    start_byte: first.byte,
                    end_byte: last.byte + last.character.len_utf8(),
                    is_start: (first.line_idx, first.byte) == start,
                })
            })
            .collect()
    }
}
