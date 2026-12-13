use anyhow::{Context, Result};
use log::{LevelFilter, logger};
use simplelog::{CombinedLogger, ConfigBuilder, WriteLogger};
use std::fs::File;
use std::panic;
use std::path::PathBuf;
use std::{env, fs};

use crate::tui::Tui;

pub fn init() -> Result<()> {
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        Tui::restore_terminal(None);
        error!("APPLICATION PANIC: {}", panic_info);
        logger().flush();

        default_hook(panic_info);
    }));

    let level = match env::var("NMRS_LOG")
        .unwrap_or_default()
        .to_lowercase()
        .as_str()
    {
        "trace" => LevelFilter::Trace,
        "debug" => LevelFilter::Debug,
        "info" => LevelFilter::Info,
        "warn" => LevelFilter::Warn,
        "error" => LevelFilter::Error,
        _ => return Ok(()), // logging disabled
    };
    let log_path = get_log_path()?;
    let log_file = File::create(&log_path)
        .with_context(|| format!("Failed to create log file {log_path:?}"))?;
    let config = ConfigBuilder::new()
        .set_location_level(LevelFilter::Off)
        .set_thread_level(LevelFilter::Off)
        .add_filter_allow_str("nmrs_tui")
        .build();

    CombinedLogger::init(vec![WriteLogger::new(level, config, log_file)])?;

    info!("Logger initialized successfully at {:?}", log_path);
    Ok(())
}

pub fn get_log_path() -> Result<PathBuf> {
    let dir = if let Some(cache_dir) = dirs::cache_dir() {
        let dir = cache_dir.join("nmrs-tui");
        fs::create_dir_all(&dir)
            .with_context(|| format!("Failed to create log directory {dir:?}"))?;
        dir
    } else {
        PathBuf::from(".") // fallback to cwd
    };

    Ok(dir.join("nmrs-tui.log"))
}
