mod categories;
pub mod audio_ctrl;
pub mod dictionary;
pub mod events;
pub mod feed_ctrl;
mod halfblock_cache;
pub mod highlights;
pub mod history;
pub mod layout_mgr;
pub mod marks;
pub mod modal_ctrl;
pub mod modal_ops;
pub mod navigation;
pub mod network;
pub mod pane;
pub mod recent;
mod request;
pub use request::RequestState;
pub mod search;
pub mod settings;
pub mod status;
pub mod tab;
pub mod types;
pub mod visual;

pub use pane::{LocalMatch, Pane, PaneContent, TextSelection};
pub use settings::SettingItem;
pub use tab::Tab;
pub use types::{
    CategoriesModalState, ClosedTabState, ClosedTabsHistory, ConfigManager, ConfirmAction,
    GraphicsState, HighlightsModalState, ImageRenderTask, InputMode, ListsModalState,
    NetworkDispatcher, OnboardingModalState, SearchModalState, SettingsModalState,
    StatusMessageState, is_article_link,
};

use crate::api::NetworkCommand;
use std::sync::mpsc::Sender;

pub struct ModalStateRegistry {
    pub dictionary: Option<dictionary::DictionaryState>,
    pub search_modal: SearchModalState,
    pub onboarding: OnboardingModalState,
    pub lists_modal: ListsModalState,
    pub settings_modal: SettingsModalState,
    pub categories_modal: CategoriesModalState,
    pub highlights_modal: HighlightsModalState,
    pub daily_feed_modal: Option<crate::ui::modals::DailyFeedModalState>,
    pub command_palette: crate::app::types::CommandPaletteState,
    pub qr_modal: Option<crate::app::types::QrModalState>,
    pub image_modal: Option<crate::app::types::ImageModalState>,
    pub link_peek: Option<crate::app::types::LinkPeekState>,
    pub confirm_action: Option<ConfirmAction>,
    pub help_scroll: usize,
    pub help_scroll_max: std::cell::Cell<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingMark {
    Set,
    Jump,
}

pub struct Workspace {
    pub tabs: Vec<Tab>,
    pub active_tab_idx: usize,
    pub prev_tab_idx: Option<usize>,
    pub closed_tabs_stack: ClosedTabsHistory,
    pub waiting_for_split_cmd: bool,
    pub pending_mark: Option<PendingMark>,
    pub mark_cursor_idx: usize,
    pub zen_mode: bool,
    pub tab_bar_cache: Option<crate::ui::tab_bar::TabBarCache>,
    pub scroll_drag: Option<crate::mouse::ScrollDragTarget>,
    pub(crate) next_pane_id: usize,
}

pub struct UserDataStores {
    pub saved_lists: crate::saved_lists::SavedListsStore,
    pub highlights: crate::highlights::HighlightsStore,
    pub recent_articles: Vec<crate::app::recent::RecentArticleEntry>,
    pub marks_store: std::collections::HashMap<String, std::collections::HashMap<char, usize>>,
    pub summary_cache: std::collections::HashMap<String, (Option<String>, Option<String>)>,
    pub feed: crate::feed::FeedState,
    pub config: ConfigManager,
}

pub struct App {
    pub auth: crate::auth::AuthState,
    pub running: bool,
    pub input_mode: InputMode,
    pub status_message: StatusMessageState,
    pub available_update: Option<String>,
    pub wiki_stats: crate::api::WikiStatistics,
    pub daily_feed: Option<crate::api::DailyFeed>,
    pub pending_open_tfa: std::collections::HashMap<usize, u64>,
    pub daily_feed_request: RequestState,
    pub launch_quote_idx: usize,
    pub audio_player: crate::audio::AudioPlayer,
    pub graphics: GraphicsState,
    pub(crate) network: NetworkDispatcher,

