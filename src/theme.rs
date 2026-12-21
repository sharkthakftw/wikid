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
    ThemePreset {
        name: "nord",
        palette: Palette {
            bg: Color::Rgb(46, 52, 64),         // #2e3440
            mid_bg: Color::Rgb(59, 66, 82),     // #3b4252
            light_bg: Color::Rgb(67, 76, 94),   // #434c5e
            dark_grey: Color::Rgb(76, 86, 106), // #4c566a
            grey: Color::Rgb(129, 161, 193),    // #81a1c1
            fg: Color::Rgb(216, 222, 233),      // #d8dee9
            beige: Color::Rgb(229, 233, 240),   // #e5e9f0
            red: Color::Rgb(191, 97, 106),      // #bf616a
            pink: Color::Rgb(180, 142, 173),    // #b48ead
            orange: Color::Rgb(208, 135, 112),  // #d08770
            yellow: Color::Rgb(235, 203, 139),  // #ebcb8b
            lime: Color::Rgb(163, 190, 140),    // #a3be8c
            teal: Color::Rgb(143, 188, 187),    // #8fbcbb
            blue: Color::Rgb(136, 192, 208),    // #88c0d0
            violet: Color::Rgb(180, 142, 173),  // #b48ead
        },
    },
    ThemePreset {
        name: "gruvbox-dark",
        palette: Palette {
            bg: Color::Rgb(40, 40, 40),        // #282828
            mid_bg: Color::Rgb(50, 48, 47),    // #32302f
            light_bg: Color::Rgb(60, 56, 54),  // #3c3836
            dark_grey: Color::Rgb(80, 73, 69), // #504945
            grey: Color::Rgb(146, 131, 116),   // #928374
            fg: Color::Rgb(235, 219, 178),     // #ebdbb2
            beige: Color::Rgb(213, 196, 161),  // #d5c4a1
            red: Color::Rgb(251, 73, 52),      // #fb4934
            pink: Color::Rgb(211, 134, 155),   // #d3869b
            orange: Color::Rgb(254, 128, 25),  // #fe8019
            yellow: Color::Rgb(250, 189, 47),  // #fabd2f
            lime: Color::Rgb(184, 187, 38),    // #b8bb26
            teal: Color::Rgb(142, 192, 124),   // #8ec07c
            blue: Color::Rgb(131, 165, 152),   // #83a598
            violet: Color::Rgb(177, 98, 134),  // #b16286
        },
    },
    ThemePreset {
        name: "catppuccin-frappe",
        palette: Palette {
            bg: Color::Rgb(48, 52, 70),         // #303446
            mid_bg: Color::Rgb(41, 44, 60),     // #292c3c
            light_bg: Color::Rgb(65, 69, 89),   // #414559
            dark_grey: Color::Rgb(81, 87, 109), // #51576d
            grey: Color::Rgb(165, 173, 206),    // #a5adce
            fg: Color::Rgb(198, 208, 245),      // #c6d0f5
            beige: Color::Rgb(242, 213, 207),   // #f2d5cf
            red: Color::Rgb(231, 130, 132),     // #e78284
            pink: Color::Rgb(244, 184, 228),    // #f4b8e4
            orange: Color::Rgb(239, 159, 118),  // #ef9f76
            yellow: Color::Rgb(229, 200, 144),  // #e5c890
            lime: Color::Rgb(166, 209, 137),    // #a6d189
            teal: Color::Rgb(129, 200, 190),    // #81c8be
            blue: Color::Rgb(140, 170, 238),    // #8caaee
            violet: Color::Rgb(202, 158, 230),  // #ca9ee6
        },
    },
    ThemePreset {
        name: "catppuccin-macchiato",
        palette: Palette {
            bg: Color::Rgb(36, 39, 58),         // #24273a
            mid_bg: Color::Rgb(30, 32, 48),     // #1e2030
            light_bg: Color::Rgb(54, 58, 79),   // #363a4f
            dark_grey: Color::Rgb(73, 77, 100), // #494d64
            grey: Color::Rgb(147, 154, 183),    // #939ab7
            fg: Color::Rgb(202, 211, 245),      // #cad3f5
            beige: Color::Rgb(244, 219, 214),   // #f4dbd6
            red: Color::Rgb(237, 135, 150),     // #ed8796
            pink: Color::Rgb(245, 189, 230),    // #f5bde6
            orange: Color::Rgb(245, 169, 127),  // #f5a97f
            yellow: Color::Rgb(238, 212, 159),  // #eed49f
            lime: Color::Rgb(166, 218, 149),    // #a6da95
            teal: Color::Rgb(139, 213, 202),    // #8bd5ca
            blue: Color::Rgb(138, 173, 244),    // #8aadf4
            violet: Color::Rgb(198, 160, 246),  // #c6a0f6
        },
    },
    ThemePreset {
        name: "catppuccin-mocha",
        palette: Palette {
            bg: Color::Rgb(30, 30, 46),        // #1e1e2e
            mid_bg: Color::Rgb(24, 24, 37),    // #181825
            light_bg: Color::Rgb(49, 50, 68),  // #313244
            dark_grey: Color::Rgb(69, 71, 90), // #45475a
            grey: Color::Rgb(147, 153, 178),   // #9399b2
            fg: Color::Rgb(205, 214, 244),     // #cdd6f4
            beige: Color::Rgb(245, 224, 220),  // #f5e0dc
            red: Color::Rgb(243, 139, 168),    // #f38ba8
            pink: Color::Rgb(245, 194, 231),   // #f5c2e7
            orange: Color::Rgb(250, 179, 135), // #fab387
            yellow: Color::Rgb(249, 226, 175), // #f9e2af
            lime: Color::Rgb(166, 227, 161),   // #a6e3a1
            teal: Color::Rgb(148, 226, 213),   // #94e2d5
            blue: Color::Rgb(137, 180, 250),   // #89b4fa
            violet: Color::Rgb(203, 166, 247), // #cba6f7
        },
    },
    ThemePreset {
        name: "tokyo-night",
        palette: Palette {
            bg: Color::Rgb(26, 27, 38),        // #1a1b26
            mid_bg: Color::Rgb(22, 22, 30),    // #16161e
            light_bg: Color::Rgb(41, 46, 66),  // #292e42
            dark_grey: Color::Rgb(59, 66, 97), // #3b4261
            grey: Color::Rgb(115, 122, 162),   // #737aa2
            fg: Color::Rgb(192, 202, 245),     // #c0caf5
            beige: Color::Rgb(169, 177, 214),  // #a9b1d6
            red: Color::Rgb(247, 118, 142),    // #f7768e
            pink: Color::Rgb(187, 154, 247),   // #bb9af7
            orange: Color::Rgb(255, 158, 100), // #ff9e64
            yellow: Color::Rgb(224, 175, 104), // #e0af68
            lime: Color::Rgb(158, 206, 106),   // #9ece6a
            teal: Color::Rgb(115, 218, 202),   // #73daca
            blue: Color::Rgb(122, 162, 247),   // #7aa2f7
            violet: Color::Rgb(157, 124, 216), // #9d7cd8
        },
    },
    ThemePreset {
        name: "tokyo-night-storm",
        palette: Palette {
            bg: Color::Rgb(36, 40, 59),        // #24283b
            mid_bg: Color::Rgb(31, 35, 53),    // #1f2335
            light_bg: Color::Rgb(41, 46, 66),  // #292e42
            dark_grey: Color::Rgb(59, 66, 97), // #3b4261
            grey: Color::Rgb(115, 122, 162),   // #737aa2
            fg: Color::Rgb(192, 202, 245),     // #c0caf5
            beige: Color::Rgb(169, 177, 214),  // #a9b1d6
            red: Color::Rgb(247, 118, 142),    // #f7768e
            pink: Color::Rgb(187, 154, 247),   // #bb9af7
            orange: Color::Rgb(255, 158, 100), // #ff9e64
            yellow: Color::Rgb(224, 175, 104), // #e0af68
            lime: Color::Rgb(158, 206, 106),   // #9ece6a
            teal: Color::Rgb(115, 218, 202),   // #73daca
            blue: Color::Rgb(122, 162, 247),   // #7aa2f7
            violet: Color::Rgb(157, 124, 216), // #9d7cd8
        },
    },
    ThemePreset {
        name: "tokyo-night-moon",
        palette: Palette {
            bg: Color::Rgb(34, 36, 54),        // #222436
            mid_bg: Color::Rgb(30, 32, 48),    // #1e2030
            light_bg: Color::Rgb(47, 51, 77),  // #2f334d
            dark_grey: Color::Rgb(59, 66, 97), // #3b4261
            grey: Color::Rgb(130, 139, 184),   // #828bb8
            fg: Color::Rgb(200, 211, 245),     // #c8d3f5
            beige: Color::Rgb(130, 139, 184),  // #828bb8
            red: Color::Rgb(255, 117, 127),    // #ff757f
            pink: Color::Rgb(192, 153, 255),   // #c099ff
            orange: Color::Rgb(255, 150, 108), // #ff966c
            yellow: Color::Rgb(255, 199, 119), // #ffc777
            lime: Color::Rgb(195, 232, 141),   // #c3e88d
            teal: Color::Rgb(79, 214, 190),    // #4fd6be
            blue: Color::Rgb(130, 170, 255),   // #82aaff
            violet: Color::Rgb(252, 167, 234), // #fca7ea
        },
    },
    ThemePreset {
        name: "kanagawa-wave",
        palette: Palette {
            bg: Color::Rgb(31, 31, 40),        // #1f1f28
            mid_bg: Color::Rgb(24, 24, 32),    // #181820
            light_bg: Color::Rgb(42, 42, 55),  // #2a2a37
            dark_grey: Color::Rgb(54, 54, 70), // #363646
            grey: Color::Rgb(114, 113, 105),   // #727169
            fg: Color::Rgb(220, 215, 186),     // #dcd7ba
            beige: Color::Rgb(200, 192, 147),  // #c8c093
            red: Color::Rgb(255, 93, 98),      // #ff5d62
            pink: Color::Rgb(210, 126, 153),   // #d27e99
            orange: Color::Rgb(255, 160, 102), // #ffa066
            yellow: Color::Rgb(230, 195, 132), // #e6c384
            lime: Color::Rgb(152, 187, 108),   // #98bb6c
            teal: Color::Rgb(122, 168, 159),   // #7aa89f
            blue: Color::Rgb(126, 156, 216),   // #7e9cd8
            violet: Color::Rgb(149, 127, 184), // #957fb8
        },
    },
    ThemePreset {
        name: "rose-pine",
        palette: Palette {
            bg: Color::Rgb(25, 23, 36),        // #191724
            mid_bg: Color::Rgb(31, 29, 46),    // #1f1d2e
            light_bg: Color::Rgb(38, 35, 58),  // #26233a
            dark_grey: Color::Rgb(64, 61, 82), // #403d52
            grey: Color::Rgb(144, 140, 170),   // #908caa
            fg: Color::Rgb(224, 222, 244),     // #e0def4
            beige: Color::Rgb(235, 188, 186),  // #ebbcba
            red: Color::Rgb(235, 111, 146),    // #eb6f92
            pink: Color::Rgb(235, 188, 186),   // #ebbcba
            orange: Color::Rgb(246, 193, 119), // #f6c177
            yellow: Color::Rgb(246, 193, 119), // #f6c177
            lime: Color::Rgb(149, 177, 172),   // #95b1ac
            teal: Color::Rgb(156, 207, 216),   // #9ccfd8
            blue: Color::Rgb(49, 116, 143),    // #31748f
            violet: Color::Rgb(196, 167, 231), // #c4a7e7
        },
    },
    ThemePreset {
        name: "oxocarbon",
        palette: Palette {
            bg: Color::Rgb(22, 22, 22),        // #161616
            mid_bg: Color::Rgb(38, 38, 38),    // #262626
            light_bg: Color::Rgb(57, 57, 57),  // #393939
            dark_grey: Color::Rgb(82, 82, 82), // #525252
            grey: Color::Rgb(221, 225, 230),   // #dde1e6
            fg: Color::Rgb(242, 244, 248),     // #f2f4f8
            beige: Color::Rgb(221, 225, 230),  // #dde1e6
            red: Color::Rgb(238, 83, 150),     // #ee5396
            pink: Color::Rgb(255, 126, 182),   // #ff7eb6
            orange: Color::Rgb(255, 126, 182), // #ff7eb6
            yellow: Color::Rgb(130, 207, 255), // #82cfff
            lime: Color::Rgb(66, 190, 101),    // #42be65
            teal: Color::Rgb(61, 219, 217),    // #3ddbd9
            blue: Color::Rgb(51, 177, 255),    // #33b1ff
            violet: Color::Rgb(190, 149, 255), // #be95ff
        },
    },
    ThemePreset {
        name: "gruber-darker",
        palette: Palette {
            bg: Color::Rgb(24, 24, 24),        // #181818
            mid_bg: Color::Rgb(16, 16, 16),    // #101010
            light_bg: Color::Rgb(40, 40, 40),  // #282828
            dark_grey: Color::Rgb(69, 61, 65), // #453d41
            grey: Color::Rgb(72, 72, 72),      // #484848
            fg: Color::Rgb(228, 228, 239),     // #e4e4ef
            beige: Color::Rgb(149, 169, 159),  // #95a99f
            red: Color::Rgb(199, 60, 63),      // #c73c3f
            pink: Color::Rgb(255, 79, 88),     // #ff4f58
            orange: Color::Rgb(204, 140, 60),  // #cc8c3c
            yellow: Color::Rgb(255, 221, 51),  // #ffdd33
            lime: Color::Rgb(115, 201, 54),    // #73c936
            teal: Color::Rgb(86, 95, 115),     // #565f73
            blue: Color::Rgb(150, 166, 200),   // #96a6c8
            violet: Color::Rgb(158, 149, 199), // #9e95c7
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
