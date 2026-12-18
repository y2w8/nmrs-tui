use std::{borrow::Cow, mem, time::Duration};

use nmrs::{ConnectionError, Network, NetworkInfo, SettingsPatch, WifiDevice, WifiSecurity};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

use crate::{
    app::{App, Focus, Status},
    ui::{
        tabs::Tabs,
        toast::{Toast, Urgency},
    },
};

#[derive(Debug, Clone)]
pub enum Action {
    Quit,
    Tick(Duration),
    // scan & update list
    Refresh,
    // non-scanning update list
    Reload,
    SetFocus(Focus),
    SetStatus(Status),

    // Network Commands
    NetworkScanResult(Box<Result<NetworkScanResult, &'static str>>),
    Connect(Box<ConnectRequest>),
    Forget { ssid: String },
    ToggleAutoconnect { ssid: String },
    ToggleAirplaneMode,
    TogglePower,
    Disconnect(Option<String>), // Interface

    // UI
    NextItem(Tabs),
    PreviousItem(Tabs),
    ShowToast(Box<ToastRequest>),
}

#[derive(Debug, Clone)]
pub struct NetworkScanResult {
    pub known: Vec<Network>,
    pub available: Vec<Network>,
    pub devices: Vec<WifiDevice>,
    pub current_network: Option<Network>,
    pub current_network_info: Option<NetworkInfo>,
}

#[derive(Debug, Clone)]
pub struct ConnectRequest {
    pub ssid: String,
    pub interface: Option<String>,
    pub credentials: WifiSecurity,
}

#[derive(Debug, Clone)]
pub struct ToastRequest {
    pub title: Option<Cow<'static, str>>,
    pub msg: Cow<'static, str>,
    pub urgency: Urgency,
    pub duration: Option<f32>,
}

pub struct ActionHandler {
    tx: UnboundedSender<Action>,
    rx: UnboundedReceiver<Action>,
}

impl ActionHandler {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::unbounded_channel::<Action>();

        Self { tx, rx }
    }

    /// Returns action_tx.
    pub fn sender(&self) -> UnboundedSender<Action> {
        self.tx.clone()
    }

    pub fn send(&self, action: Action) {
        match self.tx.send(action) {
            Ok(_) => {}
            Err(e) => {
                error!("Action failed: {}", e)
            }
        }
    }

    pub async fn handle_actions(app: &mut App) -> anyhow::Result<()> {
        while let Ok(action) = app.action.rx.try_recv() {
            match action {
                // App & Lifecycle
                Action::Quit => app.quit(),
                Action::Tick(delta) => Self::handle_tick(app, delta),
                Action::SetFocus(new_focus) => Self::set_focus(app, new_focus),
                Action::SetStatus(new_status) => {
                    debug!("Set status to: {:?}!", new_status);
                    app.status = new_status;
                }

                // Network Commands
                Action::Refresh => Self::spawn_fetch(app, true),
                Action::Reload => Self::spawn_fetch(app, false),
                Action::NetworkScanResult(box_data) => {
                    Self::apply_scan_result(app, *box_data);
                }
                Action::Connect(box_data) => Self::spawn_connect(app, *box_data),
                Action::Forget { ssid } => Self::spawn_forget(app, ssid),
                Action::ToggleAutoconnect { ssid } => Self::spawn_toggle_autoconnect(app, ssid),
                Action::ToggleAirplaneMode => Self::spawn_toggle_airplane(app),
                Action::TogglePower => Self::spawn_toggle_power(app),
                Action::Disconnect(interface) => Self::spawn_disconnect(app, interface),

                // UI
                Action::NextItem(tab) => match tab {
                    Tabs::KnownNetworks => app.known_networks.next(),
                    Tabs::AvailableNetworks => app.available_networks.next(),
                    Tabs::Devices => app.devices.next(),
                },
                Action::PreviousItem(tab) => match tab {
                    Tabs::KnownNetworks => app.known_networks.previous(),
                    Tabs::AvailableNetworks => app.available_networks.previous(),
                    Tabs::Devices => app.devices.previous(),
                },
                Action::ShowToast(box_data) => {
                    let toast_req = *box_data;
                    app.toasts.push(Toast::new(
                        &app.config.ui.toast,
                        toast_req.title,
                        toast_req.msg,
                        toast_req.urgency,
                        toast_req.duration,
                    ));
                }
            }
        }
        Ok(())
    }

