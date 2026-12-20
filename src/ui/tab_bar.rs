use crate::app::{App, PaneContent, Tab};
use crate::theme;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::Paragraph,
};
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Default)]
pub struct TabBarCache {
    pub key: u64,
    pub rendered_line: Line<'static>,
    pub tab_titles: Vec<String>,
    pub visible_range: (usize, usize),
}

#[derive(Hash)]
enum TabTitleSource<'a> {
    Loading {
        title: Option<&'a str>,
        spinner: &'static str,
    },
    Article {
        title: &'a str,
        has_audio: bool,
        is_saved: bool,
    },
    Search(&'a str),
    Error(&'a str),
    Empty,
    MissingPane,
}

fn tab_title_source<'a>(app: &App, tab: &'a Tab) -> TabTitleSource<'a> {
    if let Some(pane) = tab.panes.iter().find(|pane| pane.is_loading) {
        return TabTitleSource::Loading {
            title: pane.loading_title.as_deref(),
            spinner: crate::ui::current_spinner_frame(),
        };
    }
    match tab.panes.get(tab.active_pane_idx).map(|pane| &pane.content) {
        Some(PaneContent::ArticleText {
            title, parsed_doc, ..
        }) => TabTitleSource::Article {
            title,
            has_audio: parsed_doc.spoken_audio.is_some(),
            is_saved: app.user_data.saved_lists.is_article_saved_anywhere(title),
        },
        Some(PaneContent::SearchResults { query, .. }) => TabTitleSource::Search(query),
        Some(PaneContent::Error(error)) => TabTitleSource::Error(error),
        Some(PaneContent::Empty) => TabTitleSource::Empty,
        None => TabTitleSource::MissingPane,
    }
}

