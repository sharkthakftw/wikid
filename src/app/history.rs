use super::App;
use crate::ipc::WikiTarget;

impl App {
    pub fn open_article(&mut self, title: &str) {
        let pane_id = self.active_pane().id;
        self.open_article_in_pane(pane_id, title);
    }

    pub(crate) fn open_article_in_pane(&mut self, pane_id: usize, title: &str) {
        let Some(active_pane) = self.find_pane_mut(pane_id) else {
            return;
        };
        if let Some(old_title) = active_pane.title_ref()
            && old_title != title
        {
            active_pane.history_back.push(old_title.to_owned());
            active_pane.history_forward.clear();
        }
        active_pane.prepare_for_article_fetch(title);
        self.send_fetch_article(pane_id, title.to_string());
    }

    pub fn toggle_talk_page(&mut self) {
        if self.user_data.feed.active || self.active_pane().is_loading {
            return;
        }
        let Some(title) = self.active_pane().title() else {
            self.set_status_message("open an article first");
            return;
        };
        let request_id = self.next_request_id();
        let pane = self.active_pane_mut();
        let pane_id = pane.id;
        pane.current_request_id = request_id;
        let command = crate::api::NetworkCommand::FetchAssociatedPage {
            request_id,
            pane_id,
            title,
            timeout: self.user_data.config.network.timeout,
        };
        if self.network.cmd_tx.send(command).is_err() {
            self.set_status_message("could not request the associated page");
        } else {
            self.set_status_message("looking up associated page...");
        }
    }

    pub fn open_ipc_target(&mut self, target: WikiTarget) {
        self.prepare_ipc_tab();
        match target {
            WikiTarget::Article(t) => {
                self.open_article(&t);
                self.set_status_message(format!("opened '{}'", t));
            }
            WikiTarget::Search(q) => {
                self.start_search(q.clone());
                self.set_status_message(format!("searching '{}'", q));
            }
        }
    }

    pub fn prepare_ipc_tab(&mut self) {
        self.input_mode = super::InputMode::Normal;
        self.user_data.feed.active = false;
        self.modals.daily_feed_modal = None;
        if !(self.workspace.tabs.len() == 1
            && matches!(self.active_pane().content, super::PaneContent::Empty))
        {
            self.new_tab();
        }
    }

    pub fn open_article_in_background_tab(&mut self, title: &str) {
        let cur_tab = self.workspace.active_tab_idx;
        self.new_tab();
        let pane_id = self.active_pane().id;
        self.active_pane_mut().prepare_for_article_fetch(title);
        self.send_fetch_article(pane_id, title.to_string());
        self.workspace.active_tab_idx = cur_tab;
        self.set_status_message(format!("opened '{}' in background tab", title));
    }

    pub fn intra_jump_back(&mut self, term_height: u16) {
        let pane = self.active_pane_mut();
        if let Some(prev_scroll) = pane.intra_jump_back.pop() {
            let cur_scroll = pane.scroll_offset;
            pane.intra_jump_forward.push(cur_scroll);
            pane.scroll_offset = prev_scroll;
            self.clamp_link_selection_to_viewport(term_height);
        }
    }

    pub fn intra_jump_forward(&mut self, term_height: u16) {
        let pane = self.active_pane_mut();
        if let Some(next_scroll) = pane.intra_jump_forward.pop() {
            let cur_scroll = pane.scroll_offset;
            pane.intra_jump_back.push(cur_scroll);
            pane.scroll_offset = next_scroll;
            self.clamp_link_selection_to_viewport(term_height);
        }
    }

    pub fn history_back(&mut self) {
        let active_pane = self.active_pane_mut();
        if let Some(target_title) = active_pane.history_back.pop() {
            if let Some(cur) = active_pane.title() {
                active_pane.history_forward.push(cur);
            }
            let pane_id = active_pane.id;
            active_pane.prepare_for_article_fetch(&target_title);
            active_pane.history_trail_started_at = Some(std::time::Instant::now());
            self.send_fetch_article(pane_id, target_title);
        }
    }

    pub fn history_forward(&mut self) {
        let active_pane = self.active_pane_mut();
        if let Some(target_title) = active_pane.history_forward.pop() {
            if let Some(cur) = active_pane.title() {
                active_pane.history_back.push(cur);
            }
            let pane_id = active_pane.id;
            active_pane.prepare_for_article_fetch(&target_title);
            active_pane.history_trail_started_at = Some(std::time::Instant::now());
            self.send_fetch_article(pane_id, target_title);
        }
    }
}
