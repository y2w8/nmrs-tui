use crossterm::event::{KeyCode, KeyEvent};
use nmrs::WifiSecurity;

use crate::{
    action::{Action, ConnectRequest},
    app::{App, Focus},
    ui::popup::{EapFields, Popups},
};

pub fn handle(app: &mut App, key: KeyEvent) {
    let Focus::Popup(popup) = &mut app.focus else {
        return;
    };

    match popup {
        Popups::Password(input, network) => match key.code {
            // Connect
            KeyCode::Enter => {
                app.action.send(Action::Connect(Box::new(ConnectRequest {
                    ssid: network.ssid.clone(),
                    interface: (!network.device.is_empty()).then(|| network.device.clone()),
                    credentials: WifiSecurity::WpaPsk {
                        psk: input.value.clone(),
                    },
                })));

                popup.close(&app.action, app.last_focus.clone());
            }

            // Hide the password
            KeyCode::Tab => {
                input.hidden = !input.hidden;
            }
            KeyCode::Char(to_insert) => input.enter_char(to_insert),
            KeyCode::Backspace => input.delete_char(),
            KeyCode::Left => input.move_cursor_left(),
            KeyCode::Right => input.move_cursor_right(),
            KeyCode::Esc => {
                popup.close(&app.action, app.last_focus.clone());
            }
            _ => {}
        },

        Popups::Enterprise(enterprise) => match key.code {
            // Connect
            KeyCode::Enter => {
                if enterprise.active_field == EapFields::Phase2 {
                    app.action.send(Action::Connect(Box::new(ConnectRequest {
                        ssid: enterprise.network.ssid.clone(),
                        interface: (!enterprise.network.device.is_empty())
                            .then(|| enterprise.network.device.clone()),
                        credentials: WifiSecurity::WpaEap {
                            opts: enterprise.options(),
                        },
                    })));

                    popup.close(&app.action, app.last_focus.clone());
                } else {
                    enterprise.next_field();
                }
            }

            // Hide the password
            KeyCode::Tab if enterprise.active_field == EapFields::Password => {
                enterprise.input.hidden = !enterprise.input.hidden;
            }
            KeyCode::Char(to_insert) if enterprise.active_field.is_text() => {
                enterprise.input.enter_char(to_insert);
            }
            KeyCode::Backspace if enterprise.active_field.is_text() => {
                enterprise.input.delete_char();
            }
            KeyCode::Left => {
                if enterprise.active_field.is_text() {
                    enterprise.input.move_cursor_left();
                } else {
                    enterprise.toggle_option();
                }
            }
            KeyCode::Right => {
                if enterprise.active_field.is_text() {
                    enterprise.input.move_cursor_right();
                } else {
                    enterprise.toggle_option();
                }
            }
            KeyCode::Esc => match enterprise.active_field {
                EapFields::Username => popup.close(&app.action, app.last_focus.clone()),
                _ => enterprise.prev_field(),
            },
            _ => {}
        },
    }
}