fn compute_tab_bar_key(app: &App, area_width: u16, sources: &[TabTitleSource<'_>]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    theme::Palette::from_config(&app.user_data.config.theme).hash(&mut hasher);
    app.workspace.active_tab_idx.hash(&mut hasher);
    app.workspace.tabs.len().hash(&mut hasher);
    area_width.hash(&mut hasher);
    app.user_data.config.ui.icons.hash(&mut hasher);

    for (tab, source) in app.workspace.tabs.iter().zip(sources) {
        tab.name.hash(&mut hasher);
        tab.active_pane_idx.hash(&mut hasher);
        tab.panes.len().hash(&mut hasher);
        source.hash(&mut hasher);
    }

    hasher.finish()
}

fn build_tab_bar_line(
    tab_titles: &[String],
    active_idx: usize,
    area_width: u16,
) -> (Line<'static>, (usize, usize)) {
    let total_tabs = tab_titles.len();
    let active_idx = active_idx.min(total_tabs.saturating_sub(1));
    let (start_idx, end_idx) = compute_visible_range(tab_titles, active_idx, area_width);

    let mut tab_spans = Vec::new();
    tab_spans.push(Span::raw(" "));

    if start_idx > 0 {
        tab_spans.push(Span::styled(
            "< ",
            Style::default().fg(theme::current().yellow).bold(),
        ));
    }

    for (i, title) in tab_titles
        .iter()
        .enumerate()
        .take(end_idx + 1)
        .skip(start_idx)
    {
        let is_active = i == active_idx;
        if is_active {
            let active_style = Style::default()
                .fg(theme::current().lime)
                .bg(theme::current().light_bg)
                .bold();
            tab_spans.push(Span::styled(format!(" {} ", title), active_style));
        } else {
            let inactive_style = Style::default().fg(theme::current().grey);
            tab_spans.push(Span::styled(format!(" {} ", title), inactive_style));
        }
        tab_spans.push(Span::raw("  "));
    }

    if end_idx + 1 < total_tabs {
        tab_spans.push(Span::styled(
            "> ",
            Style::default().fg(theme::current().yellow).bold(),
        ));
    }

    (Line::from(tab_spans), (start_idx, end_idx))
}

fn format_tab_title(
    source: &TabTitleSource<'_>,
    tab: &Tab,
    index: usize,
    total_tabs: usize,
    show_icons: bool,
) -> String {
    let (icon, raw_title, is_saved) = match source {
        TabTitleSource::Loading { title, spinner } => (
            *spinner,
            title.unwrap_or("loading...").to_lowercase(),
            false,
        ),
        TabTitleSource::Article {
            title,
            has_audio,
            is_saved,
        } => {
            let icon = if show_icons {
                if *has_audio { "󰎆" } else { "≡" }
            } else if *has_audio {
                "♪"
            } else {
                ""
            };
            (icon, title.to_lowercase(), *is_saved)
        }
        TabTitleSource::Search(query) => (
            if show_icons { "󰍉" } else { "" },
            format!("search: {}", query.to_lowercase()),
            false,
        ),
        TabTitleSource::Error(_) => (
            if show_icons { "󰅚" } else { "" },
            "error".to_string(),
            false,
        ),
        TabTitleSource::Empty | TabTitleSource::MissingPane => (
            if show_icons { "󰋜" } else { "" },
            tab.name.to_lowercase(),
            false,
        ),
    };

    let star = if is_saved {
        if show_icons { " ★" } else { " *" }
    } else {
        ""
    };

    if icon.is_empty() {
        if total_tabs > 1 {
            format!("{} {}{}", index + 1, raw_title, star)
        } else {
            format!("{}{}", raw_title, star)
        }
    } else if total_tabs > 1 {
        format!("{} {} {}{}", icon, index + 1, raw_title, star)
    } else {
        format!("{} {}{}", icon, raw_title, star)
    }
}

pub fn compute_tab_titles(app: &App) -> Vec<String> {
    app.workspace
        .tabs
        .iter()
        .enumerate()
        .map(|(i, tab)| {
            format_tab_title(
                &tab_title_source(app, tab),
                tab,
                i,
                app.workspace.tabs.len(),
                app.user_data.config.ui.icons,
            )
        })
        .collect()
}

pub fn compute_visible_range(
    tab_titles: &[String],
    active_idx: usize,
    area_width: u16,
) -> (usize, usize) {
    let total_tabs = tab_titles.len();
    if total_tabs == 0 {
        return (0, 0);
    }

    let active_idx = active_idx.min(total_tabs - 1);
    let max_available_width = (area_width as usize).saturating_sub(4);

    let mut start_idx = active_idx;
    let mut end_idx = active_idx;
    let mut current_width = crate::ui::display_width(&tab_titles[active_idx]) + 4;

    loop {
        let mut expanded = false;

        if end_idx + 1 < total_tabs {
            let next_w = crate::ui::display_width(&tab_titles[end_idx + 1]) + 4;
            if current_width + next_w <= max_available_width {
                end_idx += 1;
                current_width += next_w;
                expanded = true;
            }
        }

        if start_idx > 0 {
            let prev_w = crate::ui::display_width(&tab_titles[start_idx - 1]) + 4;
            if current_width + prev_w <= max_available_width {
                start_idx -= 1;
                current_width += prev_w;
                expanded = true;
            }
        }

        if !expanded {
            break;
        }
    }

    (start_idx, end_idx)
}

fn ensure_tab_bar_cache(app: &mut App, area_width: u16) -> &TabBarCache {
    let sources: Vec<_> = app
        .workspace
        .tabs
        .iter()
        .map(|tab| tab_title_source(app, tab))
        .collect();
    let key = compute_tab_bar_key(app, area_width, &sources);
    let needs_update = app
        .workspace
        .tab_bar_cache
        .as_ref()
        .map(|c| c.key != key)
        .unwrap_or(true);
    if needs_update {
        let tab_titles: Vec<_> = app
            .workspace
            .tabs
            .iter()
            .zip(&sources)
            .enumerate()
            .map(|(i, (tab, source))| {
                format_tab_title(
                    source,
                    tab,
                    i,
                    app.workspace.tabs.len(),
                    app.user_data.config.ui.icons,
                )
            })
            .collect();
        let active_idx = app
            .workspace
            .active_tab_idx
            .min(tab_titles.len().saturating_sub(1));
        let palette = theme::Palette::from_config(&app.user_data.config.theme);
        let (new_line, visible_range) = theme::with_palette(palette, || {
            build_tab_bar_line(&tab_titles, active_idx, area_width)
        });
        app.workspace.tab_bar_cache = Some(TabBarCache {
            key,
            rendered_line: new_line,
            tab_titles,
            visible_range,
        });
    }
    app.workspace.tab_bar_cache.as_ref().unwrap()
}

pub fn get_tab_at_col(app: &mut App, area_width: u16, target_col: u16) -> Option<usize> {
    if app.workspace.tabs.is_empty() {
        return None;
    }

    let cache = ensure_tab_bar_cache(app, area_width);
    let (start_idx, end_idx) = cache.visible_range;
    let tab_titles = &cache.tab_titles;
    let total_tabs = tab_titles.len();
    let mut col: u16 = 1;
    if start_idx > 0 {
        if target_col >= col && target_col < col + 2 {
            return Some(start_idx - 1);
        }
        col += 2;
    }

    for (i, title) in tab_titles
        .iter()
        .enumerate()
        .take(end_idx + 1)
        .skip(start_idx)
    {
        let tab_width = (crate::ui::display_width(title) + 2) as u16;
        if target_col >= col && target_col < col + tab_width {
            return Some(i);
        }
        col += tab_width + 2;
    }

    if end_idx + 1 < total_tabs && target_col >= col && target_col < col + 2 {
        return Some(end_idx + 1);
    }

    None
}

pub fn render(f: &mut Frame, app: &mut App, area: Rect) {
    if app.workspace.tabs.is_empty() {
        return;
    }

    let cache = ensure_tab_bar_cache(app, area.width);
    let line = Line::from(
        cache
            .rendered_line
            .spans
            .iter()
            .map(|span| Span::styled(span.content.as_ref(), span.style))
            .collect::<Vec<_>>(),
    );
    let tab_bar_paragraph = Paragraph::new(line);
    f.render_widget(tab_bar_paragraph, area);
}
