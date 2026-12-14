use std::time::Duration;

use nmrs::{
    AirplaneModeState, ConnectionError, ConnectivityReport, ConnectivityState, Network,
    NetworkInfo, RadioState, SavedConnection, SettingsPatch, WifiDevice, WifiSecurity,
};
use tokio::{
    sync::mpsc::UnboundedSender,
    task::JoinHandle,
    time::{self, timeout},
};
use tokio_stream::StreamExt;

use crate::action::Action;

pub type NmResult<T> = Result<T, Box<ConnectionError>>;

#[derive(Clone)]
pub struct NetworkManager {
    pub nmrs: nmrs::NetworkManager,
    pub current_network: Option<Network>,
    pub current_network_info: Option<NetworkInfo>,
}

impl NetworkManager {
    pub async fn new() -> anyhow::Result<Self> {
        let nmrs = nmrs::NetworkManager::new().await?;
        let current_network = nmrs.current_network().await?;
        let current_network_info = if let Some(network) = &current_network {
            Some(nmrs.show_details(network).await?)
        } else {
            None
        };

        Ok(Self {
            nmrs,
            current_network,
            current_network_info,
        })
    }

    // Scanning & Discovery

    pub async fn scan_networks(&self) {
        if let Err(e) = self.nmrs.scan_networks(None).await {
            debug!("Failed to trigger WiFi scan via NetworkManager: {e}");
        }
    }

    pub async fn update_network_on_changes(
        &self,
        tx: UnboundedSender<Action>,
    ) -> NmResult<JoinHandle<()>> {
        let mut events = self.nmrs.network_events().await.map_err(Box::new)?;
        let handle = tokio::spawn(async move {
            while let Some(event) = events.next().await {
                match event {
                    Ok(ev) => {
                        trace!("Network event: {ev:?}");
                        if tx.send(Action::Reload).is_err() {
                            break;
                        }
                    }
                    Err(e) => warn!("Network event stream error: {e}"),
                }
            }
        });
        Ok(handle)
    }

    pub async fn networks_list(&self) -> NmResult<(Vec<Network>, Vec<Network>)> {
        let networks = self.nmrs.list_networks(None).await.map_err(Box::new)?;
        Ok(networks.into_iter().partition(|net| net.known))
    }

    pub async fn get_devices(&self) -> NmResult<Vec<WifiDevice>> {
        self.nmrs.list_wifi_devices().await.map_err(Box::new)
    }

    // Active Connection

    pub async fn current_network(&self) -> Option<Network> {
        self.nmrs.current_network().await.ok()?
    }

    pub async fn check_connectivity(&self) -> NmResult<ConnectivityState> {
        let connectivity = self.nmrs.check_connectivity().await.map_err(Box::new);
        debug!("Connectivity: {:#?}", connectivity);
        connectivity
    }

    pub async fn connectivity_report(&self) -> NmResult<ConnectivityReport> {
        let report = self.nmrs.connectivity_report().await.map_err(Box::new);
        debug!("Connectivity Report: {:#?}", report);
        report
    }

    pub async fn show_details(&self, network: &Network) -> NmResult<NetworkInfo> {
        let details = self.nmrs.show_details(network).await.map_err(Box::new);
        trace!("Network Details: {:#?}", details);
        details
    }

    pub async fn connect(
        &self,
        ssid: &str,
        interface: Option<String>,
        credentials: WifiSecurity,
    ) -> Result<Result<(), ConnectionError>, time::error::Elapsed> {
        timeout(
            Duration::from_secs(30),
            self.nmrs.connect(ssid, interface.as_deref(), credentials),
        )
        .await
    }

    pub async fn disconnect(&self, interface: Option<&str>) -> NmResult<()> {
        self.nmrs.disconnect(interface).await.map_err(Box::new)
    }

    // Saved Connections

    pub async fn get_saved_connection_uuid(&self, ssid: &str) -> NmResult<Option<String>> {
        self.nmrs
            .get_saved_connection_uuid(ssid)
            .await
            .map_err(Box::new)
    }

    pub async fn get_saved_connection(&self, uuid: &str) -> NmResult<SavedConnection> {
        self.nmrs.get_saved_connection(uuid).await.map_err(Box::new)
    }

    pub async fn update_saved_connection(&self, uuid: &str, patch: SettingsPatch) -> NmResult<()> {
        self.nmrs
            .update_saved_connection(uuid, patch)
            .await
            .map_err(Box::new)
    }

    pub async fn forget(&self, ssid: &str) -> NmResult<()> {
        self.nmrs.forget(ssid).await.map_err(Box::new)
    }

    // Radio & Hardware State

    pub async fn wifi_state(&self) -> NmResult<RadioState> {
        self.nmrs.wifi_state().await.map_err(Box::new)
    }

    pub async fn set_wireless_enabled(&self, enabled: bool) -> NmResult<()> {
        self.nmrs
            .set_wireless_enabled(enabled)
            .await
            .map_err(Box::new)
    }

    pub async fn airplane_mode_state(&self) -> NmResult<AirplaneModeState> {
        self.nmrs.airplane_mode_state().await.map_err(Box::new)
    }

    pub async fn set_airplane_mode(&self, enabled: bool) -> NmResult<()> {
        self.nmrs.set_airplane_mode(enabled).await.map_err(Box::new)
    }
}
