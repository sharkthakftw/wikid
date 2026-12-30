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
    pub fn dismiss_dictionary(&mut self) {
        let return_to_visual = self
            .modals
            .dictionary
            .as_ref()
            .is_some_and(|state| state.return_to_visual)
            && self.active_pane().selection.visual_cursor.is_some();
        self.modals.dictionary = None;
        self.input_mode = if return_to_visual {
            InputMode::Visual
        } else {
            InputMode::Normal
        };
    }

    pub fn lookup_word(&mut self, word: &str) {
        self.lookup_word_at(word, 0, 0);
    }

    pub fn lookup_word_at(&mut self, word: &str, x: u16, y: u16) {
        let word = word.trim().to_lowercase();
        if word.is_empty() {
            return;
        }
        let return_to_visual = self
            .modals
            .dictionary
            .as_ref()
            .is_some_and(|state| state.return_to_visual);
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
            return_to_visual,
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
        let Some(text) = self.dictionary_line_text(line_idx) else {
            return;
        };
        let Some((byte, _)) = text.char_indices().nth(col) else {
            return;
        };
        let Some((start, word)) = word_at_byte(&text, byte) else {
            return;
        };
        let (width, height) = crossterm::terminal::size().unwrap_or((80, 24));
        let (x, y) = self.dictionary_word_anchor(line_idx, &text[..start], width, height);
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
        let line_idx = hit.line_idx;
        let byte = hit.start_byte_offset;
        let Some(text) = self.dictionary_line_text(line_idx) else {
            return;
        };
        if let Some((start, word)) = word_at_byte(&text, byte) {
            let width = crossterm::terminal::size().map_or(80, |size| size.0);
            let height = crossterm::terminal::size().map_or(24, |size| size.1);
            let (x, y) = self.dictionary_word_anchor(line_idx, &text[..start], width, height);
            self.lookup_word_at(word, x, y);
        }
    }

    fn dictionary_line_text(&self, line_idx: usize) -> Option<String> {
        let super::PaneContent::ArticleText { parsed_doc, .. } = &self.active_pane().content else {
            return None;
        };
        Some(
            parsed_doc
                .lines
                .get(line_idx)?
                .spans
                .iter()
                .map(|span| span.content.as_ref())
                .collect(),
        )
    }

    fn dictionary_word_anchor(
        &self,
        line_idx: usize,
        prefix: &str,
        width: u16,
        height: u16,
    ) -> (u16, u16) {
        let rect = crate::mouse::active_pane_rect(self, width, height);
        let x = rect
            .x
            .saturating_add(2)
            .saturating_add(crate::ui::display_width(prefix).min(u16::MAX as usize) as u16);
        let y = rect.y.saturating_add(1).saturating_add(
            line_idx
                .saturating_sub(self.active_pane().scroll_offset)
                .min(u16::MAX as usize) as u16,
        );
        (x, y)
    }
}

pub fn word_at_byte(text: &str, byte: usize) -> Option<(usize, &str)> {
    let ch = text.get(byte..)?.chars().next()?;
    let is_word_char = |c: char| c.is_alphanumeric() || matches!(c, '-' | '\'' | '’');
    if !ch.is_alphanumeric() {
        return None;
    }

    let start = text[..byte]
        .char_indices()
        .rev()
        .find(|&(_, c)| !is_word_char(c))
        .map_or(0, |(idx, c)| idx + c.len_utf8());
    let end = text[byte..]
        .char_indices()
        .find(|&(_, c)| !is_word_char(c))
        .map_or(text.len(), |(idx, _)| byte + idx);

    let trimmed_left = text[start..end].trim_start_matches(|c: char| !c.is_alphanumeric());
    let real_start = end - trimmed_left.len();
    let word = trimmed_left.trim_end_matches(|c: char| !c.is_alphanumeric());
    (!word.is_empty()).then_some((real_start, word))
}
