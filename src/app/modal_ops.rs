use super::{App, InputMode, PaneContent};

impl App {
    pub fn open_qr_modal(&mut self) {
        let (title, url) = match &self.active_pane().content {
            crate::app::PaneContent::ArticleText { title, .. } => {
                (title.clone(), crate::api::article_url(title))
            }
            crate::app::PaneContent::SearchResults { query, .. } => (
                format!("search: {}", query),
                format!(
                    "https://en.wikipedia.org/wiki/Special:Search?search={}",
                    query.replace(' ', "_")
                ),
            ),
            _ => {
                if self.user_data.feed.active {
                    if let Some(item) = self.user_data.feed.current_item() {
                        (item.title.clone(), crate::api::article_url(&item.title))
                    } else {
                        self.set_status_message("no article to share");
                        return;
                    }
                } else {
                    self.set_status_message("no article to share");
                    return;
                }
            }
        };

        if let Ok(qrcode) = fast_qr::qr::QRBuilder::new(url.as_bytes()).build() {
            let size = qrcode.size;
            let mut matrix = vec![vec![false; size]; size];
            for y in 0..size {
                for x in 0..size {
                    matrix[y][x] = qrcode[y][x].value();
                }
            }
            self.modals.qr_modal = Some(crate::app::types::QrModalState {
                title,
                full_url: url.clone(),
                short_url: None,
                matrix,
            });
            self.input_mode = InputMode::QrModal;
            self.network.send(crate::api::NetworkCommand::ShortenUrl {
                url,
                timeout: self.user_data.config.network.timeout,
            });
        } else {
            self.set_status_message("failed to generate qr code");
        }
    }

    pub fn close_qr_modal(&mut self) {
        self.modals.qr_modal = None;
        self.input_mode = InputMode::Normal;
    }

    pub fn open_image_modal(
        &mut self,
        url: String,
        alt: Option<String>,
        caption: Option<String>,
        path: Option<std::path::PathBuf>,
    ) {
        self.modals.image_modal = Some(crate::app::types::ImageModalState {
            request_id: None,
            preview_cache: Default::default(),
            requested: false,
            failed: false,
            url,
            alt,
            caption,
            path,
        });
        self.input_mode = InputMode::ImageModal;
    }

    pub fn close_image_modal(&mut self) {
        self.modals.image_modal = None;
        self.input_mode = InputMode::Normal;
    }

    pub fn open_link_peek(
        &mut self,
        title: String,
        raw_target: String,
        anchor_x: u16,
        anchor_y: u16,
    ) {
        if title.starts_with("#cite_ref")
            || title.starts_with("#c-")
            || title.starts_with("#h-")
            || title.starts_with("cite_ref")
            || raw_target.trim() == "^"
        {
            return;
        }

        if title.starts_with("#cite_note") || title.starts_with("cite_note") {
            let anchor = title.strip_prefix('#').unwrap_or(&title);
            let extract =
                if let PaneContent::ArticleText { parsed_doc, .. } = &self.active_pane().content {
                    parsed_doc
                        .reference_targets
                        .get(anchor)
                        .or_else(|| parsed_doc.reference_targets.get(&title))
                        .copied()
                        .or_else(|| {
                            parsed_doc.reference_targets.iter().find_map(|(k, &line)| {
                                (k == anchor || k.ends_with(anchor) || anchor.ends_with(k))
                                    .then_some(line)
                            })
                        })
                        .map(|start_line| {
                            let mut out = String::new();
                            for line in parsed_doc.lines.iter().skip(start_line).take(6) {
                                let text: String = line
                                    .spans
                                    .iter()
                                    .filter(|s| !s.content.trim_start().starts_with('↗'))
                                    .map(|s| s.content.as_ref())
                                    .collect();
                                let trimmed = text.trim();
                                if trimmed.is_empty() {
                                    break;
                                }
                                if !out.is_empty() {
                                    out.push(' ');
                                }
                                out.push_str(trimmed);
                            }
                            let mut cleaned = out.trim();
                            if let Some(rest) = cleaned.find(". ").and_then(|idx| {
                                cleaned[..idx]
                                    .bytes()
                                    .all(|b| b.is_ascii_digit())
                                    .then_some(&cleaned[idx + 2..])
                            }) {
                                cleaned = rest.trim_start();
                            }
                            while let Some(rest) = cleaned.strip_prefix('^') {
                                cleaned = rest.trim_start();
                            }
                            cleaned
                                .split_whitespace()
                                .filter(|w| !w.starts_with("http://") && !w.starts_with("https://"))
                                .collect::<Vec<_>>()
                                .join(" ")
                        })
                        .filter(|s| !s.is_empty())
                } else {
                    None
                };

            let display_title = if raw_target.trim().is_empty() {
                "Citation".to_string()
            } else {
                format!("Citation {}", raw_target.trim())
            };
            self.modals.link_peek = Some(crate::app::types::LinkPeekState {
                request_id: None,
                title: display_title,
                raw_target,
                description: None,
                extract: extract.or_else(|| Some("citation text not found".to_string())),
                is_loading: false,
                anchor_x,
                anchor_y,
            });
            self.input_mode = InputMode::LinkPeek;
            return;
        }

        if title.starts_with("http://")
            || title.starts_with("https://")
            || title.starts_with("//")
            || raw_target.starts_with("http://")
            || raw_target.starts_with("https://")
            || raw_target.starts_with("//")
        {
            return;
        }

        let clean_title = crate::app::types::normalize_summary_title(&title);
        if let Some((desc, extract)) = self.user_data.summary_cache.get(&clean_title) {
            self.modals.link_peek = Some(crate::app::types::LinkPeekState {
                request_id: None,
                title: clean_title,
                raw_target,
                description: desc.clone(),
                extract: extract.clone(),
                is_loading: false,
                anchor_x,
                anchor_y,
            });
        } else {
            self.modals.link_peek = Some(crate::app::types::LinkPeekState {
                request_id: None,
                title: clean_title.clone(),
                raw_target,
                description: None,
                extract: None,
                is_loading: true,
                anchor_x,
                anchor_y,
            });
            self.send_fetch_summary(clean_title);
        }
        self.input_mode = InputMode::LinkPeek;
    }

    pub fn close_link_peek(&mut self) {
        self.modals.link_peek = None;
        if self.input_mode == InputMode::LinkPeek {
            self.input_mode = InputMode::Normal;
        }
    }
}
