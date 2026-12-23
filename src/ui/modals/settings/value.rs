use crate::{app::SettingItem, config::Config, theme};
use ratatui::{
    style::{Style, Stylize},
    text::Span,
};

pub(super) fn format_value(item: &SettingItem, config: &Config) -> Span<'static> {
    match item {
        SettingItem::LikedReadonly => {
            let val = config.general.liked_readonly;
            bool_span(val)
        }
        SettingItem::AutoRestoreSession => {
            let val = config.general.auto_restore_session;
            bool_span(val)
        }
        SettingItem::ConfirmQuit => {
            let val = config.general.confirm_quit;
            bool_span(val)
        }
        SettingItem::HintMode => {
            let val = config.general.hint_mode;
            let text = match val {
                crate::config::HintMode::Semantic => "semantic",
                crate::config::HintMode::Numbered => "numbered",
                crate::config::HintMode::None => "none",
            };
            Span::styled(
                format!("◄  {:>8}  ►", text),
                Style::default().fg(theme::current().teal).bold(),
            )
        }
        SettingItem::ShowRecent => {
            let val = config.general.show_recent;
            Span::styled(
                format!("◄  {:>1}  ►", val),
                Style::default().fg(theme::current().teal).bold(),
            )
        }
        SettingItem::RoundedBorders => {
            let val = config.ui.rounded_borders;
            bool_span(val)
        }
        SettingItem::Icons => {
            let val = config.ui.icons;
            bool_span(val)
        }
        SettingItem::ScrollIndicator => {
            let val = config.ui.scroll_indicator;
            bool_span(val)
        }
        SettingItem::Stats => {
            let val = config.ui.stats;
            bool_span(val)
        }
        SettingItem::DimInactivePanes => {
            let val = config.ui.dim_inactive_panes;
            bool_span(val)
        }
        SettingItem::HeadingMarker => {
            let val = config.reader.heading_marker;
            bool_span(val)
        }
        SettingItem::HighlightColor => {
            let palette = theme::current();
            let val = config.reader.highlight_color;
            Span::styled(
                format!("◄  {:>6}  ►", val.name()),
                Style::default().fg(val.resolve(&palette)).bold(),
            )
        }
        SettingItem::ScrollLines => {
            let val = config.reader.scroll_lines;
            Span::styled(
                format!("◄  {:>2} lines  ►", val),
                Style::default().fg(theme::current().teal).bold(),
            )
        }
        SettingItem::UnderlineLinks => {
            let val = config.reader.underline_links;
            bool_span(val)
        }
        SettingItem::ShowFootnotes => {
            let val = config.reader.show_footnotes;
            bool_span(val)
        }
        SettingItem::ShowExternalLinks => {
            let val = config.reader.show_external_links;
            bool_span(val)
        }
        SettingItem::TocSectionNumbers => {
            let val = config.reader.toc_section_numbers;
            bool_span(val)
        }
        SettingItem::CodeLineNumbers => {
            let val = config.reader.code_line_numbers;
            bool_span(val)
        }
        SettingItem::ShowImages => {
            let val = config.reader.show_images;
            bool_span(val)
        }
        SettingItem::ImageProtocol => {
            let val = config.reader.image_protocol;
            let text = match val {
                crate::config::ImageProtocol::Auto => "auto",
                crate::config::ImageProtocol::Kitty => "kitty",
                crate::config::ImageProtocol::Halfblocks => "halfblocks",
            };
            Span::styled(
                format!("◄  {:>10}  ►", text),
                Style::default().fg(theme::current().teal).bold(),
            )
        }
        SettingItem::HalfblockFilter => {
            let val = config.reader.halfblock_filter;
            let text = match val {
                crate::config::HalfblockFilter::Nearest => "nearest",
                crate::config::HalfblockFilter::Triangle => "triangle",
                crate::config::HalfblockFilter::Catmullrom => "catmullrom",
                crate::config::HalfblockFilter::Gaussian => "gaussian",
                crate::config::HalfblockFilter::Lanczos3 => "lanczos3",
            };
            Span::styled(
                format!("◄  {:>10}  ►", text),
                Style::default().fg(theme::current().teal).bold(),
            )
        }
        SettingItem::SeekSecs => {
            let val = config.audio.seek_secs;
            Span::styled(
                format!("◄  {:>2} seconds  ►", val),
                Style::default().fg(theme::current().teal).bold(),
            )
        }
        SettingItem::SearchLimit => {
            let val = config.search.limit;
            Span::styled(
                format!("◄  {:>2} items  ►", val),
                Style::default().fg(theme::current().teal).bold(),
            )
        }
        SettingItem::NetworkTimeout => {
            let val = config.network.timeout;
            Span::styled(
                format!("◄  {:>2}s  ►", val),
                Style::default().fg(theme::current().teal).bold(),
            )
        }
        SettingItem::OfflineCache => {
            let val = config.network.offline_cache;
            bool_span(val)
        }
        SettingItem::CacheLifetime => {
            let val = config.network.cache_lifetime;
            Span::styled(
                format!("◄  {:>3}h  ►", val),
                Style::default().fg(theme::current().teal).bold(),
            )
        }
        SettingItem::MouseSupport => {
            let val = config.input.mouse_support;
            bool_span(val)
        }
        SettingItem::Theme => Span::styled(
            format!("◄  {}  ►", config.theme.preset),
            Style::default().fg(theme::current().teal).bold(),
        ),
        SettingItem::ScrollSpeed => {
            let val = config.input.scroll_speed;
            Span::styled(
                format!("◄  {:>2} lines  ►", val),
                Style::default().fg(theme::current().teal).bold(),
            )
        }
    }
}

fn bool_span(val: bool) -> Span<'static> {
    if val {
        Span::styled("[ ON ] ", Style::default().fg(theme::current().lime).bold())
    } else {
        Span::styled("[ OFF ]", Style::default().fg(theme::current().grey))
    }
}
