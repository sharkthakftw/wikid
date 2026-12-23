use super::highlighting::{apply_span_highlights, char_to_byte_offset};
use crate::{
    app::{App, Pane},
    theme,
};
use ratatui::{
    style::{Modifier, Style, Stylize},
    text::{Line, Span},
};
use std::{ops::Range, path::PathBuf};

pub(super) fn build_lines<'a>(
    app: &'a App,
    pane: &'a Pane,
    view: Range<usize>,
    image_range: Range<usize>,
    image_paths: &[Option<PathBuf>],
) -> Vec<Line<'a>> {
    let crate::app::PaneContent::ArticleText { parsed_doc, .. } = &pane.content else {
        return Vec::new();
    };
    let view_start = view.start;
    let view_end = view.end;
    let view_len = view.len();
    let resolved_proto =
        crate::graphics::resolve_protocol(app.user_data.config.reader.image_protocol);
    let (has_underline, first_link_idx) = if app.user_data.config.reader.underline_links {
        let first_idx = parsed_doc.first_link_ending_at_or_after(view_start);
        let has = parsed_doc.links[first_idx..]
            .iter()
            .take_while(|link| {
                link.span_indices
                    .first()
                    .is_some_and(|&(first_line, _)| first_line < view_end)
            })
            .any(|link| {
                !link.is_citation()
                    && link
                        .span_indices
                        .last()
                        .is_some_and(|&(last_line, _)| last_line >= view_start)
            });
        (has, first_idx)
    } else {
        (false, 0)
    };

    let selected_link = pane
        .selected_link_idx
        .and_then(|idx| parsed_doc.links.get(idx));

    let matches = &pane.search.matches;
    let mut match_ptr = if matches.is_empty() || pane.search.query.trim().is_empty() {
        matches.len()
    } else {
        matches.partition_point(|m| m.line_idx < view_start)
    };
    let has_search_matches = matches
        .get(match_ptr)
        .is_some_and(|m| m.line_idx < view_end);

    let first_highlight = pane.highlights.partition_point(|h| h.line_idx < view_start);
    let mut highlights = pane.highlights[first_highlight..].iter().peekable();

    let mut rendered_lines: Vec<Line<'_>> = Vec::with_capacity(view_len);

    let mut link_ptr = first_link_idx;
    let selected_match = pane
        .search
        .selected_match_idx
        .and_then(|idx| matches.get(idx));

    let visible_images = &parsed_doc.images[image_range];
    let mut remaining_images = visible_images.iter().zip(image_paths).peekable();
    for (local_idx, orig_line) in parsed_doc.lines[view_start..view_end].iter().enumerate() {
        let line_idx = view_start + local_idx;
        let mut line_highlights = Vec::new();
        while let Some(highlight) = highlights.next_if(|h| h.line_idx == line_idx) {
            line_highlights.push(highlight);
        }

        let mut image_override = None;
        while let Some(&(img, path)) = remaining_images.peek() {
            if line_idx < img.line_idx {
                break;
            }
            if line_idx >= img.line_idx + img.height_lines {
                remaining_images.next();
                continue;
            }
            if resolved_proto.is_halfblocks() {
                let rel_row = line_idx - img.line_idx;
                let cols = img.width_cols;
                let rows = img.height_lines;
                if let Some(hb_lines) = pane.get_halfblock(
                    &img.url,
                    cols,
                    rows,
                    app.user_data.config.reader.halfblock_filter,
                ) && let Some(hb_line) = hb_lines.get(rel_row)
                {
                    image_override = Some(hb_line.clone());
                }
            } else if resolved_proto.is_kitty() && path.is_some() {
                image_override = Some(Line::from(""));
            }
            break;
        }

        if let Some(line) = image_override {
            rendered_lines.push(line);
            continue;
        }

        let needs_underline = has_underline && link_ptr < parsed_doc.links.len();
        let needs_selected_link = selected_link
            .is_some_and(|l| l.span_indices.iter().any(|(l_idx, _)| *l_idx == line_idx));
        let needs_search = has_search_matches
            && matches
                .get(match_ptr)
                .is_some_and(|m| m.line_idx == line_idx);
        let needs_selection = pane
            .selection
            .text_selection
            .as_ref()
            .is_some_and(|s| s.contains_line(line_idx));

        if !needs_underline
            && !needs_selected_link
            && !needs_search
            && !needs_selection
            && line_highlights.is_empty()
        {
            let mut line = Line::from(
                orig_line
                    .spans
                    .iter()
                    .map(|span| Span::styled(span.content.as_ref(), span.style))
                    .collect::<Vec<_>>(),
            );
            line.alignment = orig_line.alignment;
            rendered_lines.push(line);
            continue;
        }

        let mut spans: Vec<Span<'_>> = orig_line
            .spans
            .iter()
            .map(|s| Span::styled(s.content.as_ref(), s.style))
            .collect();

        if has_underline {
            let mut curr_ptr = link_ptr;
            while curr_ptr < parsed_doc.links.len() {
                let link = &parsed_doc.links[curr_ptr];
                let Some(&(first_line, _)) = link.span_indices.first() else {
                    curr_ptr += 1;
                    continue;
                };
                let last_line = link
                    .span_indices
                    .last()
                    .map(|&(l, _)| l)
                    .unwrap_or(first_line);
                if first_line > line_idx {
                    break;
                }
                if last_line < line_idx {
                    curr_ptr += 1;
                    link_ptr = curr_ptr;
                    continue;
                }
                if !link.is_citation() {
                    for &(l_idx, span_idx) in &link.span_indices {
                        if l_idx == line_idx
                            && let Some(span) = spans.get_mut(span_idx)
                        {
                            span.style = span.style.add_modifier(Modifier::UNDERLINED);
                        }
                    }
                }
                if last_line == line_idx {
                    curr_ptr += 1;
                    link_ptr = curr_ptr;
                } else {
                    curr_ptr += 1;
                }
            }
        }

        if let Some(link) = selected_link {
            for &(l_idx, span_idx) in &link.span_indices {
                if l_idx == line_idx
                    && let Some(span) = spans.get_mut(span_idx)
                {
                    span.style = Style::default()
                        .fg(theme::current().violet)
                        .bold()
                        .add_modifier(Modifier::UNDERLINED);
                }
            }
        }

        if !line_highlights.is_empty() {
            let mut intervals = Vec::new();
            let mut span_start = 0;
            for span in &spans {
                let span_end = span_start + span.content.len();
                let style = span
                    .style
                    .bg(app
                        .user_data
                        .config
                        .reader
                        .highlight_color
                        .resolve(&theme::current()))
                    .fg(theme::current().bg);
                for highlight in &line_highlights {
                    let start = highlight.start_byte.max(span_start);
                    let end = highlight.end_byte.min(span_end);
                    if start < end {
                        intervals.push((start, end, style));
                    }
                }
                span_start = span_end;
            }
            spans = apply_span_highlights(&spans, &intervals);
        }

        if has_search_matches {
            let mut line_matches = Vec::new();
            while let Some(m) = matches.get(match_ptr)
                && m.line_idx == line_idx
            {
                let is_active = selected_match.is_some_and(|sm| {
                    sm.line_idx == m.line_idx && sm.start_byte_offset == m.start_byte_offset
                });
                let bg_color = if is_active {
                    theme::current().yellow
                } else {
                    theme::current().beige
                };
                let match_style = Style::default().bg(bg_color).fg(theme::current().bg).bold();
                line_matches.push((m.start_byte_offset, m.end_byte_offset, match_style));
                match_ptr += 1;
            }

            if !line_matches.is_empty() {
                spans = apply_span_highlights(&spans, &line_matches);
            }
        }

        if let Some(selection) = &pane.selection.text_selection
            && selection.contains_line(line_idx)
        {
            let (start, end) = selection.normalized();
            let line_len: usize = spans.iter().map(|s| s.content.chars().count()).sum();
            let from = if line_idx == start.0 {
                start.1.min(line_len)
            } else {
                0
            };
            let to = if line_idx == end.0 {
                end.1.min(line_len)
            } else {
                line_len
            };
            if from < to {
                let byte_from = char_to_byte_offset(&spans, from);
                let byte_to = char_to_byte_offset(&spans, to);
                let sel_style = Style::default()
                    .bg(theme::current().pink)
                    .fg(theme::current().bg)
                    .bold();
                spans = apply_span_highlights(&spans, &[(byte_from, byte_to, sel_style)]);
            }
        }

        let mut line = Line::from(spans);
        line.alignment = orig_line.alignment;
        rendered_lines.push(line);
    }

    rendered_lines
}
