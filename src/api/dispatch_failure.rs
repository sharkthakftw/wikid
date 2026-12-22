use super::{ApiError, BackgroundRequest, NetworkCommand, NetworkEvent};

impl NetworkCommand {
    pub(crate) fn into_dispatch_failure(self) -> Option<NetworkEvent> {
        let message = "network worker unavailable".to_string();
        let error = ApiError::Network(message.clone());
        let request = match self {
            Self::Search {
                request_id,
                pane_id,
                ..
            }
            | Self::FetchArticle {
                request_id,
                pane_id,
                ..
            }
            | Self::FetchRandomArticle {
                request_id,
                pane_id,
                ..
            } => {
                return Some(NetworkEvent::Error {
                    request_id,
                    pane_id,
                    error,
                });
            }
            Self::FetchAssociatedPage {
                request_id,
                pane_id,
                ..
            } => {
                return Some(NetworkEvent::AssociatedPageResult {
                    request_id,
                    pane_id,
                    result: Err(error),
                });
            }
            Self::FetchDefinitions { request_id, .. } => {
                return Some(NetworkEvent::DefinitionsResult {
                    request_id,
                    result: Err(error),
                });
            }
            Self::DecodeHalfblockImage {
                url,
                cols,
                rows,
                filter,
                ..
            } => {
                return Some(NetworkEvent::HalfblockImageDecodeFailed {
                    url,
                    cols,
                    rows,
                    filter,
                });
            }
            Self::CheckForUpdates { .. } => {
                return Some(NetworkEvent::UpdateCheckResult {
                    latest_tag: Err(message),
                });
            }
            Self::FetchFeedBatch { request_id, .. } => BackgroundRequest::FeedBatch(request_id),
            Self::FetchDailyFeed { .. } => BackgroundRequest::DailyFeed,
            Self::FetchStats { .. } => BackgroundRequest::Stats,
            Self::FetchImage {
                url, request_id, ..
            } => BackgroundRequest::Image(url, request_id),
            Self::FetchCategoryMembers { category, .. } => BackgroundRequest::Category(category),
            Self::ShortenUrl { .. } => BackgroundRequest::ShortenUrl,
            Self::FetchSummary {
                title, request_id, ..
            } => BackgroundRequest::Summary(title, request_id),
            Self::PredecodeKittyImage { .. } => return None,
        };
        Some(NetworkEvent::BackgroundFailed {
            request,
            error: message,
        })
    }
}
