use std::{
    fs::{self, File},
    io::Write,
    path::PathBuf,
};

use anyhow::Context;
use ron::{
    de,
    ser::{self, PrettyConfig},
};
use serde::{Deserialize, Serialize};

use crate::ui::Ui;

const DEFAULT_CONFIG: &str = include_str!("../config.ron");

#[derive(Deserialize, Serialize)]
pub struct Config {
    #[serde(default = "default_ui")]
    pub ui: Ui,
}

fn default_ui() -> Ui {
    Config::default().ui
}

impl Default for Config {
    fn default() -> Self {
        de::from_str(DEFAULT_CONFIG).expect("Failed to parse default RON config!")
    }
}

impl Config {
    fn get_path() -> anyhow::Result<PathBuf> {
        dirs::config_dir()
            .map(|mut p| {
                p.push("nmrs-tui/config.ron");
                p
            })
            .context("Couldn't find config directory!")
    }

    pub fn load() -> anyhow::Result<Self> {
        let config_path = Self::get_path()?;

        if !config_path.exists() {
            debug!("Loading the default config");
            return Ok(Self::default());
        };

        debug!("Loading config from {config_path:?}");
        let user_str = fs::read_to_string(&config_path).context("Failed to read config file!")?;
        Self::from_ron(&user_str)
    }

    pub fn from_ron(input: &str) -> anyhow::Result<Self> {
        de::from_str(input).context("Failed to parse RON config!")
    }

    pub fn create(&self) -> anyhow::Result<()> {
        let config_path = Self::get_path()?;

        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent).context("Failed to create directory!")?;
        }

        let mut config_file =
            File::create(config_path).context("Failed to create/open config file!")?;

        let pretty = PrettyConfig::new();
        let ron_string = ser::to_string_pretty(self, pretty)
            .context("Failed to serialize config!")?;

        config_file
            .write_all(ron_string.as_bytes())
            .context("Failed to write default config!")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_parses() {
        let cfg = Config::default();
        assert_eq!(cfg.ui.password_popup.width, 60);
        assert_eq!(cfg.ui.eap_popup.width, 60);
    }

    #[test]
    fn serialized_default_roundtrips() {
        let cfg = Config::default();
        let ron_str = ser::to_string_pretty(&cfg, PrettyConfig::new()).unwrap();
        let parsed = Config::from_ron(&ron_str).expect("serialized config should parse back");
        assert_eq!(parsed.ui.password_popup.width, cfg.ui.password_popup.width);
        assert_eq!(parsed.ui.eap_popup.height, cfg.ui.eap_popup.height);
    }

    #[test]
    fn partial_user_config_merges_with_defaults() {
        let partial = "
            Config(
                ui: (
                    eap_popup: (width: 72, height: 15),
                ),
            )
        ";
        let parsed = Config::from_ron(partial).expect("partial config should parse");
        assert_eq!(parsed.ui.eap_popup.width, 72);
        assert_eq!(parsed.ui.eap_popup.height, 15);
        assert_eq!(parsed.ui.password_popup.width, 60);
        assert!(!parsed.ui.known_networks.header.columns.is_empty());
    }
}
