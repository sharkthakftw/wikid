use crate::api::SearchResultItem;
pub use crate::parser::ArticleRenderOptions;
use crate::parser::ParsedDocument;

use super::halfblock_cache::{HalfblockCache, HalfblockLines};

#[derive(Clone, Debug)]
pub enum PaneContent {
    Empty,
    SearchResults {
        query: String,
        items: Vec<SearchResultItem>,
    },
    ArticleText {
        title: String,
        raw_html: String,
        parsed_doc: Box<ParsedDocument>,
        last_render_options: ArticleRenderOptions,
    },
    Error(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocalMatch {
    pub line_idx: usize,
    pub span_idx: usize,
    pub start_byte_offset: usize,
    pub end_byte_offset: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextSelection {
    pub start: (usize, usize),
    pub end: (usize, usize),
}

impl TextSelection {
    pub fn normalized(&self) -> ((usize, usize), (usize, usize)) {
        if self.start <= self.end {
            (self.start, self.end)
        } else {
            (self.end, self.start)
        }
    }

    pub fn contains_line(&self, line_idx: usize) -> bool {
        let (start, end) = self.normalized();
        line_idx >= start.0 && line_idx <= end.0
    }
}

#[derive(Clone, Debug, Default)]
pub struct PaneSearchState {
    pub query: String,
    pub matches: Vec<LocalMatch>,
    pub selected_match_idx: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct PaneSelectionState {
    pub text_selection: Option<TextSelection>,
    pub is_mouse_selecting: bool,
    pub selection_anchor: Option<(usize, usize)>,
    pub visual_cursor: Option<(usize, usize)>,
    pub visual_selected_char_count: usize,
}

#[derive(Clone, Debug)]
pub struct Pane {
    pub id: usize,
    pub content: PaneContent,
    pub selected_idx: usize,
    pub scroll_offset: usize,
    pub viewport_width: usize,
    pub viewport_height: usize,
    pub selected_link_idx: Option<usize>,
    pub search: PaneSearchState,
    pub selection: PaneSelectionState,
    pub is_loading: bool,
    pub loading_title: Option<String>,
    pub show_toc: bool,
    pub selected_toc_idx: Option<usize>,
    pub toc_focused: bool,
    pub loaded_images: std::collections::HashMap<String, std::path::PathBuf>,
    pub(crate) halfblock_cache: HalfblockCache,
    pub pending_image_decodes:
        std::collections::HashSet<(String, usize, usize, crate::config::HalfblockFilter)>,

    pub history_back: Vec<String>,
    pub history_forward: Vec<String>,
    pub history_trail_started_at: Option<std::time::Instant>,
    pub intra_jump_back: Vec<usize>,
    pub intra_jump_forward: Vec<usize>,
    pub marks: std::collections::HashMap<char, usize>,
    pub highlights: Vec<crate::highlights::HighlightRange>,
    pub pending_fragment: Option<(u64, String)>,
    pub pending_highlight: Option<(u64, crate::highlights::Highlight)>,
    pub current_request_id: u64,
    pub opened_at: Option<std::time::Instant>,
    pub has_marked_read: bool,
}

impl Pane {
    pub fn get_halfblock(
        &self,
        url: &str,
        cols: usize,
        rows: usize,
        filter: crate::config::HalfblockFilter,
    ) -> Option<&[ratatui::text::Line<'static>]> {
        self.halfblock_cache.get(url, cols, rows, filter)
    }

    pub fn has_halfblock_result(
        &self,
        url: &str,
        cols: usize,
        rows: usize,
        filter: crate::config::HalfblockFilter,
    ) -> bool {
        self.halfblock_cache.has_result(url, cols, rows, filter)
    }

    pub fn insert_halfblock(
        &mut self,
        url: String,
        cols: usize,
        rows: usize,
        filter: crate::config::HalfblockFilter,
        lines: HalfblockLines,
    ) {
        self.halfblock_cache.insert(url, cols, rows, filter, lines);
    }

    pub fn is_pending_decode(
        &self,
        url: &str,
        cols: usize,
        rows: usize,
        filter: crate::config::HalfblockFilter,
    ) -> bool {
        self.pending_image_decodes
            .contains(&(url.to_owned(), cols, rows, filter))
    }

    pub fn new(id: usize) -> Self {
        Self {
            id,
            content: PaneContent::Empty,
            selected_idx: 0,
            scroll_offset: 0,
            viewport_width: 0,
            viewport_height: 0,
            selected_link_idx: None,
            search: PaneSearchState::default(),
            selection: PaneSelectionState::default(),
            is_loading: false,
            loading_title: None,
            show_toc: false,
            selected_toc_idx: None,
            toc_focused: false,
            loaded_images: std::collections::HashMap::new(),
            halfblock_cache: HalfblockCache::default(),
            pending_image_decodes: std::collections::HashSet::new(),

            history_back: Vec::new(),
            history_forward: Vec::new(),
            history_trail_started_at: None,
            intra_jump_back: Vec::new(),
            intra_jump_forward: Vec::new(),
            marks: std::collections::HashMap::new(),
            highlights: Vec::new(),
            pending_fragment: None,
            pending_highlight: None,
            current_request_id: 0,
            opened_at: None,
            has_marked_read: false,
        }
    }

    pub fn prepare_for_article_fetch(&mut self, title: &str) {
        self.history_trail_started_at = None;
        self.is_loading = true;
        self.loading_title = Some(title.to_string());
        self.selected_link_idx = None;
        self.selection = PaneSelectionState::default();
        self.intra_jump_back.clear();
        self.intra_jump_forward.clear();
        self.marks.clear();
        self.highlights.clear();
        self.scroll_offset = 0;
        self.show_toc = false;
        self.selected_toc_idx = None;
        self.halfblock_cache.clear();
    }

    pub fn selected_target(&self, recent_articles: &[String]) -> Option<String> {
        match &self.content {
            PaneContent::SearchResults { items, .. } => {
                items.get(self.selected_idx).map(|item| item.title.clone())
            }
            PaneContent::Empty => recent_articles.get(self.selected_idx).cloned(),
            PaneContent::ArticleText { parsed_doc, .. } => self
                .selected_link_idx
                .and_then(|idx| parsed_doc.links.get(idx))
                .map(|link| link.title.clone()),
            _ => None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn ensure_parsed_width(
        &mut self,
        opts: ArticleRenderOptions,
    ) -> Option<(String, std::collections::HashMap<char, usize>)> {
        let remapped_marks = if let PaneContent::ArticleText {
            title,
            raw_html,
            parsed_doc,
            last_render_options,
            ..
        } = &mut self.content
        {
            if *last_render_options == opts {
                return None;
            }
            if *last_render_options
                == (ArticleRenderOptions {
                    palette: last_render_options.palette,
                    ..opts
                })
            {
                **parsed_doc = opts.parse(raw_html);
                *last_render_options = opts;
                return None;
            }
            let old_line_ends = line_end_offsets(parsed_doc);
            let new_doc = opts.parse(raw_html);
            let new_line_ends = line_end_offsets(&new_doc);
            let text_unchanged = rendered_text_bytes(parsed_doc).eq(rendered_text_bytes(&new_doc));
            let remap_line = |line_idx: usize| {
                if !text_unchanged {
                    return line_idx.min(new_doc.lines.len().saturating_sub(1));
                }
                let offset = line_idx
                    .checked_sub(1)
                    .and_then(|idx| old_line_ends.get(idx))
                    .copied()
                    .unwrap_or(0);
                new_line_ends
                    .partition_point(|end| *end <= offset)
                    .min(new_doc.lines.len().saturating_sub(1))
            };
            self.scroll_offset = remap_line(self.scroll_offset);
            for line in self.marks.values_mut() {
                *line = remap_line(*line);
            }
            for line in self
                .intra_jump_back
                .iter_mut()
                .chain(self.intra_jump_forward.iter_mut())
            {
                *line = remap_line(*line);
            }
            **parsed_doc = new_doc;
            *last_render_options = opts;
            if let Some(idx) = self.selected_link_idx
                && idx >= parsed_doc.links.len()
            {
                self.selected_link_idx = if parsed_doc.links.is_empty() {
                    None
                } else {
                    Some(parsed_doc.links.len() - 1)
                };
            }
            Some((title.clone(), self.marks.clone()))
        } else {
            None
        };
        if remapped_marks.is_some() {
            self.recompute_local_matches();
        }
        remapped_marks
    }

    pub fn recompute_local_matches(&mut self) {
        self.search.matches.clear();
        let query = self.search.query.to_lowercase();
        if query.trim().is_empty() {
            self.search.selected_match_idx = None;
            return;
        }

        if let PaneContent::ArticleText { parsed_doc, .. } = &mut self.content {
            parsed_doc.ensure_search_cache();
        }

        if let PaneContent::ArticleText { parsed_doc, .. } = &self.content {
            for (line_idx, line) in parsed_doc.lines.iter().enumerate() {
                if let Some(search_line) = parsed_doc
                    .search_cache
                    .as_ref()
                    .and_then(|cache| cache.get(line_idx))
                {
                    let start_offsets = &search_line.start_offsets;
                    let end_offsets = &search_line.end_offsets;
                    let mut span_idx = 0;
                    let mut span_end = line.spans.first().map_or(0, |span| span.content.len());
                    for (match_pos, matched_text) in search_line.lowercase.match_indices(&query) {
                        let original_match_pos =
                            start_offsets.get(match_pos).copied().unwrap_or(match_pos);
                        let original_match_end = end_offsets
                            .get(match_pos + matched_text.len())
                            .copied()
                            .unwrap_or(original_match_pos + matched_text.len());
                        while span_idx + 1 < line.spans.len() && span_end <= original_match_pos {
                            span_idx += 1;
                            span_end += line.spans[span_idx].content.len();
                        }
                        self.search.matches.push(LocalMatch {
                            line_idx,
                            span_idx,
                            start_byte_offset: original_match_pos,
                            end_byte_offset: original_match_end,
                        });
                    }
                }
            }
            if !self.search.matches.is_empty() {
                if let Some(sel) = self.search.selected_match_idx {
                    self.search.selected_match_idx = Some(sel.min(self.search.matches.len() - 1));
                } else {
                    self.search.selected_match_idx = Some(0);
                }
            } else {
                self.search.selected_match_idx = None;
            }
        }
    }

    pub fn resolve_highlights(&mut self, highlights: &[crate::highlights::Highlight]) {
        if let PaneContent::ArticleText { parsed_doc, .. } = &self.content {
            self.highlights = crate::highlights::resolve_highlights(parsed_doc, highlights);
        }
    }

    pub fn title(&self) -> Option<String> {
        self.title_ref().map(str::to_owned)
    }

    pub(crate) fn title_ref(&self) -> Option<&str> {
        match &self.content {
            PaneContent::ArticleText { title, .. } => Some(title),
            _ => None,
        }
    }

    pub fn focused_link(&self) -> Option<&crate::parser::types::Link> {
        if let PaneContent::ArticleText { parsed_doc, .. } = &self.content {
            self.selected_link_idx
                .and_then(|idx| parsed_doc.links.get(idx))
        } else {
            None
        }
    }

    pub fn effective_viewport_height(&self, term_height: u16) -> usize {
        if self.viewport_height > 0 {
            self.viewport_height
        } else {
            (term_height as usize).saturating_sub(4).max(1)
        }
    }

    pub fn page_scroll_step(&self, term_height: u16) -> usize {
        (self.effective_viewport_height(term_height) * 3 / 4).max(1)
    }

    pub fn max_scroll(&self, term_height: u16) -> usize {
        let viewport = self.effective_viewport_height(term_height);
        match &self.content {
            PaneContent::ArticleText { parsed_doc, .. } => {
                parsed_doc.lines.len().saturating_sub(viewport)
            }
            _ => 0,
        }
    }
}

fn rendered_text_bytes(doc: &ParsedDocument) -> impl Iterator<Item = u8> + '_ {
    doc.lines
        .iter()
        .flat_map(|line| line.spans.iter())
        .flat_map(|span| span.content.bytes())
}

fn line_end_offsets(doc: &ParsedDocument) -> Vec<usize> {
    let mut offset = 0;
    doc.lines
        .iter()
        .map(|line| {
            offset += line
                .spans
                .iter()
                .map(|span| span.content.len())
                .sum::<usize>();
            offset
        })
        .collect()
}
