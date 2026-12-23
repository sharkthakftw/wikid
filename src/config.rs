use crate::theme;
use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Config {
    pub general: GeneralConfig,
    pub reader: ReaderConfig,
    pub audio: AudioConfig,
    pub ui: UiConfig,
    pub search: SearchConfig,
    pub network: NetworkConfig,
    pub input: InputConfig,
    pub theme: ColorConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct InputConfig {
    pub mouse_support: bool,
    pub scroll_speed: usize,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            mouse_support: true,
            scroll_speed: 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HintMode {
    #[default]
    Semantic,
    Numbered,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    pub liked_readonly: bool,
    pub auto_restore_session: bool,
    pub confirm_quit: bool,
    pub hint_mode: HintMode,
    pub show_recent: usize,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            liked_readonly: true,
            auto_restore_session: false,
            confirm_quit: true,
            hint_mode: HintMode::Semantic,
            show_recent: 7,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiConfig {
    pub rounded_borders: bool,
    pub icons: bool,
    pub scroll_indicator: bool,
    pub stats: bool,
    pub dim_inactive_panes: bool,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            rounded_borders: false,
            icons: true,
            scroll_indicator: true,
            stats: true,
            dim_inactive_panes: false,
        }
    }
}

impl UiConfig {
    pub fn border_type(&self) -> ratatui::widgets::BorderType {
        crate::theme::border_type(self.rounded_borders)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageProtocol {
    #[default]
    Auto,
    Kitty,
    Halfblocks,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HalfblockFilter {
    Nearest,
    Triangle,
    #[serde(rename = "catmullrom")]
    #[default]
    Catmullrom,
    Gaussian,
    Lanczos3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HighlightColor {
    #[default]
    Lime,
    Teal,
    Blue,
    Violet,
    Pink,
    Red,
    Orange,
    Yellow,
    Beige,
}

impl HighlightColor {
    pub const ALL: [Self; 9] = [
        Self::Lime,
        Self::Teal,
        Self::Blue,
        Self::Violet,
        Self::Pink,
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Beige,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Lime => "lime",
            Self::Teal => "teal",
            Self::Blue => "blue",
            Self::Violet => "violet",
            Self::Pink => "pink",
            Self::Red => "red",
            Self::Orange => "orange",
            Self::Yellow => "yellow",
            Self::Beige => "beige",
        }
    }

    pub fn resolve(self, palette: &theme::Palette) -> Color {
        match self {
            Self::Lime => palette.lime,
            Self::Teal => palette.teal,
            Self::Blue => palette.blue,
            Self::Violet => palette.violet,
            Self::Pink => palette.pink,
            Self::Red => palette.red,
            Self::Orange => palette.orange,
            Self::Yellow => palette.yellow,
            Self::Beige => palette.beige,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ReaderConfig {
    pub scroll_lines: usize,
    pub underline_links: bool,
    pub show_footnotes: bool,
    pub show_external_links: bool,
    pub toc_section_numbers: bool,
    pub heading_marker: bool,
    pub highlight_color: HighlightColor,
    pub code_line_numbers: bool,
    pub show_images: bool,
    pub image_protocol: ImageProtocol,
    pub halfblock_filter: HalfblockFilter,
    pub max_image_height: usize,
}

impl Default for ReaderConfig {
    fn default() -> Self {
        Self {
            scroll_lines: 1,
            underline_links: false,
            show_footnotes: true,
            show_external_links: true,
            toc_section_numbers: true,
            heading_marker: true,
            highlight_color: HighlightColor::default(),
            code_line_numbers: true,
            show_images: true,
            image_protocol: ImageProtocol::Auto,
            halfblock_filter: HalfblockFilter::Catmullrom,
            max_image_height: 25,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioConfig {
    pub seek_secs: u64,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self { seek_secs: 10 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchConfig {
    pub limit: usize,
}

impl Default for SearchConfig {
    fn default() -> Self {
        Self { limit: 20 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct NetworkConfig {
    pub timeout: u64,
    pub offline_cache: bool,
    pub cache_lifetime: u64,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            timeout: 10,
            offline_cache: true,
            cache_lifetime: 24,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ColorConfig {
    pub preset: String,
    pub bg: String,
    pub mid_bg: String,
    pub light_bg: String,
    pub dark_grey: String,
    pub grey: String,
    pub fg: String,
    pub beige: String,
    pub red: String,
    pub pink: String,
    pub orange: String,
    pub yellow: String,
    pub lime: String,
    pub teal: String,
    pub blue: String,
    pub violet: String,
}

impl Default for ColorConfig {
    fn default() -> Self {
        Self {
            preset: "default".to_string(),
            bg: "1a1b1f".to_string(),
            mid_bg: "202124".to_string(),
            light_bg: "2a2b2f".to_string(),
            dark_grey: "3b3c3f".to_string(),
            grey: "7f8083".to_string(),
            fg: "dadbdd".to_string(),
            beige: "cbb6a0".to_string(),
            red: "d04a3b".to_string(),
            pink: "c75465".to_string(),
            orange: "d37838".to_string(),
            yellow: "d9a72c".to_string(),
            lime: "65ad5f".to_string(),
            teal: "5bcbb2".to_string(),
            blue: "4993c6".to_string(),
            violet: "8f63cc".to_string(),
        }
    }
}

use std::time::SystemTime;

impl Config {
    pub fn config_path() -> PathBuf {
        crate::paths::config_dir().join("config.toml")
    }

    pub fn get_modified_time() -> Option<SystemTime> {
        let path = Self::config_path();
        fs::metadata(&path).ok().and_then(|m| m.modified().ok())
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        match fs::read_to_string(&path) {
            Ok(content) => toml::from_str::<Config>(&content).unwrap_or_default(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let config = Self::default();
                match toml::to_string_pretty(&config) {
                    Ok(content) => crate::persistence::write_text_if_missing(&path, &content),
                    Err(error) => crate::persistence::report_save_error(&path, error),
                }
                config
            }
            Err(_) => Self::default(),
        }
    }

    pub fn reload_if_changed(&mut self, last_mtime: &mut Option<SystemTime>) -> bool {
        let current_mtime = Self::get_modified_time();
        if current_mtime.is_some() && current_mtime != *last_mtime {
            *last_mtime = current_mtime;
            let path = Self::config_path();
            if let Some(content) = crate::persistence::read_text(&path)
                && let Ok(new_config) = toml::from_str::<Config>(&content)
            {
                *self = new_config;
                return true;
            }
        }
        false
    }

    pub fn save(&self) {
        let path = Self::config_path();
        match toml::to_string_pretty(self) {
            Ok(content) => crate::persistence::write_text(&path, &content),
            Err(error) => crate::persistence::report_save_error(&path, error),
        }
    }
}