    // State Handlers

    fn handle_tick(app: &mut App, delta: Duration) {
        for toast in &mut app.toasts {
            toast.duration = toast.duration.saturating_sub(delta);
        }
        app.toasts.retain(|toast| !toast.duration.is_zero());

        let finished: Vec<Action> = app
            .timers_mut()
            .into_iter()
            .filter(|t| t.enabled)
            .filter_map(|timer| {
                timer.tick(delta);
                if timer.is_finished() {
                    timer.reset();
                    Some(timer.on_finish.clone())
                } else {
                    None
                }
            })
            .collect();

        for action in finished {
            app.action.send(action);
        }
    }

    fn set_focus(app: &mut App, new_focus: Focus) {
        debug!("Set focus to: {:?}!", new_focus);
        match new_focus {
            Focus::Popup(_) => {
                app.scan.disable();
                debug!("Scan disabled (popup is open)");
            }
            Focus::Tab(_) => app.scan.enable(),
        }
        app.last_focus = mem::replace(&mut app.focus, new_focus);
    }

    fn apply_scan_result(app: &mut App, result: Result<NetworkScanResult, &'static str>) {
        app.reloading = false;

        match result {
            Ok(scan_result) => {
                app.network_manager.current_network = scan_result.current_network;
                app.network_manager.current_network_info = scan_result.current_network_info;
                app.known_networks.set_items(scan_result.known);
                app.available_networks.set_items(scan_result.available);
                app.devices.set_items(scan_result.devices);
            }
            Err(msg) => app.action.send(Action::toast_err(msg)),
        }

        if mem::take(&mut app.reload_pending) {
            app.action.send(Action::Reload);
        }
    }

    // Background Network Tasks

    fn spawn_fetch(app: &mut App, scan: bool) {
        if !app.scan.enabled {
            return;
        }
        if app.reloading {
            app.reload_pending = true;
            if scan {
                let network_manager = app.network_manager.clone();
                tokio::spawn(async move { network_manager.scan_networks().await });
            }
            return;
        }
        app.reloading = true;
        let action_tx = app.action.sender();
        let network_manager = app.network_manager.clone();
        tokio::spawn(async move {
            if scan {
                network_manager.scan_networks().await;
            }
            let result = match tokio::try_join!(
                network_manager.networks_list(),
                network_manager.get_devices()
            ) {
                Ok(((mut known, mut available), mut devices)) => {
                    let current_network = network_manager.current_network().await;
                    let current_network_info = if let Some(network) = &current_network {
                        match network_manager.show_details(network).await {
                            Ok(conn_info) => Some(conn_info),
                            Err(_) => {
                                _ = action_tx
                                    .send(Action::toast_err("Failed to get current network info!"));
                                None
                            }
                        }
                    } else {
                        None
                    };
                    // Sort first connected then strength then using alphabetical order
                    known.sort_by(|a, b| {
                        b.is_active
                            .cmp(&a.is_active)
                            .then_with(|| b.strength.cmp(&a.strength))
                            .then_with(|| a.ssid.to_lowercase().cmp(&b.ssid.to_lowercase()))
                    });

                    // Sort first strength then using alphabetical order
                    available.sort_by(|a, b| {
                        b.strength
                            .cmp(&a.strength)
                            .then_with(|| a.ssid.to_lowercase().cmp(&b.ssid.to_lowercase()))
                    });

                    // Sort in alphabetical order
                    devices.sort_by_key(|a| a.interface.to_lowercase());
                    Ok(NetworkScanResult {
                        known,
                        available,
                        devices,
                        current_network,
                        current_network_info,
                    })
                }
                Err(_) => Err(if scan {
                    "Refresh failed!"
                } else {
                    "Reload failed!"
                }),
            };
            _ = action_tx.send(Action::NetworkScanResult(Box::new(result)));
        });
    }

