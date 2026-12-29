use super::{App, InputMode, PaneContent, TextSelection};
use crate::parser::ParsedDocument;

type Position = (usize, usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisualMotion {
    Left,
    Right,
    Up,
    Down,
    NextWord,
    PrevWord,
    WordEnd,
    LineStart,
    LineEnd,
    NextHeading,
    PrevHeading,
    Top,
    Bottom,
}

fn line_chars(doc: &ParsedDocument, line_idx: usize) -> Vec<char> {
    doc.lines
        .get(line_idx)
        .into_iter()
        .flat_map(|line| line.spans.iter())
        .flat_map(|span| span.content.chars())
        .collect()
}

fn text_bounds(doc: &ParsedDocument, line_idx: usize) -> Option<(usize, usize)> {
    doc.visual_bounds
        .get_or_init(|| {
            let mut image_rows = vec![false; doc.lines.len()];
            for image in &doc.images {
                let start = image.line_idx.min(image_rows.len());
                let end = (image.line_idx + image.height_lines).min(image_rows.len());
                image_rows[start..end].fill(true);
            }
            doc.lines
                .iter()
                .zip(image_rows)
                .map(|(line, is_image)| {
                    if is_image {
                        return None;
                    }
                    let mut positions = line
                        .spans
                        .iter()
                        .flat_map(|span| span.content.chars())
                        .enumerate()
                        .filter_map(|(idx, ch)| (!ch.is_whitespace()).then_some(idx));
                    let first = positions.next()?;
                    Some((first, positions.last().unwrap_or(first)))
                })
                .collect()
        })
        .get(line_idx)
        .copied()
        .flatten()
}

fn next_text_line(doc: &ParsedDocument, from: usize) -> Option<(usize, usize, usize)> {
    (from..doc.lines.len())
        .find_map(|line| text_bounds(doc, line).map(|(first, last)| (line, first, last)))
}

fn prev_text_line(doc: &ParsedDocument, before: usize) -> Option<(usize, usize, usize)> {
    (0..before)
        .rev()
        .find_map(|line| text_bounds(doc, line).map(|(first, last)| (line, first, last)))
}

fn word_selection_at(doc: &ParsedDocument, (line_idx, col): Position) -> Option<TextSelection> {
    let line = doc.lines.get(line_idx)?;
    let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
    let (byte, _) = text.char_indices().nth(col)?;
    let (start_byte, word) = crate::app::dictionary::word_at_byte(&text, byte)?;
    let start_col = text[..start_byte].chars().count();
    let end_col = start_col + word.chars().count();
    Some(TextSelection {
        start: (line_idx, start_col),
        end: (line_idx, end_col),
    })
}

fn word_bounds(chars: &[char], col: usize) -> (usize, usize) {
    let col = col.min(chars.len());
    let start = chars[..col]
        .iter()
        .rposition(|c| c.is_whitespace())
        .map_or(0, |idx| idx + 1);
    let end = chars[col..]
        .iter()
        .position(|c| c.is_whitespace())
        .map_or(chars.len(), |idx| col + idx);
    (start, end)
}

fn move_position(doc: &ParsedDocument, cursor: Position, motion: VisualMotion) -> Position {
    let (line, col) = cursor;
    let Some((first, last)) = text_bounds(doc, line) else {
        return cursor;
    };
    let next_line = || next_text_line(doc, line + 1);
    let prev_line = || prev_text_line(doc, line);
    let chars = line_chars(doc, line);
    let next_word = |from: usize| {
        (from..=last)
            .skip_while(|&idx| !chars[idx].is_whitespace())
            .find(|&idx| !chars[idx].is_whitespace())
    };
    match motion {
        VisualMotion::Left if col > first => (line, col - 1),
        VisualMotion::Left => prev_line().map_or(cursor, |(line, _, last)| (line, last)),
        VisualMotion::Right if col < last => (line, col + 1),
        VisualMotion::Right | VisualMotion::NextWord if next_word(col).is_none() => {
            next_line().map_or((line, last), |(line, first, _)| (line, first))
        }
        VisualMotion::NextWord => (line, next_word(col).unwrap_or(last)),
        VisualMotion::Right => cursor,
        VisualMotion::Up => {
            prev_line().map_or(cursor, |(line, first, last)| (line, col.clamp(first, last)))
        }
        VisualMotion::Down => {
            next_line().map_or(cursor, |(line, first, last)| (line, col.clamp(first, last)))
        }
        VisualMotion::NextHeading => doc
            .headings
            .iter()
            .find(|h| h.line_idx > line)
            .and_then(|h| next_text_line(doc, h.line_idx))
            .map_or(cursor, |(l, first, _)| (l, first)),
        VisualMotion::PrevHeading => doc
            .headings
            .iter()
            .rev()
            .find(|h| h.line_idx < line)
            .and_then(|h| next_text_line(doc, h.line_idx))
            .map_or(cursor, |(l, first, _)| (l, first)),
        VisualMotion::PrevWord => {
            let start = word_bounds(&chars, col).0;
            if col > start {
                return (line, start);
            }
            let (line, end) = match (first..start)
                .rev()
                .find(|&idx| !chars[idx].is_whitespace())
            {
                Some(end) => (line, end),
                None => match prev_line() {
                    Some((line, _, last)) => (line, last),
                    None => return cursor,
                },
            };
            (
                line,
                if line == cursor.0 {
                    word_bounds(&chars, end).0
                } else {
                    word_bounds(&line_chars(doc, line), end).0
                },
            )
        }
        VisualMotion::WordEnd => {
            let end = word_bounds(&chars, col).1.saturating_sub(1);
            if col < end {
                return (line, end);
            }
            let (line, start) = match next_word(col) {
                Some(start) => (line, start),
                None => match next_line() {
                    Some((line, first, _)) => (line, first),
                    None => return cursor,
                },
            };
            (
                line,
                word_bounds(&line_chars(doc, line), start)
                    .1
                    .saturating_sub(1),
            )
        }
        VisualMotion::LineStart => (line, first),
        VisualMotion::LineEnd => (line, last),
        VisualMotion::Top => next_text_line(doc, 0).map_or(cursor, |(l, first, _)| (l, first)),
        VisualMotion::Bottom => {
            prev_text_line(doc, doc.lines.len()).map_or(cursor, |(l, _, last)| (l, last))
        }
    }
}

impl App {
    pub fn enter_visual_mode(&mut self, term_height: u16) {
        if self.user_data.feed.active || self.active_pane().is_loading {
            return;
        }
        let pane = self.active_pane_mut();
        let PaneContent::ArticleText { parsed_doc, .. } = &pane.content else {
            return;
        };
        let view_start = pane.scroll_offset;
        let view_end = view_start + pane.effective_viewport_height(term_height);
        let matched = pane
            .search
            .selected_match_idx
            .and_then(|idx| pane.search.matches.get(idx))
            .filter(|m| (view_start..view_end).contains(&m.line_idx))
            .map(|m| {
                let col = parsed_doc.lines[m.line_idx]
                    .spans
                    .iter()
                    .flat_map(|span| span.content.chars())
                    .scan(0, |byte, c| {
                        let start = *byte;
                        *byte += c.len_utf8();
                        Some(start)
                    })
                    .take_while(|&start| start < m.start_byte_offset)
                    .count();
                (m.line_idx, col)
            });
        let Some(cursor) = matched.or_else(|| {
            next_text_line(parsed_doc, view_start)
                .or_else(|| prev_text_line(parsed_doc, view_start))
                .map(|(line, first, _)| (line, first))
        }) else {
            return;
        };
        pane.selection = Default::default();
        pane.selection.visual_cursor = Some(cursor);
        self.input_mode = InputMode::Visual;
        self.sync_visual_selection(term_height);
    }

    pub fn exit_visual_mode(&mut self) {
        self.active_pane_mut().selection = Default::default();
        self.input_mode = InputMode::Normal;
    }

    pub fn toggle_visual_anchor(&mut self, term_height: u16) {
        let selection = &mut self.active_pane_mut().selection;
        selection.selection_anchor = match selection.selection_anchor {
            Some(_) => None,
            None => selection.visual_cursor,
        };
        self.sync_visual_selection(term_height);
    }

    pub fn move_visual_cursor(&mut self, motion: VisualMotion, term_height: u16) {
        let pane = self.active_pane_mut();
        if let PaneContent::ArticleText { parsed_doc, .. } = &pane.content
            && let Some(cursor) = pane.selection.visual_cursor
        {
            pane.selection.visual_cursor = Some(move_position(parsed_doc, cursor, motion));
        }
        self.sync_visual_selection(term_height);
        if matches!(
            motion,
            VisualMotion::NextHeading | VisualMotion::PrevHeading
        ) {
            let pane = self.active_pane_mut();
            if let Some(cursor) = pane.selection.visual_cursor {
                let viewport = pane.effective_viewport_height(term_height);
                pane.scroll_offset = cursor.0.saturating_sub(viewport / 4);
            }
        }
    }

    pub fn highlight_visual_selection(&mut self, term_height: u16) {
        let pane = self.active_pane();
        let cursor = pane.selection.visual_cursor;
        if let PaneContent::ArticleText {
            title, parsed_doc, ..
        } = &pane.content
            && pane.selection.selection_anchor.is_none()
            && let Some(pos) = cursor
            && let Some(selection) = &pane.selection.text_selection
            && self
                .user_data
                .highlights
                .find_at(title, parsed_doc, selection)
                .is_none()
            && let Some(word_sel) = word_selection_at(parsed_doc, pos)
        {
            self.active_pane_mut().selection.text_selection = Some(word_sel);
        }
        self.toggle_highlight();
        let selection = &mut self.active_pane_mut().selection;
        selection.visual_cursor = cursor;
        selection.selection_anchor = None;
        self.sync_visual_selection(term_height);
    }

    pub fn copy_visual_selection(&mut self) {
        let pane = self.active_pane();
        if let PaneContent::ArticleText { parsed_doc, .. } = &pane.content {
            let selection = if pane.selection.selection_anchor.is_none() {
                pane.selection
                    .visual_cursor
                    .and_then(|pos| word_selection_at(parsed_doc, pos))
                    .or(pane.selection.text_selection)
            } else {
                pane.selection.text_selection
            };
            if let Some(selection) = selection {
                let text = crate::mouse::selection::extract_selected_text(parsed_doc, &selection);
                if crate::clipboard::copy_to_clipboard(&text) {
                    let count = text.chars().count();
                    self.set_status_message(format!("copied {} characters to clipboard", count));
                } else {
                    self.set_status_message("failed to copy (no clipboard backend found)");
                }
            }
        }
        self.exit_visual_mode();
    }

    fn sync_visual_selection(&mut self, term_height: u16) {
        let pane = self.active_pane_mut();
        let Some(cursor) = pane.selection.visual_cursor else {
            self.exit_visual_mode();
            return;
        };
        let anchor = pane.selection.selection_anchor.unwrap_or(cursor);
        let (start, end) = (anchor.min(cursor), anchor.max(cursor));
        pane.selection.text_selection = Some(TextSelection {
            start,
            end: (end.0, end.1 + 1),
        });
        pane.selection.visual_selected_char_count = if pane.selection.selection_anchor.is_some()
            && let PaneContent::ArticleText { parsed_doc, .. } = &pane.content
            && let Some(selection) = &pane.selection.text_selection
        {
            crate::mouse::selection::extract_selected_text(parsed_doc, selection)
                .chars()
                .count()
        } else {
            0
        };
        let viewport = pane.effective_viewport_height(term_height);
        pane.scroll_offset = pane
            .scroll_offset
            .max((cursor.0 + 1).saturating_sub(viewport))
            .min(cursor.0);
    }
}
