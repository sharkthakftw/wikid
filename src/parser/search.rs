use super::ParsedDocument;

#[derive(Debug, Clone)]
pub(crate) struct SearchLine {
    pub lowercase: String,
    pub start_offsets: Vec<usize>,
    pub end_offsets: Vec<usize>,
}

impl ParsedDocument {
    pub(crate) fn ensure_search_cache(&mut self) {
        if self.search_cache.is_some() {
            return;
        }
        self.search_cache = Some(
            self.lines
                .iter()
                .map(|line| {
                    let capacity = line.spans.iter().map(|span| span.content.len()).sum();
                    let mut text = String::with_capacity(capacity);
                    for span in &line.spans {
                        text.push_str(span.content.as_ref());
                    }
                    let (start_offsets, end_offsets) = lowercase_original_offsets(&text);
                    SearchLine {
                        lowercase: text.to_lowercase(),
                        start_offsets,
                        end_offsets,
                    }
                })
                .collect(),
        );
    }
}

fn lowercase_original_offsets(text: &str) -> (Vec<usize>, Vec<usize>) {
    let mut start_offsets = Vec::with_capacity(text.len() + 1);
    let mut end_offsets = Vec::with_capacity(text.len() + 1);
    start_offsets.push(0);
    end_offsets.push(0);
    for (original_start, character) in text.char_indices() {
        let original_end = original_start + character.len_utf8();
        let lowercase_len = character.to_lowercase().map(char::len_utf8).sum::<usize>();
        for lower_offset in 1..=lowercase_len {
            if lower_offset == lowercase_len {
                start_offsets.push(original_end);
                end_offsets.push(original_end);
            } else {
                start_offsets.push(original_start);
                end_offsets.push(original_end);
            }
        }
    }
    (start_offsets, end_offsets)
}