    fn spawn_connect(app: &App, conn_req: ConnectRequest) {
        debug!("Connecting to: {:?}", conn_req);
        app.action
            .send(Action::SetStatus(Status::Connecting(conn_req.ssid.clone())));

        let action_tx = app.action.sender();
        let network_manager = app.network_manager.clone();
        tokio::spawn(async move {
            let toast = match network_manager
                .connect(&conn_req.ssid, conn_req.interface, conn_req.credentials)
                .await
            {
                Ok(Ok(_)) => {
                    _ = action_tx.send(Action::Refresh);
                    _ = action_tx.send(Action::SetStatus(Status::None));

                    _ = network_manager.check_connectivity().await; // Update connectivity info
                    match network_manager.connectivity_report().await {
                        Ok(report) if report.state.is_captive() => {
                            let probe_url = report
                                .captive_portal_url
                                .or(report.check_uri)
                                .unwrap_or_else(|| "http://neverssl.com".into());
                            let url = resolve_portal_redirect(&probe_url)
                                .await
                                .unwrap_or(probe_url);
                            // Open the portal automatically in the default browser (HTTP/HTTPS only)
                            if url.starts_with("http://") || url.starts_with("https://") {
                                let _ = std::process::Command::new("xdg-open")
                                    .arg(&url)
                                    .stdin(std::process::Stdio::null())
                                    .stdout(std::process::Stdio::null())
                                    .stderr(std::process::Stdio::null())
                                    .spawn();
                            }
                            Action::toast(
                                Some("Captive Portal".into()),
                                format!("Sign in required: {url}"),
                                Urgency::Warning,
                                Some(8.0),
                            )
                        }
                        _ => Action::toast_ok("Connected!"),
                    }
                }
                Ok(Err(err)) => {
                    let msg = match err {
                        ConnectionError::NotFound => "Network not visible — is it in range?",
                        ConnectionError::AuthFailed => {
                            _ = action_tx.send(Action::Forget {
                                ssid: conn_req.ssid,
                            });
                            "Wrong password!"
                        }
                        ConnectionError::Timeout => "Connection timed out!",
                        ConnectionError::DhcpFailed => "Failed to get an IP address",
                        _ => "Connection failed!",
                    };

                    _ = action_tx.send(Action::SetStatus(Status::None));
                    debug!("{msg}");
                    Action::toast_err(msg)
                }
                Err(_) => {
                    _ = action_tx.send(Action::SetStatus(Status::None));
                    let msg = "Operation timed out!";
                    debug!("{msg}");
                    Action::toast_err(msg)
                }
            };

            _ = action_tx.send(toast);
        });
    }

    fn spawn_forget(app: &App, ssid: String) {
        let network_manager = app.network_manager.clone();
        let action_tx = app.action.sender();
        tokio::spawn(async move {
            let toast = match network_manager.forget(&ssid).await {
                Ok(_) => Action::toast_ok("Forgotten!"),
                Err(_) => Action::toast_err("Forget failed!"),
            };
            _ = action_tx.send(toast);
            _ = action_tx.send(Action::Refresh);
        });
    }

    fn spawn_toggle_autoconnect(app: &App, ssid: String) {
        let network_manager = app.network_manager.clone();
        let action_tx = app.action.sender();
        tokio::spawn(async move {
            let uuid = match network_manager.get_saved_connection_uuid(&ssid).await {
                Ok(Some(uuid)) => uuid,
                Ok(None) => return debug!("can't find uuid for {}!", ssid),
                Err(_) => {
                    _ = action_tx.send(Action::toast_err("Failed to look up saved connection!"));
                    return;
                }
            };
            let saved_conn = match network_manager.get_saved_connection(&uuid).await {
                Ok(conn) => conn,
                Err(_) => {
                    _ = action_tx.send(Action::toast_err("Failed to get the saved connection!"));
                    return;
                }
            };
            let mut patch = SettingsPatch::default();
            patch.autoconnect = Some(!saved_conn.autoconnect);

            let toast = match network_manager.update_saved_connection(&uuid, patch).await {
                Ok(_) => Action::toast_ok(format!(
                    "Auto Connect: {}",
                    if !saved_conn.autoconnect { "On" } else { "Off" }
                )),
                Err(_) => Action::toast_err("Failed to update the saved connection!"),
            };
            _ = action_tx.send(toast);
        });
    }

