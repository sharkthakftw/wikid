use super::{DailyFeedKind, DailyFeedModalState, FeedEntry, strip_html_tags};
use crate::api::daily_feed::{DailyFeed, MostReadArticle};
use crate::app::App;

const MOST_READ: usize = 25;

pub(super) fn most_read_articles(feed: &DailyFeed) -> &[MostReadArticle] {
    let Some(payload) = &feed.mostread else {
        return &[];
    };
    &payload.articles[..payload.articles.len().min(MOST_READ)]
}

fn news_targets(feed: &DailyFeed) -> impl Iterator<Item = Option<&str>> {
    feed.news
        .iter()
        .map(|item| item.links.first().map(|link| link.title.as_str()))
        .chain(feed.ongoing.first().map(|item| Some(item.target.as_str())))
        .chain(
            feed.recent_deaths
                .first()
                .map(|item| Some(item.target.as_str())),
        )
}

impl DailyFeedModalState {
    pub(crate) fn entry_count(&self, feed: &DailyFeed) -> usize {
        match self.kind {
            DailyFeedKind::News => news_targets(feed).count(),
            DailyFeedKind::OnThisDay => self.otd_tab.events(feed).len(),
            DailyFeedKind::MostRead => most_read_articles(feed).len(),
        }
    }

    pub(crate) fn selected_target<'a>(&self, feed: &'a DailyFeed) -> Option<&'a str> {
        match self.kind {
            DailyFeedKind::News => news_targets(feed).nth(self.cursor_idx).flatten(),
            DailyFeedKind::OnThisDay => self
                .otd_tab
                .events(feed)
                .get(self.cursor_idx)?
                .pages
                .first()
                .map(|page| page.title.as_str()),
            DailyFeedKind::MostRead => most_read_articles(feed)
                .get(self.cursor_idx)
                .map(|item| item.title.as_str()),
        }
    }
}

pub fn get_feed_entries(app: &App, kind: DailyFeedKind) -> Vec<FeedEntry> {
    let feed = match &app.daily_feed {
        Some(f) => f,
        None => return Vec::new(),
    };

    match kind {
        DailyFeedKind::News => {
            let mut entries = Vec::new();
            for item in &feed.news {
                let first_link = item.links.first();
                let clean_story = strip_html_tags(item.story.as_deref().unwrap_or(""));
                entries.push(FeedEntry {
                    title: if !clean_story.is_empty() {
                        clean_story
                    } else {
                        first_link
                            .map(|link| link.display_title().to_string())
                            .unwrap_or_default()
                    },
                    target_article: first_link
                        .map(|link| link.title.clone())
                        .unwrap_or_default(),
                    suffix: None,
                });
            }

            if !feed.ongoing.is_empty() {
                let first_target = feed
                    .ongoing
                    .first()
                    .map(|o| o.target.clone())
                    .unwrap_or_default();
                entries.push(FeedEntry {
                    title: "Ongoing".to_string(),
                    target_article: first_target,
                    suffix: None,
                });
            }
            if !feed.recent_deaths.is_empty() {
                let first_target = feed
                    .recent_deaths
                    .first()
                    .map(|d| d.target.clone())
                    .unwrap_or_default();
                entries.push(FeedEntry {
                    title: "Recent deaths".to_string(),
                    target_article: first_target,
                    suffix: None,
                });
            }
            entries
        }
        DailyFeedKind::OnThisDay => {
            let otd_tab = app
                .modals
                .daily_feed_modal
                .as_ref()
                .map(|m| m.otd_tab)
                .unwrap_or_default();

            let mut entries = Vec::new();
            for event in otd_tab.events(feed) {
                let target = event
                    .pages
                    .first()
                    .map(|p| p.title.clone())
                    .unwrap_or_default();
                let year_str = match event.year {
                    Some(y) if y < 0 => format!("{} BC", y.abs()),
                    Some(y) => format!("{}", y),
                    None => "Holiday".to_string(),
                };
                let clean_text = strip_html_tags(&event.text);
                let display = format!("[ {} ]  {}", year_str, clean_text);
                entries.push(FeedEntry {
                    title: display,
                    target_article: target,
                    suffix: None,
                });
            }
            entries
        }
        DailyFeedKind::MostRead => {
            let mut entries = Vec::new();
            for (idx, item) in most_read_articles(feed).iter().enumerate() {
                let rank_str = format!("{}. ", idx + 1);
                let views_str = item.views.map(crate::api::stats::format_metric);
                let display = format!("{}{}", rank_str, item.display_title());
                entries.push(FeedEntry {
                    title: display,
                    target_article: item.title.clone(),
                    suffix: views_str.map(|v| format!("  {} views", v)),
                });
            }
            entries
        }
    }
}
