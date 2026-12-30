use super::{Highlight, HighlightRange};
use crate::{app::TextSelection, parser::ParsedDocument};
use std::{cmp::Reverse, collections::HashSet, ops::Range};

const CONTEXT_CHARS: usize = 32;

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
    let mut normalized: Vec<HighlightRange> = Vec::with_capacity(resolved.len());
    for range in resolved {
        if let Some(last) = normalized.last_mut()
            && last.line_idx == range.line_idx
            && range.start_byte < last.end_byte
        {
            last.end_byte = last.end_byte.max(range.end_byte);
            last.is_start |= range.is_start;
        } else {
            normalized.push(range);
        }
    }
    debug_assert!(normalized.windows(2).all(|pair| {
        (pair[0].line_idx, pair[0].end_byte) <= (pair[1].line_idx, pair[1].start_byte)
    }));
    normalized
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

pub(super) struct TextIndex {
    text: String,
    chars: Vec<IndexedChar>,
}

impl TextIndex {
    pub(super) fn new(doc: &ParsedDocument) -> Self {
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

    pub(super) fn selected_range(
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

    pub(super) fn highlight(&self, range: Range<usize>) -> Highlight {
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

    pub(super) fn find(&self, highlight: &Highlight) -> Option<Range<usize>> {
        let needle: String = highlight.text.split_whitespace().collect();
        if needle.is_empty() {
            return None;
        }
        let (offset, _) = self
            .text
            .char_indices()
            .filter(|(offset, _)| self.text[*offset..].starts_with(&needle))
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
