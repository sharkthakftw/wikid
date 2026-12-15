#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DailyFeedKind {
    News,
    OnThisDay,
    MostRead,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OnThisDayTab {
    #[default]
    Events,
    Births,
    Deaths,
    Holidays,
}

#[derive(Clone, Debug, Default)]
pub struct ParsedStory {
    pub chunks: Vec<StyledChunk>,
    pub links: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct CachedWrappedItem {
    pub links: Vec<String>,
    pub wrapped_lines: Vec<Vec<(String, SpanStyle)>>,
    pub year_str: String,
    pub elapsed_str: String,
}

#[derive(Clone, Debug, Default)]
pub struct DailyFeedCache {
    pub most_read_entries: Option<Vec<FeedEntry>>,

    pub news_parsed: Vec<ParsedStory>,
    pub news_width: usize,
    pub news_wrapped: Vec<CachedWrappedItem>,

    pub otd_events_parsed: Vec<ParsedStory>,
    pub otd_births_parsed: Vec<ParsedStory>,
    pub otd_deaths_parsed: Vec<ParsedStory>,
    pub otd_holidays_parsed: Vec<ParsedStory>,

    pub otd_cached_tab: Option<OnThisDayTab>,
    pub otd_cached_width: usize,
    pub otd_wrapped: Vec<CachedWrappedItem>,
}

impl DailyFeedCache {
    pub(crate) fn invalidate_feed_data(&mut self) {
        *self = Self::default();
    }
}

#[derive(Clone, Debug)]
pub struct DailyFeedModalState {
    pub kind: DailyFeedKind,
    pub cursor_idx: usize,
    pub link_idx: usize,
    pub otd_tab: OnThisDayTab,
    pub scroll: usize,
    pub cache: std::cell::RefCell<DailyFeedCache>,
}

impl DailyFeedModalState {
    pub(crate) fn reset_position(&mut self) {
        self.cursor_idx = 0;
        self.link_idx = 0;
        self.scroll = 0;
    }

    pub(crate) fn select_otd_tab(&mut self, tab: OnThisDayTab) {
        self.otd_tab = tab;
        self.reset_position();
    }
}

impl Default for DailyFeedModalState {
    fn default() -> Self {
        Self {
            kind: DailyFeedKind::News,
            cursor_idx: 0,
            link_idx: 0,
            otd_tab: OnThisDayTab::Events,
            scroll: 0,
            cache: std::cell::RefCell::new(DailyFeedCache::default()),
        }
    }
}

#[derive(Clone, Debug)]
pub struct FeedEntry {
    pub title: String,
    pub target_article: String,
    pub suffix: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SpanStyle {
    Normal,
    Bold,
    Italic,
    Link { link_idx: usize, title: String },
    BoldLink { link_idx: usize, title: String },
}

#[derive(Debug, Clone)]
pub struct StyledChunk {
    pub text: String,
    pub style: SpanStyle,
}
