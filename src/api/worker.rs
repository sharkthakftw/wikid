use super::{
    BackgroundRequest, NetworkCommand, NetworkEvent, article, category, daily_feed, default_agent,
    feed, images, random, search, shorten, stats, summary, updates,
};
use std::sync::mpsc::{Receiver, Sender};

enum ImageTask {
    DecodeHalfblock {
        url: String,
        path: std::path::PathBuf,
        cols: usize,
        rows: usize,
        filter: crate::config::HalfblockFilter,
    },
    PredecodeKitty {
        path: std::path::PathBuf,
    },
}

pub fn run_worker(cmd_rx: Receiver<NetworkCommand>, ev_tx: Sender<NetworkEvent>) {
    let agent: std::sync::Arc<ureq::Agent> = std::sync::Arc::new(default_agent());

    let (img_tx, img_rx) = std::sync::mpsc::channel::<ImageTask>();
    let img_rx = std::sync::Arc::new(std::sync::Mutex::new(img_rx));
    let pool_size = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(2)
        .clamp(1, 4);

    let (network_tx, network_rx) = std::sync::mpsc::channel::<NetworkCommand>();
    let network_rx = std::sync::Arc::new(std::sync::Mutex::new(network_rx));

    for _ in 0..pool_size {
        let network_rx = network_rx.clone();
        let agent = agent.clone();
        let ev_tx = ev_tx.clone();
        std::thread::spawn(move || {
            loop {
                let cmd = {
                    let rx = match network_rx.lock() {
                        Ok(guard) => guard,
                        Err(_) => break,
                    };
                    match rx.recv() {
                        Ok(cmd) => cmd,
                        Err(_) => break,
                    }
                };
                handle_network_command(cmd, &agent, &ev_tx);
            }
        });
    }

    for _ in 0..pool_size {
        let img_rx = img_rx.clone();
        let ev_tx = ev_tx.clone();
        std::thread::spawn(move || {
            loop {
                let task = {
                    let rx = match img_rx.lock() {
                        Ok(guard) => guard,
                        Err(_) => break,
                    };
                    match rx.recv() {
                        Ok(task) => task,
                        Err(_) => break,
                    }
                };
                match task {
                    ImageTask::DecodeHalfblock {
                        url,
                        path,
                        cols,
                        rows,
                        filter,
                    } => match std::fs::read(&path).ok().and_then(|bytes| {
                        crate::graphics::halfblocks::render_halfblock_image_from_bytes(
                            &bytes, cols, rows, filter,
                        )
                    }) {
                        Some(lines) => {
                            let _ = ev_tx.send(NetworkEvent::HalfblockImageDecoded {
                                url,
                                cols,
                                rows,
                                filter,
                                lines,
                            });
                        }
                        None => {
                            let _ = ev_tx.send(NetworkEvent::HalfblockImageDecodeFailed {
                                url,
                                cols,
                                rows,
                                filter,
                            });
                        }
                    },
                    ImageTask::PredecodeKitty { path } => {
                        crate::graphics::kitty::predecode_kitty_image(&path);
                    }
                }
            }
        });
    }

    while let Ok(cmd) = cmd_rx.recv() {
        match cmd {
            NetworkCommand::DecodeHalfblockImage {
                url,
                path,
                cols,
                rows,
                filter,
            } => {
                let _ = img_tx.send(ImageTask::DecodeHalfblock {
                    url,
                    path,
                    cols,
                    rows,
                    filter,
                });
            }
            NetworkCommand::PredecodeKittyImage { path } => {
                let _ = img_tx.send(ImageTask::PredecodeKitty { path });
            }
            cmd => {
                let _ = network_tx.send(cmd);
            }
        }
    }
}

