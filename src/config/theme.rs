use ratatui::style::Color;

#[derive(Debug, Clone)]
pub struct Theme {
    pub name: String,
    pub bg_primary: Color,
    pub bg_secondary: Color,
    pub bg_tertiary: Color,
    pub fg_primary: Color,
    pub fg_secondary: Color,
    pub fg_muted: Color,
    pub accent: Color,
    pub accent_secondary: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub info: Color,
    pub border_active: Color,
    pub border_inactive: Color,
    pub selection: Color,
    pub mention_highlight: Color,
    pub unread_badge: Color,
    pub online: Color,
    pub idle: Color,
    pub busy: Color,
    pub offline: Color,
}

impl Theme {
    pub fn catppuccin_mocha() -> Self {
        Self {
            name: "Catppuccin Mocha".to_string(),
            bg_primary: Color::Rgb(30, 30, 46),           // Base
            bg_secondary: Color::Rgb(24, 24, 37),         // Mantle
            bg_tertiary: Color::Rgb(17, 17, 27),          // Crust
            fg_primary: Color::Rgb(205, 214, 244),        // Text
            fg_secondary: Color::Rgb(186, 194, 222),      // Subtext1
            fg_muted: Color::Rgb(108, 112, 134),          // Overlay0
            accent: Color::Rgb(203, 166, 247),            // Mauve
            accent_secondary: Color::Rgb(137, 180, 250),  // Sapphire
            success: Color::Rgb(166, 227, 161),           // Green
            warning: Color::Rgb(249, 226, 175),           // Yellow
            error: Color::Rgb(243, 139, 168),             // Red
            info: Color::Rgb(137, 220, 235),              // Sky
            border_active: Color::Rgb(203, 166, 247),     // Mauve
            border_inactive: Color::Rgb(69, 71, 90),      // Surface1
            selection: Color::Rgb(88, 91, 112),           // Surface2
            mention_highlight: Color::Rgb(250, 179, 135), // Peach
            unread_badge: Color::Rgb(243, 139, 168),      // Red
            online: Color::Rgb(166, 227, 161),            // Green
            idle: Color::Rgb(249, 226, 175),              // Yellow
            busy: Color::Rgb(243, 139, 168),              // Red
            offline: Color::Rgb(108, 112, 134),           // Overlay0
        }
    }

    pub fn tokyo_night() -> Self {
        Self {
            name: "Tokyo Night".to_string(),
            bg_primary: Color::Rgb(26, 27, 38),
            bg_secondary: Color::Rgb(22, 22, 30),
            bg_tertiary: Color::Rgb(15, 15, 20),
            fg_primary: Color::Rgb(192, 202, 245),
            fg_secondary: Color::Rgb(169, 177, 214),
            fg_muted: Color::Rgb(86, 95, 137),
            accent: Color::Rgb(122, 162, 247),
            accent_secondary: Color::Rgb(187, 154, 247),
            success: Color::Rgb(158, 206, 106),
            warning: Color::Rgb(224, 175, 104),
            error: Color::Rgb(247, 118, 142),
            info: Color::Rgb(125, 207, 255),
            border_active: Color::Rgb(122, 162, 247),
            border_inactive: Color::Rgb(65, 72, 104),
            selection: Color::Rgb(51, 70, 124),
            mention_highlight: Color::Rgb(255, 158, 100),
            unread_badge: Color::Rgb(247, 118, 142),
            online: Color::Rgb(158, 206, 106),
            idle: Color::Rgb(224, 175, 104),
            busy: Color::Rgb(247, 118, 142),
            offline: Color::Rgb(86, 95, 137),
        }
    }

    pub fn get_theme(name: &str) -> Self {
        match name.to_lowercase().as_str() {
            "tokyo_night" => Self::tokyo_night(),
            _ => Self::catppuccin_mocha(),
        }
    }
}
