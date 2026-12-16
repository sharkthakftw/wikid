use crate::api::BackgroundRequest;
use crate::app::App;

impl App {
    pub(super) fn handle_background_failure(&mut self, request: BackgroundRequest, error: String) {
        match request {
            BackgroundRequest::FeedBatch => self.user_data.feed.is_fetching = false,
            BackgroundRequest::DailyFeed => {
                self.daily_feed_fetching = false;
                self.daily_feed_error = Some(error.clone());
                if let Some((pane_id, request_id)) = self.pending_open_tfa.take()
                    && let Some(pane) = self.find_pane_mut(pane_id)
                    && pane.current_request_id == request_id
                {
                    pane.is_loading = false;
                }
            }
            BackgroundRequest::Category(category) => {
                self.modals
                    .categories_modal
                    .fetching_categories
                    .remove(&category);
            }
            BackgroundRequest::Summary(title) => {
                if let Some(peek) = &mut self.modals.link_peek
                    && crate::parser::url_decode(&peek.title)
                        .replace('_', " ")
                        .trim()
                        .eq_ignore_ascii_case(
                            crate::parser::url_decode(&title).replace('_', " ").trim(),
                        )
                {
                    peek.is_loading = false;
                    peek.extract = Some("summary unavailable; reopen to retry".to_string());
                }
            }
            BackgroundRequest::Image(url) => {
                if let Some(modal) = &mut self.modals.image_modal
                    && modal.url == url
                {
                    modal.failed = true;
                }
            }
            BackgroundRequest::Stats | BackgroundRequest::ShortenUrl => {}
        }
        self.set_status_message(error);
    }
}
