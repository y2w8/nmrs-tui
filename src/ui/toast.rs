use std::{borrow::Cow, time::Duration};

use ratatui::{
    Frame,
    layout::Alignment,
    text::Line,
    widgets::{Block, Paragraph},
};
use serde::{Deserialize, Serialize};

use crate::ui::{
    area::{Border, Position},
    margin::Margin,
    popup::{PopupConfig, Popups},
    style_config::StyleConfig,
};

#[derive(Clone)]
pub struct Toast {
    pub title: Cow<'static, str>,
    pub msg: Cow<'static, str>,
    pub urgency: Urgency,
    pub duration: Duration,
}

#[derive(Deserialize, Serialize)]
pub struct ToastConfig {
    #[serde(default = "default_normal")]
    normal: UrgencyConfig,
    #[serde(default = "default_success")]
    success: UrgencyConfig,
    #[serde(default = "default_warning")]
    warning: UrgencyConfig,
    #[serde(default = "default_critical")]
    critical: UrgencyConfig,
    #[serde(default)]
    position: Position,
    #[serde(default)]
    margin: Margin,
}

fn default_normal() -> UrgencyConfig {
    crate::config::Config::default().ui.toast.normal
}
fn default_success() -> UrgencyConfig {
    crate::config::Config::default().ui.toast.success
}
fn default_warning() -> UrgencyConfig {
    crate::config::Config::default().ui.toast.warning
}
fn default_critical() -> UrgencyConfig {
    crate::config::Config::default().ui.toast.critical
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(dead_code)]
pub enum Urgency {
    Normal,
    Success,
    Warning,
    Critical,
}

#[derive(Deserialize, Serialize)]
pub struct UrgencyConfig {
    default_title: String,
    title_style: StyleConfig,
    border: Border,
    default_duration_secs: f32,
}

impl ToastConfig {
    fn urgency(&self, urgency: Urgency) -> &UrgencyConfig {
        match urgency {
            Urgency::Normal => &self.normal,
            Urgency::Success => &self.success,
            Urgency::Warning => &self.warning,
            Urgency::Critical => &self.critical,
        }
    }
}

impl Toast {
    pub fn new<T>(
        config: &ToastConfig,
        title: Option<T>,
        msg: T,
        urgency: Urgency,
        duration: Option<f32>,
    ) -> Self
    where
        T: Into<Cow<'static, str>>,
    {
        let urgency_config = config.urgency(urgency);

        let title: Cow<'static, str> = match title {
            Some(t) => t.into(),
            None => urgency_config.default_title.clone().into(),
        };

        Self {
            title,
            msg: msg.into(),
            urgency,
            duration: Duration::from_secs_f32(
                duration.unwrap_or(urgency_config.default_duration_secs),
            ),
        }
    }
}

pub fn draw(f: &mut Frame, config: &ToastConfig, toasts: &[Toast]) {
    let visible_height = f.area().height;

    for (index, toast) in toasts.iter().enumerate() {
        let top_margin = config.margin.top + (index as u16 * 4);
        if top_margin >= visible_height.saturating_sub(4) {
            break;
        };

        let area = Popups::rect(
            f,
            &PopupConfig {
                width: 4 + toast.msg.chars().count() as u16, // 4 = borders(2) + padding(2)
                height: 4,                                   // 4 = borders(2) + title(1) + msg(1)
                position: config.position,
                margin: Margin {
                    top: top_margin,
                    bottom: config.margin.bottom,
                    left: config.margin.left,
                    right: config.margin.right,
                },
            },
        );

        let urgency_config = config.urgency(toast.urgency);

        let title = Line::raw(toast.title.as_ref())
            .style(urgency_config.title_style.format().unwrap_or_default())
            .alignment(Alignment::Center);
        let msg = Line::raw(toast.msg.as_ref()).alignment(Alignment::Center);

        let block = Block::bordered()
            .border_style(
                urgency_config
                    .border
                    .style_normal
                    .format()
                    .unwrap_or_default(),
            )
            .border_type(urgency_config.border.type_normal);
        f.render_widget(Paragraph::new(vec![title, msg]).block(block), area);
    }
}
