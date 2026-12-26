use crate::app::{App, InputMode, PaneContent};
use crate::theme;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;

use super::audio::build_audio_progress_bar;
use super::history::build_history_trail;

pub fn get_mode_badge(app: &App) -> (&'static str, Color) {
    if app.user_data.feed.active {
        (" FEED ", theme::current().pink)
    } else if app.workspace.pending_mark == Some(crate::app::PendingMark::Jump) {
        (" MARKS ", theme::current().yellow)
    } else {
        match app.input_mode {
            InputMode::Normal => (" NORMAL ", theme::current().lime),
            InputMode::Search => (" SEARCH ", theme::current().beige),
            InputMode::LocalSearch => (" FIND ", theme::current().yellow),
            InputMode::CategoryOnboarding => (" SETUP ", theme::current().violet),
            InputMode::SaveToList
            | InputMode::SavedListsViewer
            | InputMode::CreateNewList
            | InputMode::RenameList => (" LISTS ", theme::current().violet),
            InputMode::Settings => (" CONFIG ", theme::current().orange),
            InputMode::Help => (" HELP ", theme::current().grey),
            InputMode::Confirm => (" PROMPT ", theme::current().red),
            InputMode::Categories => (" CATEGORIES ", theme::current().teal),
            InputMode::Highlights => (" HIGHLIGHTS ", theme::current().lime),
            InputMode::Visual => (" VISUAL ", theme::current().violet),
            InputMode::DailyFeedModal => (" DAILY ", theme::current().teal),
            InputMode::Dictionary => (" DEFINE ", theme::current().teal),
            InputMode::CommandPalette => (" COMMAND ", theme::current().yellow),
            InputMode::QrModal => (" QR CODE ", theme::current().pink),
            InputMode::ImageModal => (" IMAGE ", theme::current().pink),
            InputMode::LinkPeek => (" PEEK ", theme::current().pink),
            InputMode::SleepTimerPrompt => (" SLEEP ", theme::current().violet),
        }
    }
}

