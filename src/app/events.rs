mod failures;
mod images;
use crate::api::NetworkEvent;
use crate::app::App;
use crate::app::pane::PaneContent;
use crate::parser::ArticleRenderOptions;

impl App {
    pub fn handle_network_event(&mut self, ev: NetworkEvent) {
        match ev {
            NetworkEvent::DefinitionsResult { request_id, result } => {
                if let Some(state) = &mut self.modals.dictionary
                    && state.request_id == request_id
                {
                    state.result = Some(result);
                }
            }
            NetworkEvent::AssociatedPageResult {
                request_id,
                pane_id,
                result,
            } => {
                if !self
                    .find_pane(pane_id)
                    .is_some_and(|pane| pane.current_request_id == request_id)
                {
                    return;
                }
                match result {
                    Ok(Some(page)) if page.exists => {
                        self.open_article_in_pane(pane_id, &page.title);
                        self.set_status_message(format!("opening {}", page.title));
                    }
                    Ok(Some(page)) => {
                        self.set_status_message(format!("{} does not exist", page.title))
                    }
                    Ok(None) => {
                        self.set_status_message("this page has no associated article or talk page")
                    }
                    Err(error) => self.set_status_message(error.to_string()),
                }
            }
            NetworkEvent::BackgroundFailed { request, error } => {
                self.handle_background_failure(request, error)
            }
            NetworkEvent::SearchResult {
                request_id,
                pane_id,
                query,
                results,
            } => {
                if let Some(pane) = self.find_pane_mut(pane_id)
                    && request_id >= pane.current_request_id
                {
                    pane.is_loading = false;
                    pane.loading_title = None;
                    pane.selected_idx = 0;
                    pane.scroll_offset = 0;
                    pane.toc_focused = false;
                    pane.content = PaneContent::SearchResults {
                        query,
                        items: results,
                    };
                }
            }
            NetworkEvent::ArticleResult {
                request_id,
                pane_id,
                title,
                content,
            } => {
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
                            && let Some(line) =
                                crate::highlights::find_highlight_line(&parsed_doc, &highlight)
                        {
                            pane.scroll_offset = line;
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
            NetworkEvent::ImageLoaded {
                url,
                path,
                request_id,
            } => {
                self.handle_image_loaded(url, path, request_id);
            }
            NetworkEvent::HalfblockImageDecoded {
                url,
                cols,
                rows,
                filter,
                lines,
            } => self.handle_halfblock_image_decoded(url, cols, rows, filter, lines),
            NetworkEvent::HalfblockImageDecodeFailed {
                url,
                cols,
                rows,
                filter,
            } => {
                self.handle_halfblock_image_decode_failed(&url, cols, rows, filter);
            }
            NetworkEvent::Error {
                request_id,
                pane_id,
                error,
            } => {
                if let Some(pane) = self.find_pane_mut(pane_id)
                    && request_id >= pane.current_request_id
                {
                    pane.is_loading = false;
                    pane.loading_title = None;
                    pane.content = PaneContent::Error(error.to_string());
                }
            }
            NetworkEvent::FeedBatchLoaded { request_id, items } => {
                if self.user_data.feed.pending_request_id != Some(request_id) {
                    return;
                }
                self.user_data.feed.pending_request_id = None;
                self.user_data.feed.is_fetching = false;
                let read_titles: std::collections::HashSet<String> = self
                    .user_data
                    .recent_articles
                    .iter()
                    .map(|e| e.title.to_lowercase())
                    .collect();
                let ranked_items = crate::feed::algorithm::rank_batch(
                    items,
                    &self.user_data.feed.profile,
                    &read_titles,
                );
                for mut item in ranked_items {
                    item.is_liked = self
                        .user_data
                        .feed
                        .profile
                        .liked_articles
                        .contains(&item.title)
                        || self
                            .user_data
                            .saved_lists
                            .is_article_in_list("liked", &item.title);
                    self.user_data.feed.add_item(item);
                }
                if self.user_data.feed.items.is_empty() {
                    self.maybe_fetch_feed_batch();
                }
            }
            NetworkEvent::DailyFeedLoaded(feed) => {
                self.daily_feed_request = crate::app::RequestState::Complete(());
                self.daily_feed = Some(*feed);
                if let Some(modal) = &mut self.modals.daily_feed_modal {
                    modal.cache.get_mut().invalidate_feed_data();
                }
                for (pane_id, request_id) in std::mem::take(&mut self.pending_open_tfa) {
                    let title = self
                        .daily_feed
                        .as_ref()
                        .and_then(|f| f.tfa.as_ref())
                        .map(|tfa| tfa.display_title());
                    if let Some(pane) = self.find_pane_mut(pane_id)
                        && pane.current_request_id == request_id
                    {
                        pane.is_loading = false;
                        if let Some(title) = title {
                            pane.prepare_for_article_fetch(&title);
                            self.send_fetch_article(pane_id, title);
                        }
                    }
                }
            }

            NetworkEvent::StatsLoaded(stats) => {
                self.wiki_stats = stats;
            }
            NetworkEvent::UpdateCheckResult { latest_tag } => match latest_tag {
                Ok(tag) => {
                    let remote_ver = parse_semver_parts(&tag);
                    let current_ver = parse_semver_parts(env!("CARGO_PKG_VERSION"));
                    if remote_ver > current_ver {
                        self.available_update = Some(tag.clone());
                        self.status_message.set_warning(format!(
                            "update available: {} (current: v{}) · run cargo install wikid",
                            tag,
                            env!("CARGO_PKG_VERSION")
                        ));
                    } else if self.status_message.get() == Some("checking for updates...") {
                        self.set_status_message(format!(
                            "wikid is up to date (v{})",
                            env!("CARGO_PKG_VERSION")
                        ));
                    }
                }
                Err(err) => {
                    if self.status_message.get() == Some("checking for updates...") {
                        self.set_status_message(format!("update check failed: {}", err));
                    }
                }
            },
            NetworkEvent::CategoryMembersLoaded { category, members } => {
                self.modals
                    .categories_modal
                    .fetching_categories
                    .remove(&category);
                self.modals
                    .categories_modal
                    .cached_members
                    .insert(category, members);
            }
            NetworkEvent::UrlShortened {
                original_url,
                short_url,
            } => {
                if let Some(qr_modal) = &mut self.modals.qr_modal
                    && qr_modal.full_url == original_url
                    && let Ok(qrcode) = fast_qr::qr::QRBuilder::new(short_url.as_bytes()).build()
                {
                    let size = qrcode.size;
                    let mut matrix = vec![vec![false; size]; size];
                    for y in 0..size {
                        for x in 0..size {
                            matrix[y][x] = qrcode[y][x].value();
                        }
                    }
                    qr_modal.short_url = Some(short_url);
                    qr_modal.matrix = matrix;
                }
            }
            NetworkEvent::SummaryLoaded {
                request_id,
                title,
                description,
                extract,
            } => {
                let clean_title = crate::app::types::normalize_summary_title(&title);
                self.user_data
                    .summary_cache
                    .insert(clean_title.clone(), (description.clone(), extract.clone()));
                if let Some(peek) = &mut self.modals.link_peek
                    && peek.request_id == Some(request_id)
                {
                    let peek_clean = crate::app::types::normalize_summary_title(&peek.title);
                    if peek_clean.eq_ignore_ascii_case(&clean_title)
                        || peek.title.eq_ignore_ascii_case(&title)
                    {
                        peek.description = description;
                        peek.extract = extract;
                        peek.is_loading = false;
                    }
                }
            }
        }
    }

    pub fn fetch_category_members_if_needed(&mut self, category: &str) {
        if !self
            .modals
            .categories_modal
            .cached_members
            .contains_key(category)
            && !self
                .modals
                .categories_modal
                .fetching_categories
                .contains(category)
        {
            self.modals
                .categories_modal
                .fetching_categories
                .insert(category.to_string());
            self.network
                .send(crate::api::NetworkCommand::FetchCategoryMembers {
                    category: category.to_string(),
                    limit: 50,
                    timeout: self.user_data.config.network.timeout,
                });
        }
    }
}

fn parse_semver_parts(v: &str) -> (u32, u32, u32) {
    let clean = v.trim_start_matches('v').trim_start_matches('V').trim();
    let mut parts = clean.split('.').filter_map(|p| {
        p.chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<u32>()
            .ok()
    });
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}
