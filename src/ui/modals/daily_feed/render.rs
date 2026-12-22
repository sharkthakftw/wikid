use super::{
    DailyFeedKind, compute_daily_feed_modal_area, get_feed_entries, most_read, news, on_this_day,
    today_date_str,
};
use crate::app::App;
use crate::theme;
use crate::ui::modals::utils::render_modal_frame_at;
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::Paragraph,
};

pub fn render_daily_feed_modal(f: &mut Frame, app: &App, size: Rect) {
    let state = match &app.modals.daily_feed_modal {
        Some(s) => s,
        None => return,
    };

    let (icon, title_text) = match state.kind {
        DailyFeedKind::News => (
            if app.user_data.config.ui.icons {
                "󰋫"
            } else {
                ""
            },
            "in the news".to_string(),
        ),
        DailyFeedKind::OnThisDay => (
            if app.user_data.config.ui.icons {
                "󰃭"
            } else {
                ""
            },
            format!("on this day · {}", today_date_str()),
        ),
        DailyFeedKind::MostRead => (
            if app.user_data.config.ui.icons {
                "󰄬"
            } else {
                ""
            },
            "most read".to_string(),
        ),
    };
    let accent_color = theme::current().blue;

    let modal_area = compute_daily_feed_modal_area(size, state.kind);
    let modal_block = render_modal_frame_at(
        f,
        modal_area,
        icon,
        &title_text,
        accent_color,
        app.user_data.config.ui.rounded_borders,
    );

    let Some(feed) = app.daily_feed.as_ref() else {
        let vertical_offset = (modal_area.height.saturating_sub(2) / 2) as usize;
        let mut lines = Vec::new();
        for _ in 0..vertical_offset {
            lines.push(Line::from(""));
        }
        let spinner = if app.daily_feed_request.is_failed() {
            ""
        } else {
            crate::ui::current_spinner_frame()
        };
        lines.push(Line::from(vec![
            Span::styled(
                format!("{} ", spinner),
                Style::default().fg(theme::current().blue).bold(),
            ),
            Span::styled(
                if app.daily_feed_request.is_failed() {
                    "daily feed unavailable; reopen to retry"
                } else {
                    "fetching daily feed from Wikipedia..."
                },
                Style::default().fg(theme::current().beige).bold(),
            ),
        ]));
        let loading_p = Paragraph::new(lines)
            .block(modal_block)
            .alignment(Alignment::Center);
        f.render_widget(loading_p, modal_area);
        return;
    };

    let total = state.entry_count(feed);
    let selected_idx = state.cursor_idx.min(total.saturating_sub(1));

    match state.kind {
        DailyFeedKind::News => {
            news::render_news_modal(
                f,
                app,
                modal_area,
                modal_block,
                selected_idx,
                state.link_idx,
            );
        }
        DailyFeedKind::OnThisDay => {
            on_this_day::render_on_this_day_modal(
                f,
                app,
                modal_area,
                modal_block,
                selected_idx,
                state.link_idx,
                state.otd_tab,
            );
        }
        DailyFeedKind::MostRead => {
            let mut cache = state.cache.borrow_mut();
            let entries = cache
                .most_read_entries
                .get_or_insert_with(|| get_feed_entries(app, state.kind));
            most_read::render_most_read_modal(
                f,
                app,
                entries,
                modal_area,
                modal_block,
                selected_idx,
            );
        }
    }
}
