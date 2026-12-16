mod entries;
mod hit_test;
pub mod html;
mod layout;
pub mod most_read;
pub mod news;
mod news_layout;
pub mod on_this_day;
mod render;
mod style;
pub mod types;

pub use html::{parse_onthisday_event, parse_story_html, strip_html_tags, wrap_story_spans};
pub use news::{get_ongoing_links, get_recent_deaths_links, render_news_modal};
pub use on_this_day::{get_otd_tab_at, render_on_this_day_modal, today_date_str};
pub use types::{
    CachedWrappedItem, DailyFeedCache, DailyFeedKind, DailyFeedModalState, FeedEntry, OnThisDayTab,
    ParsedStory, SpanStyle, StyledChunk,
};

pub use entries::get_feed_entries;
pub use hit_test::{get_daily_feed_item_at, get_daily_feed_link_at};
pub use layout::{compute_daily_feed_modal_area, get_modal_item_line_offset};
pub use render::render_daily_feed_modal;

use layout::wrapped_item_offsets;
use style::{link_style, story_spans};

pub(crate) use layout::on_this_day_regions;
