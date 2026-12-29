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
    let mut lines = Vec::new();
    if let Some(Err(error)) = &state.result {
        lines.push(Line::from(error.to_string()).style(Style::default().fg(theme::current().red)));
    } else if state.result.is_none() {
        lines.push(
            Line::from("loading definition…")
                .style(Style::default().fg(theme::current().grey).italic()),
        );
    } else if let Some(groups) = groups {
        'groups: for group in groups {
            for (i, definition) in group.definitions.iter().enumerate() {
                for line in crate::ui::wrap_text(
                    &format!("{}. {}", i + 1, definition.text()),
                    width.saturating_sub(4) as usize,
                )
                .into_iter()
                .take(8 - lines.len())
                {
                    lines.push(Line::from(line));
                }
                if lines.len() == 8 {
                    break 'groups;
                }
            }
        }
    }
    if lines.is_empty() {
        lines.push(
            Line::from("no English definition available")
                .style(Style::default().fg(theme::current().grey)),
        );
    }
    let body_h = lines.len().min(8) as u16;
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
    size.width.saturating_sub(4).clamp(34, 68)
}

pub(crate) fn popup_area(size: Rect, anchor: (u16, u16), height: u16) -> Rect {
    let width = popup_width(size);
    let x = if anchor.0 == 0 {
        (size.width.saturating_sub(width)) / 2
    } else {
        anchor
            .0
            .saturating_sub(2)
            .min(size.width.saturating_sub(width + 1))
            .max(1)
    };
    let y = if anchor.1 == 0 {
        (size.height.saturating_sub(height)) / 2
    } else if anchor.1 + height < size.height {
        anchor.1 + 1
    } else {
        anchor.1.saturating_sub(height).max(1)
    };
    Rect::new(x, y, width, height)

}

pub(crate) fn mouse_area(state: &crate::app::dictionary::DictionaryState, size: Rect) -> Rect {
    let height = state.result.as_ref()
        .and_then(|result| result.as_ref().ok())
        .and_then(|result| result.languages.get("en"))
        .map(|groups| groups.iter().map(|group| group.definitions.len()).sum::<usize>().clamp(1, 8) as u16 + 2)
        .unwrap_or(4);
    popup_area(size, state.anchor, height)
}
