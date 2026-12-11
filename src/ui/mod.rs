use ratatui::layout::{Constraint, Direction};
use serde::{Deserialize, Serialize};

use crate::ui::{
    popup::PopupConfig,
    tabs::{DeviceColumnKind, NetworkColumnKind, TableConfig},
    toast::ToastConfig,
};

pub mod area;
pub mod header;
pub mod help;
pub mod input;
pub mod list;
pub mod margin;
pub mod popup;
pub mod style_config;
pub mod tabs;
pub mod toast;

#[derive(Deserialize, Serialize)]
pub struct Ui {
    #[serde(default = "default_layout")]
    pub layout: LayoutConfig,

    // Tables
    #[serde(default = "default_known_networks")]
    pub known_networks: TableConfig<NetworkColumnKind>,
    #[serde(default = "default_available_networks")]
    pub available_networks: TableConfig<NetworkColumnKind>,
    #[serde(default = "default_devices")]
    pub devices: TableConfig<DeviceColumnKind>,

    // Popups
    #[serde(default = "default_password_popup")]
    pub password_popup: PopupConfig,
    #[serde(default = "default_eap_popup")]
    pub eap_popup: PopupConfig,
    #[serde(default = "default_toast")]
    pub toast: ToastConfig,
}

fn default_layout() -> LayoutConfig {
    crate::config::Config::default().ui.layout
}
fn default_known_networks() -> TableConfig<NetworkColumnKind> {
    crate::config::Config::default().ui.known_networks
}
fn default_available_networks() -> TableConfig<NetworkColumnKind> {
    crate::config::Config::default().ui.available_networks
}
fn default_devices() -> TableConfig<DeviceColumnKind> {
    crate::config::Config::default().ui.devices
}
fn default_password_popup() -> PopupConfig {
    crate::config::Config::default().ui.password_popup
}
fn default_eap_popup() -> PopupConfig {
    crate::config::Config::default().ui.eap_popup
}
fn default_toast() -> ToastConfig {
    crate::config::Config::default().ui.toast
}

#[derive(Deserialize, Serialize)]
pub struct LayoutConfig {
    #[serde(default = "default_direction")]
    pub direction: Direction,
    #[serde(default = "default_panels")]
    pub panels: Vec<PanelConfig>,
}

fn default_direction() -> Direction {
    crate::config::Config::default().ui.layout.direction
}
fn default_panels() -> Vec<PanelConfig> {
    crate::config::Config::default().ui.layout.panels
}

#[derive(Deserialize, Serialize)]
pub struct PanelConfig {
    pub kind: PanelKind,
    pub constraint: Constraint,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub enum PanelKind {
    Header,
    KnownNetworks,
    AvailableNetworks,
    Devices,
    Help,
}
