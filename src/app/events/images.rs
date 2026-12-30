use super::App;
use crate::app::PaneContent;

impl App {
    pub(super) fn handle_image_loaded(
        &mut self,
        url: String,
        path: std::path::PathBuf,
        request_id: Option<u64>,
    ) {
        if let Some(modal) = &mut self.modals.image_modal
            && modal.url == url
            && modal.request.id() == request_id
        {
            modal.preview_cache = Default::default();
            if let Some(id) = request_id {
                modal.request = crate::app::RequestState::Complete(id);
            }
        }
        let resolved_proto =
            crate::graphics::resolve_protocol(self.user_data.config.reader.image_protocol);
        let filter = self.user_data.config.reader.halfblock_filter;
        if resolved_proto.is_kitty() {
            self.send_predecode_kitty_image(path.clone());
        }
        let mut to_decode = Vec::new();
        for tab in &mut self.workspace.tabs {
            for pane in &mut tab.panes {
                let uses_image = matches!(
                    &pane.content,
                    PaneContent::ArticleText { parsed_doc, .. }
                        if parsed_doc.images.iter().any(|img| img.url == url)
                );
                if !uses_image {
                    continue;
                }
                pane.halfblock_cache.clear_failures_for(&url);
                pane.loaded_images.insert(url.clone(), path.clone());
                if resolved_proto.is_halfblocks()
                    && let PaneContent::ArticleText { parsed_doc, .. } = &pane.content
                {
                    for img in &parsed_doc.images {
                        if img.url == url
                            && !pane.has_halfblock_result(
                                &url,
                                img.width_cols,
                                img.height_lines,
                                filter,
                            )
                            && pane.pending_image_decodes.insert((
                                url.clone(),
                                img.width_cols,
                                img.height_lines,
                                filter,
                            ))
                        {
                            to_decode.push((
                                url.clone(),
                                path.clone(),
                                img.width_cols,
                                img.height_lines,
                            ));
                        }
                    }
                }
            }
        }
        for (u, p, c, r) in to_decode {
            self.send_decode_halfblock_image(u, p, c, r);
        }
    }

    pub(super) fn handle_halfblock_image_decoded(
        &mut self,
        url: String,
        cols: usize,
        rows: usize,
        filter: crate::config::HalfblockFilter,
        lines: Vec<ratatui::text::Line<'static>>,
    ) {
        let lines = std::sync::Arc::new(lines);
        let key = (url.clone(), cols, rows, filter);
        let current_filter = self.user_data.config.reader.halfblock_filter;
        for tab in &mut self.workspace.tabs {
            for pane in &mut tab.panes {
                pane.pending_image_decodes.remove(&key);
                let matches_image = matches!(
                    &pane.content,
                    PaneContent::ArticleText { parsed_doc, .. }
                        if parsed_doc.images.iter().any(|image| {
                            image.url == url
                                && image.width_cols == cols
                                && image.height_lines == rows
                        })
                );
                if filter != current_filter || !matches_image {
                    continue;
                }
                pane.insert_halfblock(url.clone(), cols, rows, filter, lines.clone());
            }
        }
    }

    pub(super) fn handle_halfblock_image_decode_failed(
        &mut self,
        url: &str,
        cols: usize,
        rows: usize,
        filter: crate::config::HalfblockFilter,
    ) {
        for tab in &mut self.workspace.tabs {
            for pane in &mut tab.panes {
                if pane
                    .pending_image_decodes
                    .remove(&(url.to_owned(), cols, rows, filter))
                {
                    pane.halfblock_cache
                        .mark_failed(url.to_owned(), cols, rows, filter);
                }
            }
        }
    }
}
