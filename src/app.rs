use std::time::Duration;

use crate::{
    action::{Action, ActionHandler},
    config::Config,
    network_manager::NetworkManager,
    timer::Timer,
    ui::{Theme, list::StatefulList, popup::Popups, tabs::Tabs, toast::Toast},
};
use anyhow::Result;
use nmrs::{Network, WifiDevice};

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    // Scanning,
    Connecting(String),
    None,
}

#[derive(Debug, Clone)]
pub enum Focus {
    Tab(Tabs),
    Popup(Popups),
}

#[derive(Clone)]
pub enum Selected {
    Network(Network),
    Device(()),
}

pub struct App {
    pub action: ActionHandler,
    #[allow(dead_code)]
    pub config: Config,
    pub theme: Theme,
    pub network_manager: NetworkManager,
    monitor: tokio::task::JoinHandle<()>,
    pub should_quit: bool,

    // Data
    pub status: Status,
    pub focus: Focus,
    pub last_focus: Focus,
    pub toasts: Vec<Toast>,

    // Timers
    pub scan: Timer,
    pub reloading: bool,
    pub reload_pending: bool,

    pub known_networks: StatefulList<Network>,
    pub available_networks: StatefulList<Network>,
    pub devices: StatefulList<WifiDevice>,
}

impl App {
    pub async fn new(config: Config, theme: Theme) -> Result<Self> {
        let action = ActionHandler::new();
        let network_manager = NetworkManager::new().await?;
        let monitor = network_manager
            .update_network_on_changes(action.sender())
            .await?;

        let device_list = network_manager.get_devices().await?;
        let (known_networks_list, available_networks_list) =
            network_manager.networks_list().await?;

        action.send(Action::Refresh);

        Ok(Self {
            action,
            config,
            theme,
            network_manager,
            monitor,
            should_quit: false,

            // Data
            status: Status::None,
            focus: Focus::Tab(Tabs::KnownNetworks),
            last_focus: Focus::Tab(Tabs::KnownNetworks),
            toasts: Vec::new(),

            // Timers
            scan: Timer::new(Duration::from_secs(10), Action::Refresh, true),
            reloading: false,
            reload_pending: false,

            known_networks: StatefulList::new(known_networks_list),
            available_networks: StatefulList::new(available_networks_list),
            devices: StatefulList::new(device_list),
        })
    }
    pub fn timers_mut(&mut self) -> Vec<&mut Timer> {
        vec![&mut self.scan]
    }

    pub fn selected(&self) -> Option<Selected> {
        match &self.focus {
            Focus::Tab(Tabs::KnownNetworks) => self
                .known_networks
                .selected()
                .cloned()
                .map(Selected::Network),
            Focus::Tab(Tabs::AvailableNetworks) => self
                .available_networks
                .selected()
                .cloned()
                .map(Selected::Network),
            Focus::Tab(Tabs::Devices) => self.devices.selected().map(|_| Selected::Device(())),
            Focus::Popup(_) => None,
        }
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.monitor.abort();
    }
}
