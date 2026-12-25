use std::sync::OnceLock;

use ratatui::layout::{Constraint, Direction};
use ron::de;
use serde::{Deserialize, Serialize};

use crate::{
    config::RonLoader,
    ui::{
        popup::PopupConfig,
        tabs::{DeviceColumnKind, NetworkColumnKind, TableConfig},
        toast::ToastConfig,
    },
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

const DEFAULT_THEME: &str = include_str!("../../theme.ron");
static DEFAULT_THEME_CACHE: OnceLock<Theme> = OnceLock::new();

#[derive(Clone, Deserialize, Serialize)]
pub struct Theme {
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

impl Theme {
    pub fn cached_default() -> &'static Self {
        DEFAULT_THEME_CACHE.get_or_init(|| {
            de::from_str(DEFAULT_THEME).expect("Failed to parse default RON theme!")
        })
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::cached_default().clone()
    }
}

fn default_layout() -> LayoutConfig {
    Theme::cached_default().layout.clone()
}
fn default_known_networks() -> TableConfig<NetworkColumnKind> {
    Theme::cached_default().known_networks.clone()
}
fn default_available_networks() -> TableConfig<NetworkColumnKind> {
    Theme::cached_default().available_networks.clone()
}
fn default_devices() -> TableConfig<DeviceColumnKind> {
    Theme::cached_default().devices.clone()
}
fn default_password_popup() -> PopupConfig {
    Theme::cached_default().password_popup.clone()
}
fn default_eap_popup() -> PopupConfig {
    Theme::cached_default().eap_popup.clone()
}
fn default_toast() -> ToastConfig {
    Theme::cached_default().toast.clone()
}

impl RonLoader for Theme {
    const RELATIVE_PATH: &'static str = "theme.ron";
}

#[derive(Clone, Deserialize, Serialize)]
pub struct LayoutConfig {
    #[serde(default = "default_direction")]
    pub direction: Direction,
    #[serde(default = "default_panels")]
    pub panels: Vec<PanelConfig>,
}

fn default_direction() -> Direction {
    Theme::cached_default().layout.direction
}
fn default_panels() -> Vec<PanelConfig> {
    Theme::cached_default().layout.panels.clone()
}

#[derive(Clone, Deserialize, Serialize)]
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

#[cfg(test)]
mod tests {

    use ron::ser::{self, PrettyConfig};

    use super::*;

    #[test]
    fn default_theme_parses() {
        let theme = Theme::default();
        assert_eq!(theme.password_popup.width, 60);
        assert_eq!(theme.eap_popup.width, 60);
    }

    #[test]
    fn serialized_default_roundtrips() {
        let theme = Theme::default();
        let ron_str = ser::to_string_pretty(&theme, PrettyConfig::new()).unwrap();
        let parsed = Theme::from_ron(&ron_str).expect("serialized config should parse back");
        assert_eq!(parsed.password_popup.width, theme.password_popup.width);
        assert_eq!(parsed.eap_popup.height, theme.eap_popup.height);
    }

    #[test]
    fn partial_user_theme_merges_with_defaults() {
        let partial = "
            Theme(
                eap_popup: (width: 72, height: 15),
            )
        ";
        let parsed = Theme::from_ron(partial).expect("partial config should parse");
        assert_eq!(parsed.eap_popup.width, 72);
        assert_eq!(parsed.eap_popup.height, 15);
        assert_eq!(parsed.password_popup.width, 60);
        assert!(!parsed.known_networks.header.columns.is_empty());
    }
}
