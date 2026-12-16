use super::SpanStyle;
use crate::theme;
use ratatui::{
    style::{Style, Stylize},
    text::Span,
};

pub(super) fn link_style(active: bool, underline_links: bool) -> Style {
    if active {
        Style::default().fg(theme::VIOLET).bold().underlined()
    } else if underline_links {
        Style::default().fg(theme::BLUE).underlined()
    } else {
        Style::default().fg(theme::BLUE)
    }
}

pub(super) fn story_spans(
    words: &[(String, SpanStyle)],
    selected: bool,
    active_link_idx: usize,
    underline_links: bool,
) -> impl Iterator<Item = Span<'static>> {
    words.iter().map(move |(text, style)| {
        let style = match style {
            SpanStyle::Normal if !selected => Style::default().fg(theme::FG),
            SpanStyle::Normal | SpanStyle::Bold => Style::default().fg(theme::FG).bold(),
            SpanStyle::Italic => Style::default().fg(theme::GREY).italic(),
            SpanStyle::Link { link_idx, .. } => {
                link_style(selected && *link_idx == active_link_idx, underline_links)
            }
            SpanStyle::BoldLink { link_idx, .. } => {
                link_style(selected && *link_idx == active_link_idx, underline_links).bold()
            }
        };
        Span::styled(text.clone(), style)
    })
}
