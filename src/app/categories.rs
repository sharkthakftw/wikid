use super::{App, PaneContent};

impl App {
    pub(crate) fn select_category(&mut self, idx: usize) {
        self.modals.categories_modal.cursor_idx = idx;
        self.modals.categories_modal.article_cursor_idx = 0;

        let pane = self.active_pane();
        if let PaneContent::ArticleText { parsed_doc, .. } = &pane.content
            && let Some(cat) = parsed_doc.categories.get(idx)
        {
            let cat = cat.clone();
            self.fetch_category_members_if_needed(&cat);
        }
    }

    pub(crate) fn move_category_cursor(&mut self, delta: i32) {
        if delta == 0 {
            return;
        }
        let PaneContent::ArticleText { parsed_doc, .. } = &self.active_pane().content else {
            return;
        };
        let modal = &self.modals.categories_modal;
        let total = if modal.focus_right {
            parsed_doc
                .categories
                .get(
                    modal
                        .cursor_idx
                        .min(parsed_doc.categories.len().saturating_sub(1)),
                )
                .and_then(|category| modal.cached_members.get(category))
                .map_or(0, Vec::len)
        } else {
            parsed_doc.categories.len()
        };
        if total == 0 {
            return;
        }
        let current = if modal.focus_right {
            modal.article_cursor_idx
        } else {
            modal.cursor_idx
        };
        let next = if delta < 0 {
            if current == 0 { total - 1 } else { current - 1 }
        } else {
            (current + 1) % total
        };
        if modal.focus_right {
            self.modals.categories_modal.article_cursor_idx = next;
        } else {
            self.select_category(next);
        }
    }
}
