use std::slice::Iter;
use nmrs::{EapMethod, EapOptions, Network, Phase2};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    widgets::Paragraph,
};

use crate::ui::{
    input::Input,
    popup::{self, PopupConfig},
};


#[derive(Debug, Clone, PartialEq)]
pub enum EapFields {
    Username,
    Password,
    Method,
    Phase2,
}

impl EapFields {
    pub fn iterator() -> Iter<'static, Self> {
        [Self::Username, Self::Password, Self::Method, Self::Phase2].iter()
    }

    pub fn is_text(&self) -> bool {
        matches!(self, Self::Username | Self::Password)
    }
}

#[derive(Debug, Clone)]
pub struct Enterprise {
    pub network: Network,
    pub input: Input,
    pub username: String,
    pub password: String,
    pub method: EapMethod,
    pub phase2: Phase2,
    pub active_field: EapFields,
}

impl Enterprise {
    pub fn new(network: Network) -> Self {
        Self {
            network,
            input: Input {
                hidden: false, // username starts visible
                ..Input::new()
            },
            username: String::new(),
            password: String::new(),
            method: EapMethod::Peap,
            phase2: Phase2::Mschapv2,
            active_field: EapFields::Username,
        }
    }

    pub fn next_field(&mut self) {
        self.active_field = match self.active_field {
            EapFields::Username => {
                self.username = self.input.value.clone();
                self.input.set(self.password.clone(), true);
                EapFields::Password
            }
            EapFields::Password => {
                self.password = self.input.value.clone();
                self.input.clear();
                self.input.hidden = false;
                EapFields::Method
            }
            EapFields::Method => EapFields::Phase2,
            EapFields::Phase2 => return error!("There is no next field"),
        };
    }

    pub fn prev_field(&mut self) {
        self.active_field = match self.active_field {
            EapFields::Username => return error!("There is no previous field"),
            EapFields::Password => {
                self.password = self.input.value.clone();
                self.input.set(self.username.clone(), false);
                EapFields::Username
            }
            EapFields::Method => {
                self.input.set(self.password.clone(), true);
                EapFields::Password
            }
            EapFields::Phase2 => EapFields::Method,
        };
    }

    pub fn toggle_option(&mut self) {
        match self.active_field {
            EapFields::Method => {
                self.method = match self.method {
                    EapMethod::Peap => EapMethod::Ttls,
                    _ => EapMethod::Peap,
                };
            }
            EapFields::Phase2 => {
                self.phase2 = match self.phase2 {
                    Phase2::Mschapv2 => Phase2::Pap,
                    _ => Phase2::Mschapv2,
                };
            }
            EapFields::Username | EapFields::Password => {}
        }
    }

    pub fn options(&self) -> EapOptions {
        EapOptions::new(&self.username, &self.password)
            .with_method(self.method.clone())
            .with_phase2(self.phase2.clone())
            .with_system_ca_certs(true)
    }
}

pub fn draw(
    f: &mut Frame,
    config: &PopupConfig,
    enterprise: &Enterprise,
) -> anyhow::Result<()> {
    let Enterprise {
        network,
        input,
        username,
        password,
        method,
        phase2,
        active_field,
    } = enterprise;
    let rect = popup::draw_frame(f, config, "Enter credentials for ", &network.ssid);
    if rect.height < 5 || rect.width < 6 {
        anyhow::bail!(
            "Window is too small to display popup ({}x{})",
            rect.width,
            rect.height
        );
    }

    let mut y_offset = rect.y + 3;
    let max_y = rect.y + rect.height.saturating_sub(1);
    for field in EapFields::iterator() {
        if y_offset >= max_y {
            anyhow::bail!(
                "Window is too small to display popup ({}x{})",
                rect.width,
                rect.height
            );
        }
        let field_area = Rect::new(rect.x + 1, y_offset, rect.width.saturating_sub(2), 1);
        let is_active = field == active_field;

        let field_chunks = if field.is_text() {
            Layout::horizontal([
                Constraint::Length(10), // Input title
                Constraint::Fill(1),    // input
                Constraint::Length(4),  // eye icon
            ])
            .split(field_area)
        } else {
            Layout::horizontal([
                Constraint::Length(10), // Input title
                Constraint::Fill(1),    // selector
            ])
            .split(field_area)
        };

        let (label, raw) = match field {
            EapFields::Username => (
                "Username:",
                if is_active {
                    input.value.as_str()
                } else {
                    username.as_str()
                },
            ),
            EapFields::Password => (
                "Password:",
                if is_active {
                    input.value.as_str()
                } else {
                    password.as_str()
                },
            ),
            EapFields::Method => (
                "Method:",
                match method {
                    EapMethod::Peap => "PEAP",
                    EapMethod::Ttls => "TTLS",
                    _ => "Other",
                },
            ),
            EapFields::Phase2 => (
                "Phase 2:",
                match phase2 {
                    Phase2::Mschapv2 => "MSCHAPv2",
                    Phase2::Pap => "PAP",
                    _ => "Other",
                },
            ),
        };

        let mask = *field == EapFields::Password && (!is_active || input.hidden);
        let display = if mask {
            "*".repeat(raw.chars().count())
        } else {
            raw.to_string()
        };
        let value = popup::scroll_tail(&display, field_chunks[1].width);

        let label_style = if is_active {
            Style::new().yellow().bold()
        } else {
            Style::new()
        };
        f.render_widget(Paragraph::new(label).style(label_style), field_chunks[0]);

        let input_widget = if field.is_text() {
            Paragraph::new(value).style(Style::new().on_dark_gray())
        } else {
            Paragraph::new(format!("◀ {:^10} ▶ ", value))
                .style(Style::new().green())
                .centered()
        };
        f.render_widget(input_widget, field_chunks[1]);

        if field.is_text() {
            let icon = if *field == EapFields::Password {
                if input.hidden { " 󰈉  " } else { " 󰈈   " }
            } else {
                "     "
            };
            f.render_widget(
                Paragraph::new(icon).style(Style::new().green()),
                field_chunks[2],
            );
        }

        if is_active && field.is_text() {
            popup::set_input_cursor(f, field_chunks[1], input.cx);
        }

        y_offset += 2;
    }
    Ok(())
}
