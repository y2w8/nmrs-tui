use std::{
    fs::{self, File},
    io::Write,
    path::PathBuf,
};

use anyhow::{Context, bail};
use ron::{
    de,
    ser::{self, PrettyConfig},
};

use serde::{Serialize, de::DeserializeOwned};

pub trait RonLoader: Default + Serialize + DeserializeOwned {
    const RELATIVE_PATH: &'static str;

    fn path() -> anyhow::Result<PathBuf> {
        dirs::config_dir()
            .map(|p| p.join("nmrs-tui").join(Self::RELATIVE_PATH))
            .context("Couldn't find config directory!")
    }

    fn load() -> anyhow::Result<Self> {
        let path = Self::path()?;

        if !path.exists() {
            debug!("Loading defaults ({path:?} not found)");
            return Ok(Self::default());
        };

        debug!("Loading from {path:?}");
        let user_str = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read {}!", path.display()))?;
        Self::from_ron(&user_str)
    }

    fn from_ron(input: &str) -> anyhow::Result<Self> {
        de::from_str(input).context("Failed to parse RON!")
    }

    fn write(&self) -> anyhow::Result<()> {
        let path = Self::path()?;
        if path.exists() {
            bail!("{} already exists!", path.display());
        }

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).context("Failed to create directory!")?;
        }

        let mut file = File::create(&path)
            .with_context(|| format!("Failed to create/open {}!", path.display()))?;

        let pretty = PrettyConfig::new();
        let ron_string = ser::to_string_pretty(self, pretty).context("Failed to serialize RON!")?;

        file.write_all(ron_string.as_bytes())
            .with_context(|| format!("Failed to write {}!", path.display()))?;
        Ok(())
    }
}
