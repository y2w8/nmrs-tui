use crossterm::event::{KeyCode, KeyEvent};
use nmrs::{ConnectType, WifiSecurity};

use crate::{
    action::{Action, ConnectRequest},
    app::{App, Focus, Selected},
    ui::{
        input::Input,
        popup::{Enterprise, Popups},
        tabs::Tabs,
    },
};

pub fn handle(app: &mut App, key: KeyEvent, tab: Tabs) {
    match key.code {
        KeyCode::Char('q') => app.action.send(Action::Quit),

        // Navigation
        KeyCode::Tab | KeyCode::Char('l') | KeyCode::Right => {
            app.action.send(Action::SetFocus(Focus::Tab(tab.next())));
        }
        KeyCode::BackTab | KeyCode::Char('h') | KeyCode::Left => {
            app.action.send(Action::SetFocus(Focus::Tab(tab.prev())));
        }
        KeyCode::Char('j') | KeyCode::Down => app.action.send(Action::NextItem(tab)),
        KeyCode::Char('k') | KeyCode::Up => app.action.send(Action::PreviousItem(tab)),

        // Global / Tab Actions
        KeyCode::Char('r') => app.action.send(Action::Refresh),
        KeyCode::Char('a') if tab == Tabs::Devices => {
            app.action.send(Action::ToggleAirplaneMode);
        }
        KeyCode::Char('o') if tab == Tabs::Devices => {
            app.action.send(Action::TogglePower);
        }
        KeyCode::Char('d') if tab == Tabs::KnownNetworks => {
            if let Some(Selected::Network(net)) = app.selected() {
                app.action.send(Action::Forget { ssid: net.ssid });
            }
        }
        KeyCode::Char('t') if tab == Tabs::KnownNetworks => {
            if let Some(Selected::Network(net)) = app.selected() {
                app.action
                    .send(Action::ToggleAutoconnect { ssid: net.ssid });
            }
        }

        KeyCode::Enter | KeyCode::Char(' ') => match tab {
            Tabs::KnownNetworks => {
                if let Some(Selected::Network(net)) = app.selected() {
                    if net.is_active {
                        app.action.send(Action::Disconnect(
                            (!net.device.is_empty()).then_some(net.device),
                        ));
                    } else {
                        app.action.send(Action::Connect(Box::new(ConnectRequest {
                            ssid: net.ssid,
                            interface: (!net.device.is_empty()).then_some(net.device),
                            credentials: WifiSecurity::Open,
                        })));
                    }
                }
            }
            Tabs::AvailableNetworks => {
                if let Some(Selected::Network(net)) = app.selected() {
                    match net.security_features.preferred_connect_type() {
                        ConnectType::Psk | ConnectType::Sae => {
                            Popups::Password(Input::new(), Box::new(net)).open(&app.action)
                        }
                        ConnectType::Eap => {
                            Popups::Enterprise(Box::new(Enterprise::new(net))).open(&app.action)
                        }
                        ConnectType::Open | ConnectType::Owe => {
                            app.action.send(Action::Connect(Box::new(ConnectRequest {
                                ssid: net.ssid,
                                interface: (!net.device.is_empty()).then_some(net.device),
                                credentials: WifiSecurity::Open,
                            })))
                        }
                        _ => app
                            .action
                            .send(Action::toast_err("Unsupported security type")),
                    }
                }
            }
            Tabs::Devices => {}
        },

        _ => {}
    }
}
