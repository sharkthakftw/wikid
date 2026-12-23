use super::SettingItem;
use crate::{app::recent::MAX_RECENT_ARTICLES, config::Config};

#[derive(Default)]
pub(super) struct Effects {
    pub clear_halfblocks: bool,
}

pub(super) fn adjust(config: &mut Config, item: SettingItem, delta: i32) -> Effects {
    let mut effects = Effects::default();
    match item {
        SettingItem::ScrollLines => {
            let cur = config.reader.scroll_lines as i32;
            let new_val = if delta == 0 {
                if cur >= 20 { 1 } else { cur + 1 }
            } else {
                (cur + delta).clamp(1, 20)
            };
            config.reader.scroll_lines = new_val as usize;
        }
        SettingItem::LikedReadonly => {
            config.general.liked_readonly = !config.general.liked_readonly;
        }
        SettingItem::AutoRestoreSession => {
            config.general.auto_restore_session = !config.general.auto_restore_session;
        }
        SettingItem::ConfirmQuit => {
            config.general.confirm_quit = !config.general.confirm_quit;
        }
        SettingItem::HintMode => {
            config.general.hint_mode = match config.general.hint_mode {
                crate::config::HintMode::Semantic => {
                    if delta < 0 {
                        crate::config::HintMode::None
                    } else {
                        crate::config::HintMode::Numbered
                    }
                }
                crate::config::HintMode::Numbered => {
                    if delta < 0 {
                        crate::config::HintMode::Semantic
                    } else {
                        crate::config::HintMode::None
                    }
                }
                crate::config::HintMode::None => {
                    if delta < 0 {
                        crate::config::HintMode::Numbered
                    } else {
                        crate::config::HintMode::Semantic
                    }
                }
            };
        }
        SettingItem::ShowRecent => {
            let cur = config.general.show_recent as i32;
            let new_val = if delta == 0 {
                if cur >= MAX_RECENT_ARTICLES as i32 {
                    1
                } else {
                    cur + 1
                }
            } else {
                (cur + delta).clamp(0, MAX_RECENT_ARTICLES as i32)
            };
            config.general.show_recent = new_val as usize;
        }
        SettingItem::RoundedBorders => {
            config.ui.rounded_borders = !config.ui.rounded_borders;
        }
        SettingItem::Icons => {
            config.ui.icons = !config.ui.icons;
        }
        SettingItem::ScrollIndicator => {
            config.ui.scroll_indicator = !config.ui.scroll_indicator;
        }
        SettingItem::Stats => {
            config.ui.stats = !config.ui.stats;
        }
        SettingItem::DimInactivePanes => {
            config.ui.dim_inactive_panes = !config.ui.dim_inactive_panes;
        }
        SettingItem::HeadingMarker => {
            config.reader.heading_marker = !config.reader.heading_marker;
        }
        SettingItem::HighlightColor => {
            let colors = crate::config::HighlightColor::ALL;
            let current = colors
                .iter()
                .position(|&color| color == config.reader.highlight_color);
            let next = match current {
                Some(index) if delta < 0 => (index + colors.len() - 1) % colors.len(),
                Some(index) => (index + 1) % colors.len(),
                None if delta < 0 => colors.len() - 1,
                None => 0,
            };
            config.reader.highlight_color = colors[next];
        }
        SettingItem::UnderlineLinks => {
            config.reader.underline_links = !config.reader.underline_links;
        }
        SettingItem::ShowFootnotes => {
            config.reader.show_footnotes = !config.reader.show_footnotes;
        }
        SettingItem::ShowExternalLinks => {
            config.reader.show_external_links = !config.reader.show_external_links;
        }
        SettingItem::TocSectionNumbers => {
            config.reader.toc_section_numbers = !config.reader.toc_section_numbers;
        }
        SettingItem::CodeLineNumbers => {
            config.reader.code_line_numbers = !config.reader.code_line_numbers;
        }
        SettingItem::ShowImages => {
            config.reader.show_images = !config.reader.show_images;
        }
        SettingItem::ImageProtocol => {
            config.reader.image_protocol = match config.reader.image_protocol {
                crate::config::ImageProtocol::Auto => {
                    if delta < 0 {
                        crate::config::ImageProtocol::Halfblocks
                    } else {
                        crate::config::ImageProtocol::Kitty
                    }
                }
                crate::config::ImageProtocol::Kitty => {
                    if delta < 0 {
                        crate::config::ImageProtocol::Auto
                    } else {
                        crate::config::ImageProtocol::Halfblocks
                    }
                }
                crate::config::ImageProtocol::Halfblocks => {
                    if delta < 0 {
                        crate::config::ImageProtocol::Kitty
                    } else {
                        crate::config::ImageProtocol::Auto
                    }
                }
            };
        }
        SettingItem::HalfblockFilter => {
            config.reader.halfblock_filter = match config.reader.halfblock_filter {
                crate::config::HalfblockFilter::Nearest => {
                    if delta < 0 {
                        crate::config::HalfblockFilter::Lanczos3
                    } else {
                        crate::config::HalfblockFilter::Triangle
                    }
                }
                crate::config::HalfblockFilter::Triangle => {
                    if delta < 0 {
                        crate::config::HalfblockFilter::Nearest
                    } else {
                        crate::config::HalfblockFilter::Catmullrom
                    }
                }
                crate::config::HalfblockFilter::Catmullrom => {
                    if delta < 0 {
                        crate::config::HalfblockFilter::Triangle
                    } else {
                        crate::config::HalfblockFilter::Gaussian
                    }
                }
                crate::config::HalfblockFilter::Gaussian => {
                    if delta < 0 {
                        crate::config::HalfblockFilter::Catmullrom
                    } else {
                        crate::config::HalfblockFilter::Lanczos3
                    }
                }
                crate::config::HalfblockFilter::Lanczos3 => {
                    if delta < 0 {
                        crate::config::HalfblockFilter::Gaussian
                    } else {
                        crate::config::HalfblockFilter::Nearest
                    }
                }
            };
            effects.clear_halfblocks = true;
        }
        SettingItem::SeekSecs => {
            let cur = config.audio.seek_secs as i32;
            let step = 5;
            let new_val = if delta == 0 {
                if cur >= 60 { 5 } else { cur + step }
            } else {
                (cur + delta * step).clamp(5, 60)
            };
            config.audio.seek_secs = new_val as u64;
        }
        SettingItem::SearchLimit => {
            let cur = config.search.limit as i32;
            let step = 5;
            let new_val = if delta == 0 {
                if cur >= 50 { 5 } else { cur + step }
            } else {
                (cur + delta * step).clamp(5, 50)
            };
            config.search.limit = new_val as usize;
        }
        SettingItem::NetworkTimeout => {
            let cur = config.network.timeout as i32;
            let step = 2;
            let new_val = if delta == 0 {
                if cur >= 60 { 2 } else { cur + step }
            } else {
                (cur + delta * step).clamp(2, 60)
            };
            config.network.timeout = new_val as u64;
        }
        SettingItem::OfflineCache => {
            config.network.offline_cache = !config.network.offline_cache;
        }
        SettingItem::CacheLifetime => {
            let cur = config.network.cache_lifetime as i32;
            let step = 6;
            let new_val = if delta == 0 {
                if cur >= 168 { 1 } else { cur + step }
            } else {
                (cur + delta * step).clamp(1, 168)
            };
            config.network.cache_lifetime = new_val as u64;
        }
        SettingItem::MouseSupport => {
            config.input.mouse_support = !config.input.mouse_support;
        }
        SettingItem::ScrollSpeed => {
            let cur = config.input.scroll_speed as i32;
            let new_val = if delta == 0 {
                if cur >= 20 { 1 } else { cur + 1 }
            } else {
                (cur + delta).clamp(1, 20)
            };
            config.input.scroll_speed = new_val as usize;
        }
        SettingItem::Theme => {
            let presets = crate::theme::PRESETS;
            let current = presets
                .iter()
                .position(|preset| preset.name == config.theme.preset);
            let next = match current {
                Some(index) if delta < 0 => (index + presets.len() - 1) % presets.len(),
                Some(index) => (index + 1) % presets.len(),
                None if delta < 0 => presets.len() - 1,
                None => 0,
            };
            config.theme.preset = presets[next].name.to_string();
        }
    }
    effects
}

