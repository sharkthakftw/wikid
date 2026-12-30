use super::{App, InputMode, PaneContent, TextSelection};
use crate::highlights::{HighlightsStore, find_highlight_line};

impl App {
    pub fn toggle_highlight(&mut self) {
        if self.user_data.feed.active || self.active_pane().is_loading {
            return;
        }
        let store = &mut self.user_data.highlights;
        *store = HighlightsStore::load();
        let tab = &self.workspace.tabs[self.workspace.active_tab_idx];
        let pane = &tab.panes[tab.active_pane_idx];
        let PaneContent::ArticleText {
            title, parsed_doc, ..
        } = &pane.content
        else {
            return;
        };
        let title = title.clone();
        let view = pane.scroll_offset..pane.scroll_offset + pane.viewport_height;
        let clicked = pane
            .selection
            .selection_anchor
            .filter(|(line, _)| view.contains(line))
            .map(|(line, col)| TextSelection {
                start: (line, col),
                end: (line, col + 1),
            });
        let selection = pane.selection.text_selection;
        match store.toggle(&title, parsed_doc, selection, clicked) {
            crate::highlights::HighlightChange::Removed(removed) => {
                self.modals
                    .highlights_modal
                    .deleted
                    .push((title.clone(), vec![removed]));
                self.set_status_message("highlight removed");
            }
            crate::highlights::HighlightChange::Added => {
                self.set_status_message("highlight saved");
            }
            crate::highlights::HighlightChange::Unchanged => {
                self.set_status_message("select text or press V to highlight");
                return;
            }
        }
        self.active_pane_mut().selection = Default::default();
        self.refresh_highlights(&title);
    }

    pub fn jump_highlight(&mut self, forward: bool, term_height: u16) {
        if self.user_data.feed.active || self.active_pane().is_loading {
            return;
        }
        let pane = self.active_pane_mut();
        let current = pane.scroll_offset;
        let mut lines = pane
            .highlights
            .iter()
            .filter(|h| h.is_start)
            .map(|h| h.line_idx);
        let target = if forward {
            lines.find(|&line| line > current)
        } else {
            lines.rfind(|&line| line < current)
        };
        let Some(line) = target else {
            self.set_status_message(if forward {
                "no highlights below"
            } else {
                "no highlights above"
            });
            return;
        };
        self.jump_to_highlight_line(line, term_height);
    }

    fn jump_to_highlight_line(&mut self, line: usize, term_height: u16) {
        let pane = self.active_pane_mut();
        pane.intra_jump_back.push(pane.scroll_offset);
        pane.intra_jump_forward.clear();
        pane.scroll_offset = line;
        self.clamp_link_selection_to_viewport(term_height);
    }

    pub fn refresh_highlights(&mut self, title: &str) {
        let key = HighlightsStore::key(title);
        let highlights = self.user_data.highlights.get(title);
        for tab in &mut self.workspace.tabs {
            for pane in &mut tab.panes {
                if pane
                    .title_ref()
                    .is_some_and(|title| HighlightsStore::key(title) == key)
                {
                    pane.resolve_highlights(highlights);
                }
            }
        }
    }

    pub fn open_highlights_viewer(&mut self) {
        self.user_data.highlights = HighlightsStore::load();
        let store = &self.user_data.highlights;
        for tab in &mut self.workspace.tabs {
            for pane in &mut tab.panes {
                if let Some(title) = pane.title() {
                    pane.resolve_highlights(store.get(&title));
                }
            }
        }
        let current = self.active_pane().title_ref().map(HighlightsStore::key);
        let article_idx = current.and_then(|key| {
            self.user_data
                .highlights
                .articles
                .keys()
                .position(|title| *title == key)
        });
        self.modals.highlights_modal.article_idx = article_idx.unwrap_or(0);
        self.modals.highlights_modal.highlight_idx = 0;
        self.modals.highlights_modal.focus_right = article_idx.is_some();
        self.input_mode = InputMode::Highlights;
    }

    pub fn delete_selected_highlight(&mut self) {
        let modal = &self.modals.highlights_modal;
        let idx = modal.highlight_idx;
        let Some((title, _)) = modal.selected_article(&self.user_data.highlights) else {
            return;
        };
        let title = title.to_string();
        if let Some(removed) = self.user_data.highlights.remove(&title, idx) {
            self.finish_highlight_deletion(title, vec![removed]);
        }
    }

    pub fn delete_article_highlights(&mut self, title: String) {
        if let Some(removed) = self.user_data.highlights.remove_article(&title) {
            self.finish_highlight_deletion(title, removed);
        }
    }

    fn finish_highlight_deletion(
        &mut self,
        title: String,
        removed: Vec<crate::highlights::Highlight>,
    ) {
        self.refresh_highlights(&title);
        let store = &self.user_data.highlights;
        let remaining = store.get(&title).len();
        let modal = &mut self.modals.highlights_modal;
        if remaining == 0 {
            modal.article_idx = modal
                .article_idx
                .min(store.articles.len().saturating_sub(1));
            modal.highlight_idx = 0;
            modal.focus_right = false;
        } else {
            modal.highlight_idx = modal.highlight_idx.min(remaining - 1);
        }
        let count = removed.len();
        modal.deleted.push((title, removed));
        self.set_status_message(if count == 1 {
            "highlight removed · u undo".to_string()
        } else {
            format!("{} highlights removed · u undo", count)
        });
    }

    pub fn undo_highlight_deletion(&mut self) {
        let modal = &mut self.modals.highlights_modal;
        let Some((title, highlights)) = modal.deleted.pop() else {
            self.set_status_message("nothing to undo");
            return;
        };
        let first = highlights.first().cloned();
        let store = &mut self.user_data.highlights;
        store.restore(&title, highlights);
        let key = HighlightsStore::key(&title);
        modal.article_idx = store.articles.keys().position(|k| *k == key).unwrap_or(0);
        modal.highlight_idx = store
            .get(&title)
            .iter()
            .position(|h| Some(h) == first.as_ref())
            .unwrap_or(0);
        modal.focus_right = true;
        self.refresh_highlights(&title);
        self.set_status_message("highlight restored");
    }

    pub fn open_selected_highlight(&mut self, new_tab: bool, term_height: u16) {
        let modal = &self.modals.highlights_modal;
        let Some((title, highlights)) = modal.selected_article(&self.user_data.highlights) else {
            return;
        };
        let Some(highlight) = highlights.get(modal.highlight_idx).cloned() else {
            return;
        };
        let title = title.to_string();
        self.input_mode = InputMode::Normal;

        if !new_tab
            && !self.active_pane().is_loading
            && let PaneContent::ArticleText {
                title: current,
                parsed_doc,
                ..
            } = &self.active_pane().content
            && HighlightsStore::key(current) == title
        {
            let Some(line) = find_highlight_line(parsed_doc, &highlight) else {
                self.set_status_message("highlighted text is no longer in this article");
                return;
            };
            self.jump_to_highlight_line(line, term_height);
            return;
        }

        if new_tab {
            self.new_tab();
        }
        self.open_article(&title);
        let pane = self.active_pane_mut();
        pane.pending_highlight = Some((pane.current_request_id, highlight));
    }
}
