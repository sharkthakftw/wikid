use crate::api::BackgroundRequest;
use crate::app::App;

impl App {
    pub(super) fn handle_background_failure(&mut self, request: BackgroundRequest, error: String) {
        match request {
            BackgroundRequest::FeedBatch(request_id) => {
                if self.user_data.feed.pending_request_id != Some(request_id) {
                    return;
                }
                self.user_data.feed.pending_request_id = None;
                self.user_data.feed.is_fetching = false;
            }
            BackgroundRequest::DailyFeed => {
                self.daily_feed_request = crate::app::RequestState::Failed {
                    id: (),
                    error: error.clone(),
                };
                for (pane_id, request_id) in std::mem::take(&mut self.pending_open_tfa) {
                    if let Some(pane) = self.find_pane_mut(pane_id)
                        && pane.current_request_id == request_id
                    {
                        pane.is_loading = false;
                    }
                }
            }
            BackgroundRequest::Category(category) => {
                self.modals
                    .categories_modal
                    .fetching_categories
                    .remove(&category);
            }
            BackgroundRequest::Summary(title, request_id) => {
                if !self
                    .modals
                    .link_peek
                    .as_ref()
                    .is_some_and(|peek| peek.request_id == Some(request_id))
                {
                    return;
                }
                if let Some(peek) = &mut self.modals.link_peek
                    && crate::app::types::normalize_summary_title(&peek.title)
                        .eq_ignore_ascii_case(&crate::app::types::normalize_summary_title(&title))
                {
                    peek.is_loading = false;
                    peek.extract = Some("summary unavailable; reopen to retry".to_string());
                }
            }
            BackgroundRequest::Image(url, request_id) => {
                if request_id.is_some()
                    && !self
                        .modals
                        .image_modal
                        .as_ref()
                        .is_some_and(|modal| modal.request.id() == request_id)
                {
                    return;
                }
                if let Some(modal) = &mut self.modals.image_modal
                    && modal.url == url
                    && request_id.is_some()
                    && modal.request.id() == request_id
                {
                    if let Some(id) = request_id {
                        modal.request = crate::app::RequestState::Failed {
                            id,
                            error: error.clone(),
                        };
                    }
                }
            }
            BackgroundRequest::Stats | BackgroundRequest::ShortenUrl => {}
        }
        self.set_status_message(error);
    }
}