fn handle_network_command(cmd: NetworkCommand, agent: &ureq::Agent, ev_tx: &Sender<NetworkEvent>) {
    match cmd {
        NetworkCommand::FetchDefinitions {
            request_id,
            word,
            timeout,
            offline_cache,
            cache_lifetime,
        } => {
            let result = super::wiktionary::fetch_cached_definitions(
                agent,
                &word,
                timeout,
                offline_cache,
                cache_lifetime,
            );
            let _ = ev_tx.send(NetworkEvent::DefinitionsResult { request_id, result });
        }
        NetworkCommand::FetchAssociatedPage {
            request_id,
            pane_id,
            title,
            timeout,
        } => {
            let result = super::talk::fetch_associated_page(agent, &title, timeout);
            let _ = ev_tx.send(NetworkEvent::AssociatedPageResult {
                request_id,
                pane_id,
                result,
            });
        }
        NetworkCommand::Search {
            request_id,
            pane_id,
            query,
            limit,
            timeout,
        } => match search::search_wikipedia(agent, &query, limit, timeout) {
            Ok(results) => {
                let _ = ev_tx.send(NetworkEvent::SearchResult {
                    request_id,
                    pane_id,
                    query,
                    results,
                });
            }
            Err(err) => {
                let _ = ev_tx.send(NetworkEvent::Error {
                    request_id,
                    pane_id,
                    error: err,
                });
            }
        },
        NetworkCommand::FetchArticle {
            request_id,
            pane_id,
            title,
            timeout,
            offline_cache,
            cache_lifetime,
        } => {
            match article::fetch_article_wikipedia(
                agent,
                &title,
                timeout,
                offline_cache,
                cache_lifetime,
            ) {
                Ok(content) => {
                    let _ = ev_tx.send(NetworkEvent::ArticleResult {
                        request_id,
                        pane_id,
                        title,
                        content,
                    });
                }
                Err(err) => {
                    let _ = ev_tx.send(NetworkEvent::Error {
                        request_id,
                        pane_id,
                        error: err,
                    });
                }
            }
        }
        NetworkCommand::FetchRandomArticle {
            request_id,
            pane_id,
            timeout,
            offline_cache,
            cache_lifetime,
        } => match random::fetch_random_article(agent, timeout, offline_cache, cache_lifetime) {
            Ok((title, content)) => {
                let _ = ev_tx.send(NetworkEvent::ArticleResult {
                    request_id,
                    pane_id,
                    title,
                    content,
                });
            }
            Err(err) => {
                let _ = ev_tx.send(NetworkEvent::Error {
                    request_id,
                    pane_id,
                    error: err,
                });
            }
        },
        NetworkCommand::FetchFeedBatch {
            request_id,
            timeout,
        } => {
            if let Some(items) = report_background_result(
                feed::fetch_feed_batch(agent, timeout),
                BackgroundRequest::FeedBatch(request_id),
                ev_tx,
            ) {
                let _ = ev_tx.send(NetworkEvent::FeedBatchLoaded { request_id, items });
            }
        }
        NetworkCommand::FetchDailyFeed {
            timeout,
            offline_cache,
        } => {
            if let Some(feed) = report_background_result(
                daily_feed::fetch_daily_feed(agent, timeout, offline_cache),
                BackgroundRequest::DailyFeed,
                ev_tx,
            ) {
                let _ = ev_tx.send(NetworkEvent::DailyFeedLoaded(Box::new(feed)));
            }
        }
        NetworkCommand::FetchStats { timeout } => {
            if let Some(statistics) = report_background_result(
                stats::fetch_wiki_statistics(agent, timeout),
                BackgroundRequest::Stats,
                ev_tx,
            ) {
                let _ = ev_tx.send(NetworkEvent::StatsLoaded(statistics));
            }
        }
        NetworkCommand::CheckForUpdates { timeout } => {
            let res = updates::check_latest_release(agent, timeout).map_err(|e| e.to_string());
            let _ = ev_tx.send(NetworkEvent::UpdateCheckResult { latest_tag: res });
        }
        NetworkCommand::FetchImage {
            url,
            timeout,
            request_id,
        } => {
            if let Some(path) = report_background_result(
                images::fetch_and_cache_image(agent, &url, timeout),
                BackgroundRequest::Image(url.clone(), request_id),
                ev_tx,
            ) {
                let _ = ev_tx.send(NetworkEvent::ImageLoaded {
                    url,
                    path,
                    request_id,
                });
            }
        }
        NetworkCommand::FetchCategoryMembers {
            category,
            limit,
            timeout,
        } => {
            if let Some(members) = report_background_result(
                category::fetch_category_members(agent, &category, limit, timeout),
                BackgroundRequest::Category(category.clone()),
                ev_tx,
            ) {
                let _ = ev_tx.send(NetworkEvent::CategoryMembersLoaded { category, members });
            }
        }
        NetworkCommand::ShortenUrl { url, timeout } => {
            if let Some(short_url) = report_background_result(
                shorten::shorten_url(agent, &url, timeout),
                BackgroundRequest::ShortenUrl,
                ev_tx,
            ) {
                let _ = ev_tx.send(NetworkEvent::UrlShortened {
                    original_url: url,
                    short_url,
                });
            }
        }
        NetworkCommand::FetchSummary {
            title,
            timeout,
            request_id,
        } => {
            if let Some((res_title, description, extract)) = report_background_result(
                summary::fetch_summary(agent, &title, timeout),
                BackgroundRequest::Summary(title.clone(), request_id),
                ev_tx,
            ) {
                let _ = ev_tx.send(NetworkEvent::SummaryLoaded {
                    request_id,
                    title: res_title,
                    description,
                    extract,
                });
            }
        }
        _ => {}
    }
}

fn report_background_result<T>(
    result: Result<T, impl std::fmt::Display>,
    request: BackgroundRequest,
    tx: &Sender<NetworkEvent>,
) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(error) => {
            let _ = tx.send(NetworkEvent::BackgroundFailed {
                request,
                error: error.to_string(),
            });
            None
        }
    }
}
