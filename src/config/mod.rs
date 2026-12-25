use ron::de;
use serde::{Deserialize, Serialize};

pub mod loader;

pub use loader::RonLoader;

const DEFAULT_CONFIG: &str = include_str!("../../config.ron");

#[derive(Deserialize, Serialize)]
pub struct Config {}

impl Default for Config {
    fn default() -> Self {
        de::from_str(DEFAULT_CONFIG).expect("Failed to parse default RON config!")
    }
}

impl RonLoader for Config {
    const RELATIVE_PATH: &'static str = "config.ron";
}
