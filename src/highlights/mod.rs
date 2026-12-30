mod export;
mod index;
mod operations;
mod store;

pub use index::{find_highlight_line, resolve_highlights};
pub use store::HighlightsStore;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Highlight {
    pub text: String,
    pub before: String,
    pub offset: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HighlightRange {
    pub line_idx: usize,
    pub start_byte: usize,
    pub end_byte: usize,
    pub is_start: bool,
}

pub enum HighlightChange {
    Added,
    Removed(Highlight),
    Unchanged,
}

