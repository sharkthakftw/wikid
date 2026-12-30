use crate::{app::App, theme};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph},
};

pub fn render(f: &mut Frame, app: &App, size: Rect) {
    let Some(state) = &app.modals.dictionary else {
        return;
    };
    let width = popup_width(size);
    let groups = state
        .result
        .as_ref()
        .and_then(|r| r.as_ref().ok())
        .and_then(|r| r.languages.get("en"));
    let has_definitions =
        groups.is_some_and(|groups| groups.iter().any(|group| !group.definitions.is_empty()));
    let lines: Vec<Line> = dictionary_lines(state, width)
        .into_iter()
        .map(|text| {
            let line = Line::from(text);
            if matches!(&state.result, Some(Err(_))) {
                line.style(Style::default().fg(theme::current().red))
            } else if state.result.is_none() {
                line.style(Style::default().fg(theme::current().grey).italic())
            } else if !has_definitions {
                line.style(Style::default().fg(theme::current().grey))
            } else {
                line
            }
        })
        .collect();
    let body_h = lines.len().clamp(1, 8) as u16;
    let height = body_h + 2;
    let area = popup_area(size, state.anchor, height);
    f.render_widget(Clear, area);
    let block = Block::bordered()
        .border_type(theme::border_type(app.user_data.config.ui.rounded_borders))
        .border_style(Style::default().fg(theme::current().teal))
        .style(
            Style::default()
                .fg(theme::current().fg)
                .bg(theme::current().bg),
        )
        .title(Span::styled(
            format!(" {} ", state.word),
            Style::default().fg(theme::current().teal).bold(),
        ));
    f.render_widget(
        Paragraph::new(lines.into_iter().take(body_h as usize).collect::<Vec<_>>()).block(block),
        area,
    );
}

fn popup_width(size: Rect) -> u16 {
    size.width.saturating_sub(4).clamp(34, 68).min(size.width)
}

pub(crate) fn popup_area(size: Rect, anchor: (u16, u16), height: u16) -> Rect {
    let width = popup_width(size);
    let height = height.min(size.height);
    let max_x = size.width.saturating_sub(width).saturating_sub(1);
    let min_x = u16::from(max_x > 0);
    let x = if anchor.0 == 0 {
        size.width.saturating_sub(width) / 2
    } else {
        anchor.0.saturating_sub(2).clamp(min_x, max_x)
    };
    let max_y = size.height.saturating_sub(height);
    let min_y = u16::from(max_y > 0);
    let y = if anchor.1 == 0 {
        max_y / 2
    } else if anchor.1.saturating_add(height) < size.height {
        anchor.1.saturating_add(1).min(max_y)
    } else {
        anchor.1.saturating_sub(height).clamp(min_y, max_y)
    };
    Rect::new(x, y, width, height)
}

pub(crate) fn dictionary_lines(
    state: &crate::app::dictionary::DictionaryState,
    width: u16,
) -> Vec<String> {
    let groups = state
        .result
        .as_ref()
        .and_then(|result| result.as_ref().ok())
        .and_then(|result| result.languages.get("en"));
    let mut lines = Vec::new();
    if let Some(Err(error)) = &state.result {
        lines.push(error.to_string());
    } else if state.result.is_none() {
        lines.push("loading definition…".to_string());
    } else if let Some(groups) = groups {
        'groups: for group in groups {
            for (i, definition) in group.definitions.iter().enumerate() {
                for line in crate::ui::wrap_text(
                    &format!("{}. {}", i + 1, definition.text()),
                    width.saturating_sub(4) as usize,
                ) {
                    lines.push(line);
                    if lines.len() == 8 {
                        break 'groups;
                    }
                }
            }
        }
    }
    if lines.is_empty() {
        lines.push("no English definition available".to_string());
    }
    lines
}

pub(crate) fn mouse_area(state: &crate::app::dictionary::DictionaryState, size: Rect) -> Rect {
    let width = popup_width(size);
    let height = dictionary_lines(state, width).len().clamp(1, 8) as u16 + 2;
    popup_area(size, state.anchor, height)
}
