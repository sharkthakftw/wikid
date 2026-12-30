use super::{Highlight, HighlightsStore};

impl Highlight {
    pub fn markdown_quote(&self) -> String {
        format!("> {}", self.text)
    }
}

impl HighlightsStore {
    pub fn to_markdown(&self, title: &str) -> String {
        let mut out = format!("# {}\n\n<{}>\n", title, crate::api::article_url(title));
        for highlight in self.get(title) {
            out.push('\n');
            out.push_str(&highlight.markdown_quote());
            out.push('\n');
        }
        out
    }
}

