use ratatui::style::Color;

pub struct Theme {
    pub background: Color,
    pub foreground: Color,
    pub primary: Color,
    pub secondary: Color,
    pub accent: Color,
    pub error: Color,
    pub warning: Color,
    pub highlight_bg: Color,
}

impl Theme {
    pub fn cyberpunk() -> Self {
        Self {
            background: Color::Reset, // Use terminal default
            foreground: Color::White,
            primary: Color::Cyan,          // High contrast cyan
            secondary: Color::Magenta,     // High contrast magenta
            accent: Color::LightGreen,     // Neon Green alternative
            error: Color::LightRed,        // Neon Red alternative
            warning: Color::Yellow,        // Yellow
            highlight_bg: Color::DarkGray, // Visible on all terminals
        }
    }
}
