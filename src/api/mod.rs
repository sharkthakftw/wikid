pub mod article;
pub mod category;
pub mod daily_feed;
mod dispatch_failure;
pub mod feed;
pub mod images;
pub mod random;
pub mod search;
pub mod shorten;
pub mod stats;
pub mod summary;
pub mod talk;
pub mod updates;
pub mod wiktionary;
mod worker;
pub use worker::run_worker;

pub use daily_feed::DailyFeed;
pub use stats::WikiStatistics;

use crate::feed::algorithm::FeedItem;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    Network(String),
    Parse(String),
    Wikipedia(String),
    NotFound(String),
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiError::Network(msg) => write!(f, "network error: {}", msg),
            ApiError::Parse(msg) => write!(f, "parse error: {}", msg),
            ApiError::Wikipedia(msg) => write!(f, "Wikipedia error: {}", msg),
            ApiError::NotFound(msg) => write!(f, "not found: {}", msg),
        }
    }
}

impl std::error::Error for ApiError {}

impl From<ureq::Error> for ApiError {
    fn from(err: ureq::Error) -> Self {
        ApiError::Network(err.to_string())
    }
}

pub(crate) fn send_request_json<T: serde::de::DeserializeOwned>(
    req: ureq::Request,
    timeout_secs: u64,
) -> Result<T, ApiError> {
    let resp = req
        .timeout(std::time::Duration::from_secs(timeout_secs.max(1)))
        .call()
        .map_err(|e| ApiError::Network(e.to_string()))?;
    resp.into_json().map_err(|e| ApiError::Parse(e.to_string()))
}

#[derive(Debug, Clone)]
pub struct SearchResultItem {
    pub title: String,
    pub snippet: String,
    pub has_audio: bool,
}

pub enum NetworkCommand {
    FetchDefinitions {
        request_id: u64,
        word: String,
        timeout: u64,
        offline_cache: bool,
        cache_lifetime: u64,
    },
    FetchAssociatedPage {
        request_id: u64,
        pane_id: usize,
        title: String,
        timeout: u64,
    },
    Search {
        request_id: u64,
        pane_id: usize,
        query: String,
        limit: usize,
        timeout: u64,
    },
    FetchArticle {
        request_id: u64,
        pane_id: usize,
        title: String,
        timeout: u64,
        offline_cache: bool,
        cache_lifetime: u64,
    },
    FetchRandomArticle {
        request_id: u64,
        pane_id: usize,
        timeout: u64,
        offline_cache: bool,
        cache_lifetime: u64,
    },
    FetchFeedBatch {
        request_id: u64,
        timeout: u64,
    },
    FetchDailyFeed {
        timeout: u64,
        offline_cache: bool,
    },
    FetchStats {
        timeout: u64,
    },
    CheckForUpdates {
        timeout: u64,
    },
    FetchImage {
        request_id: Option<u64>,
        url: String,
        timeout: u64,
    },
    FetchCategoryMembers {
        category: String,
        limit: usize,
        timeout: u64,
    },
    DecodeHalfblockImage {
        url: String,
        path: std::path::PathBuf,
        cols: usize,
        rows: usize,
        filter: crate::config::HalfblockFilter,
    },
    PredecodeKittyImage {
        path: std::path::PathBuf,
    },
    ShortenUrl {
        url: String,
        timeout: u64,
    },
    FetchSummary {
        request_id: u64,
        title: String,
        timeout: u64,
    },
}

#[derive(Debug)]
pub enum BackgroundRequest {
    FeedBatch(u64),
    DailyFeed,
    Stats,
    Image(String, Option<u64>),
    Category(String),
    ShortenUrl,
    Summary(String, u64),
}

#[derive(Debug)]
pub enum NetworkEvent {
    DefinitionsResult {
        request_id: u64,
        result: Result<wiktionary::WordLookup, ApiError>,
    },
    AssociatedPageResult {
        request_id: u64,
        pane_id: usize,
        result: Result<Option<talk::AssociatedPage>, ApiError>,
    },
    BackgroundFailed {
        request: BackgroundRequest,
        error: String,
    },
    SearchResult {
        request_id: u64,
        pane_id: usize,
        query: String,
        results: Vec<SearchResultItem>,
    },
    ArticleResult {
        request_id: u64,
        pane_id: usize,
        title: String,
        content: String,
    },
    FeedBatchLoaded {
        request_id: u64,
        items: Vec<FeedItem>,
    },
    DailyFeedLoaded(Box<DailyFeed>),
    StatsLoaded(WikiStatistics),
    UpdateCheckResult {
        latest_tag: Result<String, String>,
    },
    ImageLoaded {
        request_id: Option<u64>,
        url: String,
        path: std::path::PathBuf,
    },
    HalfblockImageDecoded {
        url: String,
        cols: usize,
        rows: usize,
        filter: crate::config::HalfblockFilter,
        lines: Vec<ratatui::text::Line<'static>>,
    },
    HalfblockImageDecodeFailed {
        url: String,
        cols: usize,
        rows: usize,
        filter: crate::config::HalfblockFilter,
    },
    CategoryMembersLoaded {
        category: String,
        members: Vec<String>,
    },
    UrlShortened {
        original_url: String,
        short_url: String,
    },
    SummaryLoaded {
        request_id: u64,
        title: String,
        description: Option<String>,
        extract: Option<String>,
    },
    Error {
        request_id: u64,
        pane_id: usize,
        error: ApiError,
    },
}

pub fn default_agent() -> ureq::Agent {
    ureq::builder()
        .user_agent(concat!(
            "wikid/",
            env!("CARGO_PKG_VERSION"),
            " (https://github.com/sharkthakftw/wikid)"
        ))
        .build()
}

pub fn article_url(title: &str) -> String {
    format!("https://en.wikipedia.org/wiki/{}", title.replace(' ', "_"))
}