pub(super) fn reset(config: &mut Config, item: SettingItem) -> Effects {
    let mut effects = Effects::default();
    let default_config = Config::default();
    match item {
        SettingItem::LikedReadonly => {
            config.general.liked_readonly = default_config.general.liked_readonly;
        }
        SettingItem::AutoRestoreSession => {
            config.general.auto_restore_session = default_config.general.auto_restore_session;
        }
        SettingItem::ConfirmQuit => {
            config.general.confirm_quit = default_config.general.confirm_quit;
        }
        SettingItem::HintMode => {
            config.general.hint_mode = default_config.general.hint_mode;
        }
        SettingItem::ShowRecent => {
            config.general.show_recent = default_config.general.show_recent;
        }
        SettingItem::RoundedBorders => {
            config.ui.rounded_borders = default_config.ui.rounded_borders;
        }
        SettingItem::Icons => {
            config.ui.icons = default_config.ui.icons;
        }
        SettingItem::ScrollIndicator => {
            config.ui.scroll_indicator = default_config.ui.scroll_indicator;
        }
        SettingItem::Stats => {
            config.ui.stats = default_config.ui.stats;
        }
        SettingItem::DimInactivePanes => {
            config.ui.dim_inactive_panes = default_config.ui.dim_inactive_panes;
        }
        SettingItem::HeadingMarker => {
            config.reader.heading_marker = default_config.reader.heading_marker;
        }
        SettingItem::HighlightColor => {
            config.reader.highlight_color = default_config.reader.highlight_color;
        }
        SettingItem::ScrollLines => {
            config.reader.scroll_lines = default_config.reader.scroll_lines;
        }
        SettingItem::UnderlineLinks => {
            config.reader.underline_links = default_config.reader.underline_links;
        }
        SettingItem::ShowFootnotes => {
            config.reader.show_footnotes = default_config.reader.show_footnotes;
        }
        SettingItem::ShowExternalLinks => {
            config.reader.show_external_links = default_config.reader.show_external_links;
        }
        SettingItem::TocSectionNumbers => {
            config.reader.toc_section_numbers = default_config.reader.toc_section_numbers;
        }
        SettingItem::CodeLineNumbers => {
            config.reader.code_line_numbers = default_config.reader.code_line_numbers;
        }
        SettingItem::ShowImages => {
            config.reader.show_images = default_config.reader.show_images;
        }
        SettingItem::ImageProtocol => {
            config.reader.image_protocol = default_config.reader.image_protocol;
        }
        SettingItem::HalfblockFilter => {
            let filter_changed =
                config.reader.halfblock_filter != default_config.reader.halfblock_filter;
            config.reader.halfblock_filter = default_config.reader.halfblock_filter;
            if filter_changed {
                effects.clear_halfblocks = true;
            }
        }
        SettingItem::SeekSecs => {
            config.audio.seek_secs = default_config.audio.seek_secs;
        }
        SettingItem::SearchLimit => {
            config.search.limit = default_config.search.limit;
        }
        SettingItem::NetworkTimeout => {
            config.network.timeout = default_config.network.timeout;
        }
        SettingItem::OfflineCache => {
            config.network.offline_cache = default_config.network.offline_cache;
        }
        SettingItem::CacheLifetime => {
            config.network.cache_lifetime = default_config.network.cache_lifetime;
        }
        SettingItem::MouseSupport => {
            config.input.mouse_support = default_config.input.mouse_support;
        }
        SettingItem::ScrollSpeed => {
            config.input.scroll_speed = default_config.input.scroll_speed;
        }
        SettingItem::Theme => {
            config.theme.preset = default_config.theme.preset;
        }
    }
    effects
}
