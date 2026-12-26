use super::{App, InputMode};
use crate::api::{ApiError, NetworkCommand, wiktionary::WordLookup};
use std::cell::Cell;

pub struct DictionaryState {
    pub request_id: u64,
    pub word: String,
    pub result: Option<Result<WordLookup, ApiError>>,
    pub scroll: Cell<usize>,
    pub max_scroll: Cell<usize>,
    pub page_height: Cell<usize>,
    pub anchor: (u16, u16),
    pub return_to_visual: bool,
}

impl DictionaryState {
    pub fn scroll_by(&self, delta: isize) {
        self.scroll.set(
            self.scroll
                .get()
                .saturating_add_signed(delta)
                .min(self.max_scroll.get()),
        );
    }
}

impl App {
    pub fn lookup_word(&mut self, word: &str) {
        self.lookup_word_at(word, 0, 0);
    }

    pub fn lookup_word_at(&mut self, word: &str, x: u16, y: u16) {
        let word = word.trim().to_lowercase();
        if word.is_empty() {
            return;
        }
        let request_id = self.next_request_id();
        let result = self
            .network
            .cmd_tx
            .send(NetworkCommand::FetchDefinitions {
                request_id,
                word: word.clone(),
                timeout: self.user_data.config.network.timeout,
                offline_cache: self.user_data.config.network.offline_cache,
                cache_lifetime: self.user_data.config.network.cache_lifetime,
            })
            .err()
            .map(|_| Err(ApiError::Network("network worker unavailable".to_string())));
        self.modals.dictionary = Some(DictionaryState {
            request_id,
            word: word.clone(),
            result,
            scroll: Cell::new(0),
            max_scroll: Cell::new(0),
            page_height: Cell::new(1),
            anchor: (x, y),
            return_to_visual: false,
        });
        self.modals.link_peek = None;
        self.input_mode = InputMode::Dictionary;
    }
}

impl App {
    pub fn define_visual_word(&mut self) {
        let pane = self.active_pane();
        if pane.selection.selection_anchor.is_some() {
            return;
        }
        let Some((line_idx, col)) = pane.selection.visual_cursor else {
            return;
        };
        let super::PaneContent::ArticleText { parsed_doc, .. } = &pane.content else {
            return;
        };
        let Some(line) = parsed_doc.lines.get(line_idx) else {
            return;
        };
        let text: String = line
            .spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect();
        let Some((byte, character)) = text.char_indices().nth(col) else {
            return;
        };
        let is_word_char = |ch: char| ch.is_alphanumeric() || matches!(ch, '-' | '\'' | '’');
        if !character.is_alphanumeric() {
            return;
        }
        let mut start = byte;
        for (idx, ch) in text[..byte].char_indices().rev() {
            if !is_word_char(ch) {
                break;
            }
            start = idx;
        }
        let end = text[byte..]
            .char_indices()
            .find(|(_, ch)| !is_word_char(*ch))
            .map_or(text.len(), |(idx, _)| byte + idx);
        let word = text[start..end].trim_matches(|ch: char| !ch.is_alphanumeric());
        if word.is_empty() {
            return;
        }
        let (width, height) = crossterm::terminal::size().unwrap_or((80, 24));
        let rect = crate::mouse::active_pane_rect(self, width, height);
        let x = rect
            .x
            .saturating_add(2)
            .saturating_add(crate::ui::display_width(&text[..start]).min(u16::MAX as usize) as u16);
        let y = rect.y.saturating_add(1).saturating_add(
            line_idx
                .saturating_sub(pane.scroll_offset)
                .min(u16::MAX as usize) as u16,
        );
        self.lookup_word_at(word, x, y);
        if let Some(state) = &mut self.modals.dictionary {
            state.return_to_visual = true;
        }
    }

    pub fn define_local_match(&mut self) {
        let pane = self.active_pane();
        let Some(hit) = pane
            .search
            .selected_match_idx
            .and_then(|i| pane.search.matches.get(i))
        else {
            return;
        };
        let crate::app::PaneContent::ArticleText { parsed_doc, .. } = &pane.content else {
            return;
        };
        let Some(line) = parsed_doc.lines.get(hit.line_idx) else {
            return;
        };
        let text: String = line
            .spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect();
        let (mut start, mut end) = (hit.start_byte_offset, hit.end_byte_offset);
        if text.get(start..end).is_none() {
            return;
        }
        while start > 0 {
            let Some((i, c)) = text[..start].char_indices().next_back() else {
                break;
            };
            if !c.is_alphanumeric() {
                break;
            }
            start = i;
        }
        while end < text.len() {
            let Some(c) = text[end..].chars().next() else {
                break;
            };
            if !c.is_alphanumeric() {
                break;
            }
            end += c.len_utf8();
        }
        if let Some(word) = text.get(start..end) {
            let pane_rect = crate::mouse::active_pane_rect(
                self,
                crossterm::terminal::size().map_or(80, |size| size.0),
                crossterm::terminal::size().map_or(24, |size| size.1),
            );
            let scroll = pane.scroll_offset;
            let x = pane_rect.x.saturating_add(2).saturating_add(
                crate::ui::display_width(&text[..start]).min(u16::MAX as usize) as u16,
            );
            let y = pane_rect
                .y
                .saturating_add(1)
                .saturating_add(hit.line_idx.saturating_sub(scroll).min(u16::MAX as usize) as u16);
            self.lookup_word_at(word, x, y);
        }
    }
}
