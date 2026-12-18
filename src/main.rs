#[macro_use]
extern crate log;

extern crate simplelog;

mod action;
mod app;
mod cli;
mod config;
mod events;
mod logger;
mod network_manager;
mod timer;
mod tui;
mod ui;

use anyhow::Context;
use app::App;
use log::logger;
use tui::Tui;

use crate::{cli::Cli, config::Config};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    logger::init()?;

    let cli = Cli::new();
    if cli.args.config {
        Config::create(&Config::default()).context("Failed to write config!")?;
    } else {
        let config = match Config::load() {
            Ok(cfg) => cfg,
            Err(e) => {
                error!("Failed to load config, using defaults: {e}");
                Config::default()
            }
        };
        let mut app = App::new(config).await?;
        let mut tui = Tui::new()?;

        // Start TUI
        if let Err(e) = tui.run(&mut app).await {
            error!("Fatal error: {e:#}");
            logger().flush();
            return Err(e);
        }
    }

    Ok(())
}