    pub modals: ModalStateRegistry,
    pub workspace: Workspace,
    pub user_data: UserDataStores,
}

impl App {
    pub fn new(cmd_tx: Sender<NetworkCommand>) -> Self {
        let network = NetworkDispatcher::new(cmd_tx);
        let config = crate::config::Config::load();
        if config.ui.stats {
            network.send(NetworkCommand::FetchStats {
                timeout: config.network.timeout,
            });
        }
        let (y, m, d) = crate::api::daily_feed::utc_today();
        let cached_feed = if config.network.offline_cache {
            crate::api::daily_feed::get_cached_daily_feed(y, m, d)
        } else {
            None
        };
        let cache_lifetime = config.network.cache_lifetime;
        if cache_lifetime > 0 {
            std::thread::spawn(move || {
                crate::cache::evict_expired_cache(cache_lifetime);
            });
        }
        let quote_idx = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as usize)
            .unwrap_or(0);
        let mut app = Self {
            auth: crate::auth::AuthState::default(),
            running: true,
            input_mode: InputMode::Normal,
            status_message: StatusMessageState::default(),
            available_update: None,
            wiki_stats: crate::api::WikiStatistics::default(),
            daily_feed: cached_feed,
            pending_open_tfa: std::collections::HashMap::new(),
            daily_feed_request: RequestState::Idle,
            launch_quote_idx: quote_idx,
            audio_player: crate::audio::AudioPlayer::new(),
            graphics: GraphicsState::default(),
            network,

            workspace: Workspace {
                tabs: Vec::new(),
                active_tab_idx: 0,
                prev_tab_idx: None,
                closed_tabs_stack: ClosedTabsHistory::default(),
                waiting_for_split_cmd: false,
                pending_mark: None,
                mark_cursor_idx: 0,
                zen_mode: false,
                tab_bar_cache: None,
                scroll_drag: None,
                next_pane_id: 1,
            },

            modals: ModalStateRegistry {
                search_modal: SearchModalState::default(),
                onboarding: OnboardingModalState::default(),
                lists_modal: ListsModalState::default(),
                settings_modal: SettingsModalState::default(),
                categories_modal: CategoriesModalState::default(),
                highlights_modal: HighlightsModalState::default(),
                daily_feed_modal: None,
                dictionary: None,
                command_palette: crate::app::types::CommandPaletteState::default(),
                qr_modal: None,
                image_modal: None,
                link_peek: None,
                confirm_action: None,
                help_scroll: 0,
                help_scroll_max: std::cell::Cell::new(0),
            },

            user_data: UserDataStores {
                saved_lists: crate::saved_lists::SavedListsStore::load(),
                highlights: crate::highlights::HighlightsStore::load(),
                recent_articles: Self::load_recent_articles(),
                marks_store: Self::load_marks(),
                summary_cache: std::collections::HashMap::new(),
                feed: crate::feed::FeedState::new(),
                config: ConfigManager::new(config),
            },
        };
        app.auth.restore(app.user_data.config.network.timeout);
        app.user_data
            .saved_lists
            .sync_liked_articles(&mut app.user_data.feed.profile.liked_articles);
        if app.user_data.config.general.auto_restore_session
            && let Some(session) = crate::session::SessionState::load()
        {
            app.restore_session(session);
        }
        if app.workspace.tabs.is_empty() {
            app.workspace.tabs.push(Tab::new("home".to_string(), 0));
        }
        app.network
            .send(crate::api::NetworkCommand::CheckForUpdates {
                timeout: app.user_data.config.network.timeout,
            });
        app
    }

    pub fn check_config_sync(&mut self) {
        let previous_filter = self.user_data.config.reader.halfblock_filter;
        self.user_data.config.check_sync();
        if previous_filter != self.user_data.config.reader.halfblock_filter {
            self.invalidate_halfblock_caches();
        }
    }

    pub(crate) fn invalidate_halfblock_caches(&mut self) {
        for tab in &mut self.workspace.tabs {
            for pane in &mut tab.panes {
                pane.halfblock_cache.clear();
            }
        }
    }

    pub fn save_session(&self) {
        crate::session::SessionState::save_app_session(self);
    }

    pub fn restore_session(&mut self, state: crate::session::SessionState) {
        state.restore_to_app(self);
    }

    pub fn quit(&mut self) {
        if self.user_data.config.general.confirm_quit {
            self.modals.confirm_action = Some(ConfirmAction::Quit);
            self.input_mode = InputMode::Confirm;
        } else {
            self.save_session();
            self.running = false;
        }
    }

    pub fn toggle_zen_mode(&mut self) {
        self.workspace.zen_mode = !self.workspace.zen_mode;
    }

    pub fn open_command_palette(&mut self) {
        self.input_mode = InputMode::CommandPalette;
        self.modals.command_palette.query.clear();
        self.modals.command_palette.selected_idx = 0;
    }

    pub fn active_tab(&self) -> &Tab {
        let idx = self
            .workspace
            .active_tab_idx
            .min(self.workspace.tabs.len().saturating_sub(1));
        &self.workspace.tabs[idx]
    }

    pub fn active_tab_mut(&mut self) -> &mut Tab {
        if self.workspace.tabs.is_empty() {
            self.workspace.tabs.push(Tab::new("home".to_string(), 0));
        }
        if self.workspace.active_tab_idx >= self.workspace.tabs.len() {
            self.workspace.active_tab_idx = self.workspace.tabs.len() - 1;
        }
        let idx = self.workspace.active_tab_idx;
        &mut self.workspace.tabs[idx]
    }

    pub fn active_pane(&self) -> &Pane {
        let tab = self.active_tab();
        let idx = tab.active_pane_idx.min(tab.panes.len().saturating_sub(1));
        &tab.panes[idx]
    }

    pub fn active_pane_mut(&mut self) -> &mut Pane {
        let tab = self.active_tab_mut();
        if tab.panes.is_empty() {
            tab.panes.push(Pane::new(0));
        }
        if tab.active_pane_idx >= tab.panes.len() {
            tab.active_pane_idx = tab.panes.len() - 1;
        }
        let idx = tab.active_pane_idx;
        &mut tab.panes[idx]
    }

    pub fn toggle_images(&mut self) {
        self.user_data.config.reader.show_images = !self.user_data.config.reader.show_images;
        let status = if self.user_data.config.reader.show_images {
            "enabled"
        } else {
            "disabled"
        };
        self.set_status_message(format!("inline images {}", status));
    }

    pub fn send_fetch_summary(&mut self, title: String) {
        let request_id = self.next_request_id();
        if let Some(peek) = &mut self.modals.link_peek {
            peek.request_id = Some(request_id);
        }
        self.network.send(crate::api::NetworkCommand::FetchSummary {
            request_id,
            title,
            timeout: self.user_data.config.network.timeout,
        });
    }
}
