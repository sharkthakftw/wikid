use ratatui::style::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Palette {
    pub bg: Color,
    pub mid_bg: Color,
    pub light_bg: Color,
    pub dark_grey: Color,
    pub grey: Color,
    pub fg: Color,
    pub beige: Color,
    pub red: Color,
    pub pink: Color,
    pub orange: Color,
    pub yellow: Color,
    pub lime: Color,
    pub teal: Color,
    pub blue: Color,
    pub violet: Color,
}

impl Default for Palette {
    fn default() -> Self {
        PRESETS[0].palette
    }
}

impl Palette {
    pub fn from_config(config: &crate::config::ColorConfig) -> Self {
        let fallback = Self::default();
        if config.preset != "custom" {
            return PRESETS
                .iter()
                .find(|preset| preset.name == config.preset)
                .map(|preset| preset.palette)
                .unwrap_or(fallback);
        }
        Self {
            bg: hex_to_rgb(&config.bg).unwrap_or(fallback.bg),
            mid_bg: hex_to_rgb(&config.mid_bg).unwrap_or(fallback.mid_bg),
            light_bg: hex_to_rgb(&config.light_bg).unwrap_or(fallback.light_bg),
            dark_grey: hex_to_rgb(&config.dark_grey).unwrap_or(fallback.dark_grey),
            grey: hex_to_rgb(&config.grey).unwrap_or(fallback.grey),
            fg: hex_to_rgb(&config.fg).unwrap_or(fallback.fg),
            beige: hex_to_rgb(&config.beige).unwrap_or(fallback.beige),
            red: hex_to_rgb(&config.red).unwrap_or(fallback.red),
            pink: hex_to_rgb(&config.pink).unwrap_or(fallback.pink),
            orange: hex_to_rgb(&config.orange).unwrap_or(fallback.orange),
            yellow: hex_to_rgb(&config.yellow).unwrap_or(fallback.yellow),
            lime: hex_to_rgb(&config.lime).unwrap_or(fallback.lime),
            teal: hex_to_rgb(&config.teal).unwrap_or(fallback.teal),
            blue: hex_to_rgb(&config.blue).unwrap_or(fallback.blue),
            violet: hex_to_rgb(&config.violet).unwrap_or(fallback.violet),
        }
    }
}

thread_local! {
    static ACTIVE_PALETTE: std::cell::Cell<Palette> = const { std::cell::Cell::new(PRESETS[0].palette) };
}

pub fn current() -> Palette {
    ACTIVE_PALETTE.get()
}

pub(crate) fn with_palette<T>(palette: Palette, render: impl FnOnce() -> T) -> T {
    struct Restore(Palette);

    impl Drop for Restore {
        fn drop(&mut self) {
            ACTIVE_PALETTE.set(self.0);
        }
    }

    let _restore = Restore(ACTIVE_PALETTE.replace(palette));
    render()
}

pub struct ThemePreset {
    pub name: &'static str,
    pub palette: Palette,
}

pub const PRESETS: &[ThemePreset] = &[
    ThemePreset {
        name: "default",
        palette: Palette {
            bg: Color::Rgb(26, 27, 31),        // #1a1b1f
            mid_bg: Color::Rgb(32, 33, 36),    // #202124
            light_bg: Color::Rgb(42, 43, 47),  // #2a2b2f
            dark_grey: Color::Rgb(59, 60, 63), // #3b3c3f
            grey: Color::Rgb(127, 128, 131),   // #7f8083
            fg: Color::Rgb(218, 219, 221),     // #dadbdd
            beige: Color::Rgb(203, 182, 160),  // #cbb6a0
            red: Color::Rgb(208, 74, 59),      // #d04a3b
            pink: Color::Rgb(199, 84, 101),    // #c75465
            orange: Color::Rgb(211, 120, 56),  // #d37838
            yellow: Color::Rgb(217, 167, 44),  // #d9a72c
            lime: Color::Rgb(101, 173, 95),    // #65ad5f
            teal: Color::Rgb(91, 203, 178),    // #5bcbb2
            blue: Color::Rgb(73, 147, 198),    // #4993c6
            violet: Color::Rgb(143, 99, 204),  // #8f63cc
        },
    },
    ThemePreset {
        name: "dracula",
        palette: Palette {
            bg: Color::Rgb(40, 42, 54),        // #282a36
            mid_bg: Color::Rgb(33, 34, 44),    // #21222c
            light_bg: Color::Rgb(68, 71, 90),  // #44475a
            dark_grey: Color::Rgb(68, 71, 90), // #44475a
            grey: Color::Rgb(98, 114, 164),    // #6272a4
            fg: Color::Rgb(248, 248, 242),     // #f8f8f2
            beige: Color::Rgb(248, 248, 242),  // #f8f8f2
            red: Color::Rgb(255, 85, 85),      // #ff5555
            pink: Color::Rgb(255, 121, 198),   // #ff79c6
            orange: Color::Rgb(255, 184, 108), // #ffb86c
            yellow: Color::Rgb(241, 250, 140), // #f1fa8c
            lime: Color::Rgb(80, 250, 123),    // #50fa7b
            teal: Color::Rgb(139, 233, 253),   // #8be9fd
            blue: Color::Rgb(139, 233, 253),   // #8be9fd
            violet: Color::Rgb(189, 147, 249), // #bd93f9
        },
    },
];

pub fn hex_to_rgb(spec: &str) -> Option<Color> {
    let s = spec.trim();
    let hex = s.strip_prefix('#').unwrap_or(s);
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let rgb = u32::from_str_radix(hex, 16).ok()?;
    Some(Color::Rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8))
}

pub fn border_type(rounded: bool) -> ratatui::widgets::BorderType {
    if rounded {
        ratatui::widgets::BorderType::Rounded
    } else {
        ratatui::widgets::BorderType::Plain
    }
}
