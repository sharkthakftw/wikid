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

pub fn compute_confirm_modal_area(size: Rect) -> Rect {
    let width = 58.min(size.width.saturating_sub(2));
    let height = 9.min(size.height.saturating_sub(2));
    let x = (size.width.saturating_sub(width)) / 2;
    let y = (size.height.saturating_sub(height)) / 2;
    Rect {
        x,
        y,
        width,
        height,
    }
}

pub fn get_confirm_button_at(app: &App, area: Rect, col: u16, row: u16) -> Option<char> {
    let btn_row = area.y + 5;
    if row != btn_row {
        return None;
    }
    let action_str = match &app.modals.confirm_action {
        Some(crate::app::ConfirmAction::DeleteList { .. }) => "delete",
        Some(crate::app::ConfirmAction::DeleteArticle { .. }) => "delete",
        Some(crate::app::ConfirmAction::DeleteHighlights { .. }) => "delete",
        Some(crate::app::ConfirmAction::ResetFeed) => "reset",
        Some(crate::app::ConfirmAction::Quit) => "quit",
        None => return None,
    };
    let yes_str = format!("[y] {}", action_str);
    let no_str = "[esc] cancel";
    let gap = "          ";
    let total_width = crate::ui::display_width(&yes_str)
        + crate::ui::display_width(gap)
        + crate::ui::display_width(no_str);
    let inner_width = (area.width.saturating_sub(2)) as usize;
    let start_x = area.x + 1 + (inner_width.saturating_sub(total_width) / 2) as u16;
    let yes_end_x = start_x + crate::ui::display_width(&yes_str) as u16;
    let no_start_x = yes_end_x + crate::ui::display_width(gap) as u16;
    let no_end_x = no_start_x + crate::ui::display_width(no_str) as u16;

    if col >= start_x && col < yes_end_x {
        Some('y')
    } else if col >= no_start_x && col < no_end_x {
        Some('n')
    } else {
        None
    }
}

fn build_confirm_lines(
    prompt: &str,
    detail_lines: Vec<Line<'static>>,
    action_verb: &str,
) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    if detail_lines.len() <= 1 {
        lines.push(Line::from(""));
    }
    lines.push(Line::from(vec![Span::styled(
        prompt.to_string(),
        Style::default().fg(theme::current().fg).bold(),
    )]));
    lines.extend(detail_lines);
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("[y] ", Style::default().fg(theme::current().red).bold()),
        Span::styled(
            format!("{}          ", action_verb),
            Style::default().fg(theme::current().fg),
        ),
        Span::styled("[esc] ", Style::default().fg(theme::current().grey).bold()),
        Span::styled("cancel", Style::default().fg(theme::current().fg)),
    ]));
    lines
}

pub fn render_confirm_modal(f: &mut Frame, app: &App, size: Rect) {
    let modal_title = match &app.modals.confirm_action {
        Some(crate::app::ConfirmAction::ResetFeed) => "confirm feed reset",
        Some(crate::app::ConfirmAction::Quit) => "confirm quit",
        _ => "confirm deletion",
    };

    let icon = if app.user_data.config.ui.icons {
        "󰅚"
    } else {
        ""
    };
    let area = compute_confirm_modal_area(size);
    let block = render_modal_frame_at(
        f,
        area,
        icon,
        modal_title,
        theme::current().red,
        app.user_data.config.ui.rounded_borders,
    );

    let inner_width = (area.width.saturating_sub(2)) as usize;
    let truncate_title = |title: &str| -> String {
        let max_len = inner_width.saturating_sub(15).max(10);
        if crate::ui::display_width(title) > max_len {
            format!("{}…", crate::ui::truncate_prefix_to_width(title, max_len))
        } else {
            title.to_string()
        }
    };

    let lines = match &app.modals.confirm_action {
        Some(crate::app::ConfirmAction::DeleteList { title, .. }) => build_confirm_lines(
            "are you sure you want to delete:",
            vec![Line::from(vec![
                Span::styled("custom list: ", Style::default().fg(theme::current().grey)),
                Span::styled(
                    truncate_title(title),
                    Style::default().fg(theme::current().yellow).bold(),
                ),
            ])],
            "delete",
        ),
        Some(crate::app::ConfirmAction::DeleteArticle { title, .. }) => build_confirm_lines(
            "are you sure you want to delete:",
            vec![Line::from(vec![
                Span::styled("article: ", Style::default().fg(theme::current().grey)),
                Span::styled(
                    truncate_title(title),
                    Style::default().fg(theme::current().yellow).bold(),
                ),
            ])],
            "delete",
        ),
        Some(crate::app::ConfirmAction::DeleteHighlights { title }) => build_confirm_lines(
            "are you sure you want to delete:",
            vec![Line::from(vec![
                Span::styled(
                    "all highlights in: ",
                    Style::default().fg(theme::current().grey),
                ),
                Span::styled(
                    truncate_title(title),
                    Style::default().fg(theme::current().yellow).bold(),
                ),
            ])],
            "delete",
        ),
        Some(crate::app::ConfirmAction::ResetFeed) => {
            let detail_text = "all category scores and preferences will be cleared";
            let detail_lines = if inner_width < crate::ui::display_width(detail_text) {
                crate::ui::pane_view::search::wrap_text(detail_text, inner_width)
                    .into_iter()
                    .map(|l| {
                        Line::from(Span::styled(l, Style::default().fg(theme::current().grey)))
                    })
                    .collect()
            } else {
                vec![Line::from(Span::styled(
                    detail_text,
                    Style::default().fg(theme::current().grey),
                ))]
            };
            build_confirm_lines(
                "are you sure you want to reset your feed?",
                detail_lines,
                "reset",
            )
        }
        Some(crate::app::ConfirmAction::Quit) => {
            let tab_count = app.workspace.tabs.len();
            let subtext = if tab_count > 1 {
                format!("you have {} open tabs", tab_count)
            } else {
                "exit wikid reader".to_string()
            };
            build_confirm_lines(
                "are you sure you want to quit wikid?",
                vec![Line::from(Span::styled(
                    subtext,
                    Style::default().fg(theme::current().grey),
                ))],
                "quit",
            )
        }
        None => Vec::new(),
    };

    let p = Paragraph::new(lines)
        .alignment(Alignment::Center)
        .block(block);
    f.render_widget(p, area);
}