    fn spawn_toggle_airplane(app: &App) {
        let network_manager = app.network_manager.clone();
        let action_tx = app.action.sender();
        tokio::spawn(async move {
            let enabled = match network_manager.airplane_mode_state().await {
                Ok(state) => state.is_airplane_mode(),
                Err(_) => {
                    _ = action_tx.send(Action::toast_err("Failed to get airplane mode state!"));
                    return;
                }
            };

            let toast = match network_manager.set_airplane_mode(!enabled).await {
                Ok(_) => {
                    debug!("Airplane set to {}", !enabled);
                    Action::toast_ok(format!(
                        "Airplane mode {}",
                        if !enabled { "On" } else { "Off" }
                    ))
                }
                Err(_) => Action::toast_err("Toggle airplane mode failed!"),
            };
            _ = action_tx.send(toast);
            _ = action_tx.send(Action::Refresh);
        });
    }

    fn spawn_toggle_power(app: &App) {
        let network_manager = app.network_manager.clone();
        let action_tx = app.action.sender();
        tokio::spawn(async move {
            let enabled = match network_manager.wifi_state().await {
                Ok(wifi_state) => wifi_state.enabled,
                Err(_) => {
                    _ = action_tx.send(Action::toast_err("Failed to get wifi state!"));
                    return;
                }
            };

            let toast = match network_manager.set_wireless_enabled(!enabled).await {
                Ok(_) => {
                    debug!("Wifi radio set to {}", !enabled);
                    Action::toast_ok(format!("Wifi {}", if !enabled { "On" } else { "Off" }))
                }
                Err(_) => Action::toast_err("Toggle power failed!"),
            };
            _ = action_tx.send(toast);
            _ = action_tx.send(Action::Refresh);
        });
    }

    fn spawn_disconnect(app: &App, interface: Option<String>) {
        let network_manager = app.network_manager.clone();
        let action_tx = app.action.sender();
        tokio::spawn(async move {
            let toast = match network_manager.disconnect(interface.as_deref()).await {
                Ok(_) => Action::toast_ok("Disconnected!"),
                Err(_) => Action::toast_err("Disconnect failed!"),
            };
            _ = action_tx.send(toast);
            _ = action_tx.send(Action::Refresh);
        });
    }
}

/// Follows a single plain-HTTP captive-portal redirect (without HTTPS upgrade)
/// so browsers open the portal's actual login URL directly.
async fn resolve_portal_redirect(url: &str) -> Option<String> {
    let rest = url.strip_prefix("http://")?;
    let (host_port, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let addr = if host_port.contains(':') {
        host_port.to_string()
    } else {
        format!("{host_port}:80")
    };
    let host = host_port.to_string();
    let path = path.to_string();

    let res = tokio::time::timeout(
        Duration::from_secs(3),
        tokio::task::spawn_blocking(move || -> Option<String> {
            use std::io::{Read, Write};
            let mut stream = std::net::TcpStream::connect(&addr).ok()?;
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
            write!(
                stream,
                "GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"
            )
            .ok()?;

            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).ok()?;
            let head = String::from_utf8_lossy(&buf[..n]);
            let mut lines = head.lines();
            let status = lines.next()?;
            let code = status.split_whitespace().nth(1)?;
            if !code.starts_with('3') {
                return None;
            }
            for line in lines {
                if line.is_empty() {
                    break;
                }
                if let Some((name, val)) = line.split_once(':')
                    && name.eq_ignore_ascii_case("location")
                {
                    let loc = val.trim();
                    if loc.starts_with("http://") || loc.starts_with("https://") {
                        return Some(loc.to_string());
                    }
                    if loc.starts_with('/') {
                        return Some(format!("http://{host}{loc}"));
                    }
                }
            }
            None
        }),
    )
    .await;

    res.ok()?.ok()?
}

impl Action {
    pub fn toast(
        title: Option<Cow<'static, str>>,
        msg: impl Into<Cow<'static, str>>,
        urgency: Urgency,
        duration: Option<f32>,
    ) -> Self {
        Self::ShowToast(Box::new(ToastRequest {
            title,
            msg: msg.into(),
            urgency,
            duration,
        }))
    }

    pub fn toast_ok(msg: impl Into<Cow<'static, str>>) -> Self {
        Self::toast(None, msg, Urgency::Success, None)
    }

    pub fn toast_err(msg: impl Into<Cow<'static, str>>) -> Self {
        Self::toast(None, msg, Urgency::Critical, None)
    }
}