pub fn get_center_spans(
    app: &App,
    active_pane: &crate::app::Pane,
    available_width: usize,
) -> Vec<Span<'static>> {
    match app.input_mode {
        InputMode::Search => vec![Span::styled(
            "type query · enter search · esc cancel",
            Style::default()
                .fg(theme::current().beige)
                .add_modifier(Modifier::BOLD),
        )],
        InputMode::LocalSearch => {
            let matches_info = if active_pane.search.matches.is_empty() {
                "no matches".to_string()
            } else {
                format!(
                    "match {}/{}",
                    active_pane.search.selected_match_idx.unwrap_or(0) + 1,
                    active_pane.search.matches.len()
                )
            };
            vec![Span::styled(
                format!(
                    "/: {}_ · {} · n next · N prev · esc exit",
                    active_pane.search.query, matches_info
                ),
                Style::default()
                    .fg(theme::current().yellow)
                    .add_modifier(Modifier::BOLD),
            )]
        }
        InputMode::CategoryOnboarding => vec![Span::styled(
            "j/k navigate · space toggle · enter start feed",
            Style::default()
                .fg(theme::current().violet)
                .add_modifier(Modifier::BOLD),
        )],
        InputMode::Help => vec![Span::styled(
            "esc/q/? close",
            Style::default()
                .fg(theme::current().pink)
                .add_modifier(Modifier::BOLD),
        )],
        InputMode::SaveToList => vec![Span::styled(
            "j/k navigate · space toggle · c new list · esc done",
            Style::default()
                .fg(theme::current().violet)
                .add_modifier(Modifier::BOLD),
        )],
        InputMode::CreateNewList | InputMode::RenameList | InputMode::SleepTimerPrompt => {
            vec![Span::styled(
                "enter confirm · esc cancel",
                Style::default()
                    .fg(theme::current().violet)
                    .add_modifier(Modifier::BOLD),
            )]
        }
        InputMode::SavedListsViewer => vec![Span::styled(
            "h/l pane · j/k navigate · enter open · y copy · n new · r rename · d delete · esc close",
            Style::default()
                .fg(theme::current().violet)
                .add_modifier(Modifier::BOLD),
        )],
        InputMode::Confirm => vec![Span::styled(
            "y/enter confirm · n/esc cancel",
            Style::default()
                .fg(theme::current().red)
                .add_modifier(Modifier::BOLD),
        )],
        InputMode::Settings => vec![Span::styled(
            "j/k navigate · space/enter toggle · h/l adjust · r reset · esc close",
            Style::default()
                .fg(theme::current().orange)
                .add_modifier(Modifier::BOLD),
        )],
        InputMode::Categories => vec![Span::styled(
            "j/k navigate · enter open category · y copy URL · esc close",
            Style::default()
                .fg(theme::current().teal)
                .add_modifier(Modifier::BOLD),
        )],
        InputMode::Highlights => vec![Span::styled(
            "h/l pane · j/k navigate · enter jump · o article · t tab · y copy · Y URL · d delete · u undo · esc close",
            Style::default()
                .fg(theme::current().lime)
                .add_modifier(Modifier::BOLD),
        )],
        InputMode::Visual => {
            let pane = app.active_pane();
            let count = if let PaneContent::ArticleText { parsed_doc, .. } = &pane.content
                && let Some(selection) = &pane.selection.text_selection
            {
                crate::mouse::selection::extract_selected_text(parsed_doc, selection)
                    .chars()
                    .count()
            } else {
                0
            };
            if app.active_pane().selection.selection_anchor.is_some() {
                vec![Span::styled(
                    format!(
                        "{} selected · space clear selection · enter highlight · y copy · esc cancel",
                        count
                    ),
                    Style::default()
                        .fg(theme::current().violet)
                        .add_modifier(Modifier::BOLD),
                )]
            } else {
                vec![Span::styled(
                    "move · space start selection · d define · enter highlight word · y copy · esc cancel",
                    Style::default()
                        .fg(theme::current().violet)
                        .add_modifier(Modifier::BOLD),
                )]
            }
        }
        InputMode::DailyFeedModal => {
            if let Some(modal) = &app.modals.daily_feed_modal {
                if modal.kind == crate::ui::modals::DailyFeedKind::OnThisDay {
                    vec![Span::styled(
                        "1-4 category · j/k navigate · tab links · enter read · esc close",
                        Style::default()
                            .fg(theme::current().blue)
                            .add_modifier(Modifier::BOLD),
                    )]
                } else if modal.kind == crate::ui::modals::DailyFeedKind::News {
                    vec![Span::styled(
                        "j/k navigate · tab links · enter read · esc close",
                        Style::default()
                            .fg(theme::current().blue)
                            .add_modifier(Modifier::BOLD),
                    )]
                } else {
                    vec![Span::styled(
                        "j/k navigate · enter read · esc close",
                        Style::default()
                            .fg(theme::current().blue)
                            .add_modifier(Modifier::BOLD),
                    )]
                }
            } else {
                vec![Span::styled(
                    "j/k navigate · enter read · esc close",
                    Style::default()
                        .fg(theme::current().blue)
                        .add_modifier(Modifier::BOLD),
                )]
            }
        }
        InputMode::Dictionary => vec![Span::styled(
            "y copy URL · esc close",
            Style::default().fg(theme::current().teal),
        )],
        InputMode::CommandPalette => vec![Span::styled(
            "type to search · up/down navigate · enter run · esc close",
            Style::default()
                .fg(theme::current().yellow)
                .add_modifier(Modifier::BOLD),
        )],
        InputMode::QrModal => vec![Span::styled(
            "esc/q close · y copy link",
            Style::default()
                .fg(theme::current().pink)
                .add_modifier(Modifier::BOLD),
        )],
        InputMode::ImageModal => vec![Span::styled(
            "esc/q close · y copy url",
            Style::default()
                .fg(theme::current().pink)
                .add_modifier(Modifier::BOLD),
        )],
        InputMode::LinkPeek => vec![Span::styled(
            "enter open · esc/p close",
            Style::default()
                .fg(theme::current().pink)
                .add_modifier(Modifier::BOLD),
        )],
        InputMode::Normal => {
            if app.workspace.pending_mark == Some(crate::app::PendingMark::Jump) {
                vec![Span::styled(
                    "j/k navigate · enter/a-z jump · d delete · esc close",
                    Style::default()
                        .fg(theme::current().yellow)
                        .add_modifier(Modifier::BOLD),
                )]
            } else if app.audio_player.is_active() {
                build_audio_progress_bar(app, available_width)
            } else if app.user_data.feed.active {
                vec![Span::styled(
                    "j/k browse · l like · y copy URL · enter read · t tab · r reset · esc exit",
                    Style::default().fg(theme::current().grey),
                )]
            } else if active_pane.show_toc || active_pane.toc_focused {
                vec![Span::styled(
                    "j/k navigate contents · enter jump · esc/o close",
                    Style::default()
                        .fg(theme::current().lime)
                        .add_modifier(Modifier::BOLD),
                )]
            } else if let Some(link) = active_pane.focused_link().filter(|l| l.is_external()) {
                vec![Span::styled(
                    format!("↗ external {} · enter/y copy URL", link.title),
                    Style::default()
                        .fg(theme::current().teal)
                        .add_modifier(Modifier::BOLD),
                )]
            } else if matches!(active_pane.content, PaneContent::ArticleText { .. })
                && active_pane
                    .history_trail_started_at
                    .is_some_and(|started| started.elapsed() < std::time::Duration::from_secs(2))
            {
                build_history_trail(active_pane, available_width)
            } else if matches!(active_pane.content, PaneContent::Empty) {
                if let Some(tag) = &app.available_update {
                    vec![Span::styled(
                        format!(
                            "update available: {} (current: v{}) · run cargo install wikid",
                            tag,
                            env!("CARGO_PKG_VERSION")
                        ),
                        Style::default()
                            .fg(theme::current().yellow)
                            .add_modifier(Modifier::BOLD),
                    )]
                } else {
                    vec![Span::styled(
                        "ctrl-s search · F feed · , settings · ? help · q quit",
                        Style::default().fg(theme::current().grey),
                    )]
                }
            } else {
                let has_spoken =
                    if let PaneContent::ArticleText { parsed_doc, .. } = &active_pane.content {
                        parsed_doc.spoken_audio.is_some()
                    } else {
                        false
                    };
                if has_spoken {
                    vec![Span::styled(
                        "ctrl-s search · a listen · r random · F feed · , settings · ? help",
                        Style::default().fg(theme::current().grey),
                    )]
                } else {
                    vec![Span::styled(
                        "ctrl-s search · r random · F feed · , settings · ? help · q quit",
                        Style::default().fg(theme::current().grey),
                    )]
                }
            }
        }
    }
}
