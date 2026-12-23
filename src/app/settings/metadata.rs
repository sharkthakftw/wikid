#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingItem {
    LikedReadonly,
    AutoRestoreSession,
    ConfirmQuit,
    HintMode,
    ShowRecent,
    RoundedBorders,
    Icons,
    ScrollIndicator,
    Stats,
    DimInactivePanes,
    HeadingMarker,
    HighlightColor,
    ScrollLines,
    UnderlineLinks,
    ShowFootnotes,
    ShowExternalLinks,
    TocSectionNumbers,
    CodeLineNumbers,
    ShowImages,
    ImageProtocol,
    HalfblockFilter,
    SeekSecs,
    SearchLimit,
    NetworkTimeout,
    OfflineCache,
    CacheLifetime,
    MouseSupport,
    ScrollSpeed,
    Theme,
}

impl SettingItem {
    pub const ALL: &'static [SettingItem] = &[
        SettingItem::LikedReadonly,
        SettingItem::AutoRestoreSession,
        SettingItem::ConfirmQuit,
        SettingItem::HintMode,
        SettingItem::ShowRecent,
        SettingItem::RoundedBorders,
        SettingItem::Icons,
        SettingItem::ScrollIndicator,
        SettingItem::Stats,
        SettingItem::DimInactivePanes,
        SettingItem::HeadingMarker,
        SettingItem::HighlightColor,
        SettingItem::ScrollLines,
        SettingItem::UnderlineLinks,
        SettingItem::ShowFootnotes,
        SettingItem::ShowExternalLinks,
        SettingItem::TocSectionNumbers,
        SettingItem::CodeLineNumbers,
        SettingItem::ShowImages,
        SettingItem::ImageProtocol,
        SettingItem::HalfblockFilter,
        SettingItem::SeekSecs,
        SettingItem::SearchLimit,
        SettingItem::NetworkTimeout,
        SettingItem::OfflineCache,
        SettingItem::CacheLifetime,
        SettingItem::MouseSupport,
        SettingItem::ScrollSpeed,
        SettingItem::Theme,
    ];

    fn metadata(&self) -> (&'static str, &'static str, &'static str) {
        match self {
            SettingItem::LikedReadonly => (
                "general",
                "liked list read-only",
                "prevent manual deletion of articles from liked list",
            ),
            SettingItem::AutoRestoreSession => (
                "general",
                "auto-restore last session",
                "automatically restore last session on startup",
            ),
            SettingItem::ConfirmQuit => (
                "general",
                "confirm before quitting",
                "prompt for confirmation when exiting wikid",
            ),
            SettingItem::HintMode => (
                "general",
                "continue reading hints",
                "hint style for continue reading list (semantic, numbered, none)",
            ),
            SettingItem::ShowRecent => (
                "general",
                "recent articles",
                "number of recently viewed articles on the launch screen",
            ),
            SettingItem::RoundedBorders => (
                "ui",
                "rounded borders",
                "use rounded border corners instead of sharp",
            ),
            SettingItem::Icons => ("ui", "icons", "display nerd fonts"),
            SettingItem::ScrollIndicator => (
                "ui",
                "scroll indicator",
                "display scrollbar track on right edge of content panes",
            ),
            SettingItem::Stats => (
                "ui",
                "wikipedia live stats",
                "display live wikipedia statistics on launch screen",
            ),
            SettingItem::DimInactivePanes => (
                "ui",
                "dim inactive split panes",
                "subtly dim unfocused panes in multi-pane splits",
            ),
            SettingItem::HeadingMarker => (
                "reader",
                "heading marker",
                "display colored bar marker (▍) before section headings",
            ),
            SettingItem::HighlightColor => {
                ("reader", "highlight color", "color used for highlights")
            }
            SettingItem::ScrollLines => (
                "reader",
                "scroll lines per step",
                "number of lines to scroll per j/k press (1-20)",
            ),
            SettingItem::UnderlineLinks => (
                "reader",
                "underline links",
                "display underlined modifier on article links",
            ),
            SettingItem::ShowFootnotes => (
                "reader",
                "show footnotes & citations",
                "show inline reference numbers and references section",
            ),
            SettingItem::ShowExternalLinks => (
                "reader",
                "show external links section",
                "show the external links section at the bottom",
            ),
            SettingItem::TocSectionNumbers => (
                "reader",
                "toc section numbers",
                "display hierarchical numbers in table of contents",
            ),
            SettingItem::CodeLineNumbers => (
                "reader",
                "code line numbers",
                "display line numbers in code blocks",
            ),
            SettingItem::ShowImages => (
                "reader",
                "render images",
                "render inline article images and diagrams",
            ),
            SettingItem::ImageProtocol => (
                "reader",
                "graphics protocol",
                "graphics rendering protocol (auto, kitty, halfblocks)",
            ),
            SettingItem::HalfblockFilter => (
                "reader",
                "halfblock filter",
                "halfblock image resampling filter (nearest, triangle, catmullrom, gaussian, lanczos3)",
            ),
            SettingItem::SeekSecs => (
                "audio",
                "seek seconds",
                "number of seconds to seek playing audio",
            ),
            SettingItem::SearchLimit => (
                "search",
                "search results limit",
                "maximum number of search results to fetch (5-50)",
            ),
            SettingItem::NetworkTimeout => (
                "network",
                "request timeout",
                "network request timeout in seconds (2-60s)",
            ),
            SettingItem::OfflineCache => (
                "network",
                "offline article cache",
                "cache downloaded articles in ~/.cache/wikid for offline reading",
            ),
            SettingItem::CacheLifetime => (
                "network",
                "cache lifetime",
                "hours before cached articles are re-downloaded (1-168h)",
            ),
            SettingItem::MouseSupport => (
                "input",
                "mouse support",
                "enable mouse clicks, tab switching, and scroll wheel",
            ),
            SettingItem::ScrollSpeed => (
                "input",
                "mouse scroll speed",
                "number of lines to scroll per mouse wheel tick (1-20)",
            ),
            SettingItem::Theme => (
                "theme",
                "set theme",
                "choose from presets or use custom colors (config.toml)",
            ),
        }
    }

    pub fn section(&self) -> &'static str {
        self.metadata().0
    }

    pub fn label(&self) -> &'static str {
        self.metadata().1
    }

    pub fn description(&self) -> &'static str {
        self.metadata().2
    }
}
