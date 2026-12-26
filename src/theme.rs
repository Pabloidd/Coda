use ratatui::style::Color;
use serde::{Deserialize, Serialize};

/// `forest` and `dawn` stay as config keys so existing setups keep loading.
/// Each surface is one flat color: a per-row gradient turns into stripes in a terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// Adwaita dark with the green accent. Config key: `forest`.
    #[default]
    Forest,
    /// Light glass on a cool slate canvas. Config key: `dawn`.
    Dawn,
    Nord,
    Dracula,
    Gruvbox,
    Solarized,
    Ocean,
    Ember,
    Paper,
    Mono,
    Gray,
}

impl Theme {
    pub const ALL: [Theme; 11] = [
        Self::Forest,
        Self::Dawn,
        Self::Nord,
        Self::Dracula,
        Self::Gruvbox,
        Self::Solarized,
        Self::Ocean,
        Self::Ember,
        Self::Paper,
        Self::Mono,
        Self::Gray,
    ];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|t| *t == self).unwrap_or(0)
    }

    pub fn from_index(index: usize) -> Self {
        Self::ALL[index % Self::ALL.len()]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Forest => "green",
            Self::Dawn => "light",
            Self::Nord => "nord",
            Self::Dracula => "dracula",
            Self::Gruvbox => "gruvbox",
            Self::Solarized => "solarized",
            Self::Ocean => "ocean",
            Self::Ember => "ember",
            Self::Paper => "paper",
            Self::Mono => "mono",
            Self::Gray => "gray",
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            Self::Forest => Palette::forest(),
            Self::Dawn => Palette::dawn(),
            Self::Nord => Palette::nord(),
            Self::Dracula => Palette::dracula(),
            Self::Gruvbox => Palette::gruvbox(),
            Self::Solarized => Palette::solarized(),
            Self::Ocean => Palette::ocean(),
            Self::Ember => Palette::ember(),
            Self::Paper => Palette::paper(),
            Self::Mono => Palette::mono(),
            Self::Gray => Palette::gray(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    /// Field behind the panels.
    pub canvas: Color,
    /// Panel fill. The same color on every row.
    pub panel: Color,
    pub border: Color,
    pub accent: Color,
    pub accent_bright: Color,
    pub muted: Color,
    pub text: Color,
    /// Artist names. A hue of their own, separate from the title color.
    pub artist: Color,
    pub yellow: Color,
    pub red: Color,
    pub sel_bg: Color,
    pub sel_fg: Color,
    pub gauge_track: Color,
    pub badge_fg: Color,
    /// Hairline that stays visible against the panel.
    pub edge: Color,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb(r, g, b)
}

impl Palette {
    /// Adwaita dark neutrals and the system green accent.
    fn forest() -> Self {
        Self {
            canvas: rgb(0x1d, 0x1d, 0x20),
            panel: rgb(0x2e, 0x2e, 0x32),
            border: rgb(0x8d, 0x93, 0x8d),
            accent: rgb(0x26, 0xa2, 0x69),
            accent_bright: rgb(0x8f, 0xf0, 0xa4),
            muted: rgb(0xb8, 0xb8, 0xbc),
            text: rgb(0xff, 0xff, 0xff),
            artist: rgb(0x57, 0xe3, 0x89),
            yellow: rgb(0xe5, 0xa5, 0x0a),
            red: rgb(0xe0, 0x1b, 0x24),
            sel_bg: rgb(0x1a, 0x5c, 0x40),
            sel_fg: rgb(0xff, 0xff, 0xff),
            gauge_track: rgb(0x5c, 0x61, 0x5c),
            badge_fg: rgb(0xff, 0xff, 0xff),
            edge: rgb(0x7a, 0x80, 0x7a),
        }
    }

    fn dawn() -> Self {
        Self {
            canvas: rgb(0xd4, 0xdb, 0xe6),
            panel: rgb(0xf3, 0xf6, 0xfa),
            border: rgb(0x9a, 0xa8, 0xbc),
            accent: rgb(0x1b, 0x8b, 0xa7),
            accent_bright: rgb(0x0f, 0x6e, 0x86),
            muted: rgb(0x3a, 0x43, 0x52),
            text: rgb(0x1a, 0x1f, 0x2a),
            artist: rgb(0x0b, 0x5c, 0x72),
            yellow: rgb(0x8a, 0x58, 0x10),
            red: rgb(0xb4, 0x3b, 0x32),
            sel_bg: rgb(0xd5, 0xeb, 0xef),
            sel_fg: rgb(0x1a, 0x1f, 0x2a),
            gauge_track: rgb(0x8e, 0x9a, 0xae),
            badge_fg: rgb(0xf7, 0xf8, 0xfb),
            edge: rgb(0x5c, 0x6a, 0x80),
        }
    }

    fn nord() -> Self {
        Self {
            canvas: rgb(0x2e, 0x34, 0x40),
            panel: rgb(0x3b, 0x42, 0x52),
            border: rgb(0x81, 0x8c, 0xa0),
            accent: rgb(0x88, 0xc0, 0xd0),
            accent_bright: rgb(0x8f, 0xbc, 0xbb),
            muted: rgb(0xd8, 0xde, 0xe9),
            text: rgb(0xec, 0xef, 0xf4),
            artist: rgb(0xa3, 0xbe, 0x8c),
            yellow: rgb(0xeb, 0xcb, 0x8b),
            red: rgb(0xbf, 0x61, 0x6a),
            sel_bg: rgb(0x43, 0x4c, 0x5e),
            sel_fg: rgb(0xec, 0xef, 0xf4),
            gauge_track: rgb(0x4c, 0x56, 0x6a),
            badge_fg: rgb(0x2e, 0x34, 0x40),
            edge: rgb(0x61, 0x6e, 0x88),
        }
    }

    fn dracula() -> Self {
        Self {
            canvas: rgb(0x21, 0x22, 0x2c),
            panel: rgb(0x28, 0x2a, 0x36),
            border: rgb(0x62, 0x72, 0xa4),
            accent: rgb(0xbd, 0x93, 0xf9),
            accent_bright: rgb(0xff, 0x79, 0xc6),
            muted: rgb(0xcf, 0xcf, 0xe6),
            text: rgb(0xf8, 0xf8, 0xf2),
            artist: rgb(0x8b, 0xe9, 0xfd),
            yellow: rgb(0xf1, 0xfa, 0x8c),
            red: rgb(0xff, 0x55, 0x55),
            sel_bg: rgb(0x44, 0x47, 0x5a),
            sel_fg: rgb(0xf8, 0xf8, 0xf2),
            gauge_track: rgb(0x62, 0x72, 0xa4),
            badge_fg: rgb(0x28, 0x2a, 0x36),
            edge: rgb(0x62, 0x72, 0xa4),
        }
    }

    fn gruvbox() -> Self {
        Self {
            canvas: rgb(0x1d, 0x20, 0x21),
            panel: rgb(0x28, 0x28, 0x28),
            border: rgb(0xa8, 0x99, 0x84),
            accent: rgb(0xd7, 0x99, 0x21),
            accent_bright: rgb(0xfa, 0xbd, 0x2f),
            muted: rgb(0xd5, 0xc4, 0xa1),
            text: rgb(0xeb, 0xdb, 0xb2),
            artist: rgb(0xb8, 0xbb, 0x26),
            yellow: rgb(0xfa, 0xbd, 0x2f),
            red: rgb(0xfb, 0x49, 0x34),
            sel_bg: rgb(0x3c, 0x38, 0x36),
            sel_fg: rgb(0xfb, 0xf1, 0xc7),
            gauge_track: rgb(0x66, 0x5c, 0x54),
            badge_fg: rgb(0x1d, 0x20, 0x21),
            edge: rgb(0x7c, 0x6f, 0x64),
        }
    }

    fn solarized() -> Self {
        Self {
            canvas: rgb(0x00, 0x2b, 0x36),
            panel: rgb(0x07, 0x36, 0x42),
            border: rgb(0x58, 0x6e, 0x75),
            accent: rgb(0x26, 0x8b, 0xd2),
            accent_bright: rgb(0x2a, 0xa1, 0x98),
            muted: rgb(0x93, 0xa1, 0xa1),
            text: rgb(0xee, 0xe8, 0xd5),
            artist: rgb(0x85, 0x99, 0x00),
            yellow: rgb(0xb5, 0x89, 0x00),
            red: rgb(0xdc, 0x32, 0x2f),
            sel_bg: rgb(0x0a, 0x4a, 0x5c),
            sel_fg: rgb(0xfd, 0xf6, 0xe3),
            gauge_track: rgb(0x58, 0x6e, 0x75),
            badge_fg: rgb(0x00, 0x2b, 0x36),
            edge: rgb(0x65, 0x7b, 0x83),
        }
    }

    fn ocean() -> Self {
        Self {
            canvas: rgb(0x0b, 0x1c, 0x24),
            panel: rgb(0x12, 0x30, 0x3c),
            border: rgb(0x7a, 0xa2, 0xb4),
            accent: rgb(0x3d, 0x9e, 0xc4),
            accent_bright: rgb(0x7f, 0xd4, 0xea),
            muted: rgb(0xb7, 0xcd, 0xd6),
            text: rgb(0xf2, 0xf7, 0xf8),
            artist: rgb(0x6e, 0xc8, 0xb0),
            yellow: rgb(0xe0, 0xb1, 0x5a),
            red: rgb(0xe0, 0x70, 0x70),
            sel_bg: rgb(0x1a, 0x4a, 0x5c),
            sel_fg: rgb(0xf2, 0xf7, 0xf8),
            gauge_track: rgb(0x3a, 0x5c, 0x68),
            badge_fg: rgb(0x0b, 0x1c, 0x24),
            edge: rgb(0x5a, 0x84, 0x94),
        }
    }

    fn ember() -> Self {
        Self {
            canvas: rgb(0x1c, 0x14, 0x12),
            panel: rgb(0x2a, 0x1e, 0x1a),
            border: rgb(0xc4, 0xa0, 0x90),
            accent: rgb(0xe0, 0x7a, 0x3d),
            accent_bright: rgb(0xf0, 0xb2, 0x7a),
            muted: rgb(0xd7, 0xc4, 0xb8),
            text: rgb(0xf6, 0xef, 0xe9),
            artist: rgb(0xd4, 0xa5, 0x74),
            yellow: rgb(0xe6, 0xb1, 0x5a),
            red: rgb(0xe0, 0x60, 0x50),
            sel_bg: rgb(0x4a, 0x2e, 0x24),
            sel_fg: rgb(0xf6, 0xef, 0xe9),
            gauge_track: rgb(0x6a, 0x50, 0x46),
            badge_fg: rgb(0x1c, 0x14, 0x12),
            edge: rgb(0x8a, 0x6a, 0x5c),
        }
    }

    fn paper() -> Self {
        Self {
            canvas: rgb(0xe7, 0xe0, 0xd4),
            panel: rgb(0xf7, 0xf3, 0xea),
            border: rgb(0x8a, 0x7d, 0x6b),
            accent: rgb(0x9a, 0x5b, 0x2e),
            accent_bright: rgb(0x7a, 0x45, 0x20),
            muted: rgb(0x5c, 0x53, 0x48),
            text: rgb(0x2a, 0x24, 0x1c),
            artist: rgb(0x3d, 0x6b, 0x4f),
            yellow: rgb(0x8a, 0x5a, 0x10),
            red: rgb(0xa3, 0x3b, 0x32),
            sel_bg: rgb(0xea, 0xd7, 0xc4),
            sel_fg: rgb(0x2a, 0x24, 0x1c),
            gauge_track: rgb(0xb0, 0xa4, 0x94),
            badge_fg: rgb(0xf7, 0xf3, 0xea),
            edge: rgb(0x6e, 0x62, 0x54),
        }
    }

    fn mono() -> Self {
        Self {
            canvas: rgb(0x14, 0x14, 0x14),
            panel: rgb(0x22, 0x22, 0x22),
            border: rgb(0xb0, 0xb0, 0xb0),
            accent: rgb(0xf0, 0xf0, 0xf0),
            accent_bright: rgb(0xff, 0xff, 0xff),
            muted: rgb(0xa8, 0xa8, 0xa8),
            text: rgb(0xf4, 0xf4, 0xf4),
            artist: rgb(0x7e, 0xd4, 0xea),
            yellow: rgb(0xd4, 0xb4, 0x62),
            red: rgb(0xd4, 0x72, 0x72),
            sel_bg: rgb(0x3c, 0x3c, 0x3c),
            sel_fg: rgb(0xff, 0xff, 0xff),
            gauge_track: rgb(0x5a, 0x5a, 0x5a),
            badge_fg: rgb(0x14, 0x14, 0x14),
            edge: rgb(0x78, 0x78, 0x78),
        }
    }

    /// Cool slate gray. Darker than the rejected mid-gray, lighter than `mono`.
    fn gray() -> Self {
        Self {
            canvas: rgb(0x1b, 0x1e, 0x22),
            panel: rgb(0x2a, 0x2e, 0x33),
            border: rgb(0xb7, 0xc0, 0xc8),
            accent: rgb(0xe6, 0xec, 0xf1),
            accent_bright: rgb(0xf7, 0xfa, 0xfc),
            muted: rgb(0xb8, 0xc0, 0xc8),
            text: rgb(0xf4, 0xf6, 0xf8),
            artist: rgb(0x8e, 0xc8, 0xdc),
            yellow: rgb(0xdc, 0xbc, 0x6e),
            red: rgb(0xdc, 0x7c, 0x7c),
            sel_bg: rgb(0x3e, 0x48, 0x54),
            sel_fg: rgb(0xf7, 0xfa, 0xfc),
            gauge_track: rgb(0x5e, 0x68, 0x72),
            badge_fg: rgb(0x1b, 0x1e, 0x22),
            edge: rgb(0x74, 0x7e, 0x88),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Theme;

    #[test]
    fn at_least_eight_schemes_are_listed() {
        assert!(Theme::ALL.len() >= 8);
        let mut labels: Vec<_> = Theme::ALL.iter().map(|t| t.label()).collect();
        labels.sort_unstable();
        labels.dedup();
        assert_eq!(labels.len(), Theme::ALL.len());
    }

    #[test]
    fn forest_and_dawn_still_load_from_config() {
        #[derive(serde::Deserialize)]
        struct Wrap {
            theme: Theme,
        }
        let forest: Wrap = toml::from_str("theme = \"forest\"").unwrap();
        let dawn: Wrap = toml::from_str("theme = \"dawn\"").unwrap();
        assert_eq!(forest.theme, Theme::Forest);
        assert_eq!(dawn.theme, Theme::Dawn);
    }
}
