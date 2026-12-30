use crate::app::PaneContent;
use super::App;
use crate::parser::ArticleRenderOptions;

impl App {
    pub(super) fn handle_article_result(
        &mut self,
        request_id: u64,
        pane_id: usize,
        title: String,
        content: String,
    ) {
                let is_current = self
                    .find_pane_mut(pane_id)
                    .is_some_and(|p| request_id >= p.current_request_id);

                if is_current {
                    self.record_recent_article(&title);
                    let width = self
                        .find_pane(pane_id)
                        .map(|p| {
                            if p.viewport_width > 0 {
                                p.viewport_width
                            } else {
                                80
                            }
                        })
                        .unwrap_or(80);
                    let render_opts =
                        ArticleRenderOptions::from_config(&self.user_data.config, width);
                    let resolved_proto = crate::graphics::resolve_protocol(
                        self.user_data.config.reader.image_protocol,
                    );
                    let filter = self.user_data.config.reader.halfblock_filter;
                    let mut to_decode = Vec::new();
                    let mut to_predecode_kitty = Vec::new();
                    let mut to_fetch = Vec::new();
                    let saved_marks = self
                        .user_data
                        .marks_store
                        .get(&title)
                        .cloned()
                        .unwrap_or_default();
                    let saved_highlights = self.user_data.highlights.get(&title).to_vec();
                    let mut missing_highlight = false;

                    if let Some(pane) = self.find_pane_mut(pane_id) {
                        pane.is_loading = false;
                        pane.loading_title = None;
                        pane.toc_focused = false;
                        let parsed_doc = render_opts.parse(&content);
                        if let Some((fragment_request, fragment)) = pane.pending_fragment.take()
                            && fragment_request == request_id
                            && let Some(&line) = parsed_doc.reference_targets.get(&fragment)
                        {
                            pane.scroll_offset = line;
                        }
                        if let Some((highlight_request, highlight)) = pane.pending_highlight.take()
                            && highlight_request == request_id
                        {
                            if let Some(line) =
                                crate::highlights::find_highlight_line(&parsed_doc, &highlight)
                            {
                                pane.scroll_offset = line;
                            } else {
                                missing_highlight = true;
                            }
                        }
                        pane.scroll_offset = pane
                            .scroll_offset
                            .min(parsed_doc.lines.len().saturating_sub(1));
                        let initial_link_idx = parsed_doc
                            .links
                            .iter()
                            .position(|link| {
                                link.span_indices
                                    .iter()
                                    .any(|(line, _)| *line >= pane.scroll_offset)
                            })
                            .or_else(|| parsed_doc.links.len().checked_sub(1));
                        let image_targets: Vec<(String, usize, usize)> = parsed_doc
                            .images
                            .iter()
                            .map(|img| (img.url.clone(), img.width_cols, img.height_lines))
                            .collect();
                        pane.content = PaneContent::ArticleText {
                            title,
                            raw_html: content,
                            parsed_doc: Box::new(parsed_doc),
                            last_render_options: render_opts,
                        };
                        pane.marks = saved_marks;
                        pane.resolve_highlights(&saved_highlights);
                        pane.opened_at = Some(std::time::Instant::now());
                        pane.has_marked_read = false;
                        pane.selected_link_idx = initial_link_idx;
                        for (img_url, cols, rows) in image_targets {
                            if let Some(path) =
                                crate::graphics::cache::get_cached_image_path(&img_url)
                            {
                                if resolved_proto.is_halfblocks() {
                                    if !pane.has_halfblock_result(&img_url, cols, rows, filter)
                                        && pane.pending_image_decodes.insert((
                                            img_url.clone(),
                                            cols,
                                            rows,
                                            filter,
                                        ))
                                    {
                                        to_decode.push((img_url, path, cols, rows));
                                    }
                                } else if resolved_proto.is_kitty() {
                                    to_predecode_kitty.push(path);
                                }
                            } else {
                                to_fetch.push(img_url);
                            }
                        }
                    }

                    if missing_highlight {
                        self.set_status_message(
                            "highlighted text is no longer in this article",
                        );
                    }

                    for (img_url, path, cols, rows) in to_decode {
                        self.send_decode_halfblock_image(img_url, path, cols, rows);
                    }
                    for path in to_predecode_kitty {
                        self.send_predecode_kitty_image(path);
                    }
                    for img_url in to_fetch {
                        self.send_fetch_image(img_url);
                    }
                }
    }
}
