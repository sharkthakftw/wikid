use ratatui::{style::Style, text::Span};

pub fn clamp_to_char_boundary(s: &str, mut idx: usize) -> usize {
    if idx >= s.len() {
        return s.len();
    }
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

fn sub_span<'a>(span: &Span<'a>, start: usize, end: usize, style: Style) -> Span<'a> {
    match &span.content {
        std::borrow::Cow::Borrowed(s) => Span::styled(&s[start..end], style),
        std::borrow::Cow::Owned(s) => Span::styled(s[start..end].to_string(), style),
    }
}

pub(super) fn char_to_byte_offset(spans: &[Span<'_>], char_pos: usize) -> usize {
    let mut current_char = 0;
    let mut current_byte = 0;
    for span in spans {
        for (b_idx, _) in span.content.char_indices() {
            if current_char == char_pos {
                return current_byte + b_idx;
            }
            current_char += 1;
        }
        current_byte += span.content.len();
    }
    current_byte
}

pub(super) fn apply_span_highlights<'a>(
    spans: &[Span<'a>],
    intervals: &[(usize, usize, Style)],
) -> Vec<Span<'a>> {
    if intervals.is_empty() {
        return spans.to_vec();
    }

    let mut new_spans = Vec::with_capacity(spans.len() + intervals.len() * 2);
    let mut global_offset = 0;
    let mut interval_idx = 0;

    for span in spans {
        let text = span.content.as_ref();
        let span_len = text.len();
        let span_start = global_offset;
        let span_end = span_start + span_len;

        let mut text_cursor = 0;

        while interval_idx < intervals.len() && intervals[interval_idx].1 <= span_start {
            interval_idx += 1;
        }
        let mut current_interval = interval_idx;
        while current_interval < intervals.len() && intervals[current_interval].0 < span_end {
            let (m_start, m_end, highlight_style) = intervals[current_interval];

            let raw_rel_start = m_start.saturating_sub(span_start).max(text_cursor);
            let raw_rel_end = (m_end.saturating_sub(span_start)).min(span_len);

            let rel_match_start = clamp_to_char_boundary(text, raw_rel_start);
            let rel_match_end = clamp_to_char_boundary(text, raw_rel_end);
            text_cursor = clamp_to_char_boundary(text, text_cursor);

            if rel_match_start > text_cursor && rel_match_start <= span_len {
                new_spans.push(sub_span(span, text_cursor, rel_match_start, span.style));
                text_cursor = rel_match_start;
            }

            if rel_match_end > text_cursor && rel_match_end <= span_len {
                new_spans.push(sub_span(span, text_cursor, rel_match_end, highlight_style));
                text_cursor = rel_match_end;
            }
            if m_end <= span_end {
                interval_idx = current_interval + 1;
            }
            current_interval += 1;
        }

        if text_cursor < span_len {
            new_spans.push(sub_span(span, text_cursor, span_len, span.style));
        }

        global_offset = span_end;
    }

    new_spans
}
