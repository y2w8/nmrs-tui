pub mod enterprise;
pub mod password;

pub use enterprise::*;

use nmrs::Network;
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{self, Block, BorderType, Paragraph},
};
use serde::{Deserialize, Serialize};

use crate::{
    action::{Action, ActionHandler},
    app::Focus,
    ui::{
        Theme,
        area::{self, Position},
        input::Input,
        margin::Margin,
    },
};

#[derive(Debug, Clone)]
pub enum Popups {
    Password(Input, Box<Network>),
    Enterprise(Box<Enterprise>),
}

impl Popups {
    pub fn open(self, action: &ActionHandler) {
        action.send(Action::SetFocus(Focus::Popup(self)));
    }

    pub fn close(&self, action: &ActionHandler, last_focus: Focus) {
        action.send(Action::SetFocus(last_focus));
    }

    pub fn rect(f: &mut Frame, config: &PopupConfig) -> Rect {
        let area = area::anchor_rect(
            f.area(),
            config.width,
            config.height,
            config.position,
            config.margin,
        );
        f.render_widget(widgets::Clear, area); // Clear the area behind it
        area
    }

    pub fn draw(&self, f: &mut Frame, theme: &Theme) -> anyhow::Result<()> {
        match self {
            Self::Password(input, network) => {
                password::draw(f, &theme.password_popup, input, network)
            }
            Self::Enterprise(enterprise) => enterprise::draw(f, &theme.eap_popup, enterprise),
        }
    }
}

pub fn draw_frame(f: &mut Frame, config: &PopupConfig, prompt: &str, ssid: &str) -> Rect {
    let rect = Popups::rect(f, config);
    let block = Block::bordered()
        .border_style(Style::default().green().bold())
        .border_type(BorderType::Thick);
    let title = Line::from(vec![
        Span::raw(prompt),
        Span::styled(ssid, Style::new().bold()),
    ])
    .alignment(Alignment::Center);

    f.render_widget(Paragraph::new(title).block(block), rect);
    rect
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct PopupConfig {
    pub width: u16,
    pub height: u16,
    pub position: Position,
    pub margin: Margin,
}

impl Default for PopupConfig {
    fn default() -> Self {
        Self {
            width: 60,
            height: 7,
            position: Position::default(),
            margin: Margin::default(),
        }
    }
}
