use std::str::FromStr;

use ratatui::style::{Color, ParseColorError, Style};
use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct StyleConfig {
    pub fg: Option<String>,
    pub bg: Option<String>,
    pub bold: bool,
    pub italic: bool,
}

impl TryFrom<&StyleConfig> for Style {
    type Error = ParseColorError;

    fn try_from(config: &StyleConfig) -> Result<Self, Self::Error> {
        let mut style = Style::new();
        if let Some(fg_str) = config.fg.as_ref() {
            let color = Color::from_str(fg_str)?;
            style = style.fg(color);
        }

        if let Some(bg_str) = config.bg.as_ref() {
            let color = Color::from_str(bg_str)?;
            style = style.bg(color);
        }

        if config.bold {
            style = style.bold();
        }

        if config.italic {
            style = style.italic();
        }

        Ok(style)
    }
}
