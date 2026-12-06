use std::net::SocketAddr;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use syncthing_core::discovery::PeerEndpoint;
use syncthing_core::{
    BepFolder, BepHello, DeviceId, DeviceIdentity, FsSyncStorage, HttpsClient, SecondaryInbox,
    SyncControl, SyncTuning,
};

use super::activity::SyncActivity;
use super::log::log;
use super::reports::{ReportMemory, UnknownReport};
use super::timing::{KEEPALIVE_INTERVAL, STOP_CHECK_STEP};
use crate::config::Config;
use crate::paths::db_dir;

pub const CLIENT_NAME: &str = "syncthing-cli";

#[derive(Debug, Clone)]
pub struct DaemonOptions {
    pub listen: Option<SocketAddr>,
    pub local_discovery: bool,
    pub global_discovery: bool,
    pub relays: bool,
    pub announce_servers: Vec<String>,
    pub lookup_servers: Vec<String>,
    pub relay_pool_url: String,
    pub static_relays: Vec<String>,
    pub https: HttpsClient,
}

#[derive(Debug, Clone)]
pub struct KnownPeer {
    pub id: DeviceId,
    pub name: String,
    pub addresses: Vec<String>,
}

#[derive(Default)]
pub struct PeerTable {
    claimed: Vec<DeviceId>,
    lan: Vec<(DeviceId, Vec<SocketAddr>)>,
    global: Vec<(DeviceId, Vec<PeerEndpoint>)>,
    relay_uris: Vec<String>,
    reported: ReportMemory,
    pub activity: SyncActivity,
}

pub struct DaemonContext {
    pub identity: DeviceIdentity,
    pub hello: BepHello,
    pub storage: FsSyncStorage,
    pub control: Arc<SyncControl>,
    pub secondary_inbox: Arc<SecondaryInbox>,
    pub peers: Vec<KnownPeer>,
    pub options: DaemonOptions,
    pub listen_port: Mutex<Option<u16>>,
    table: Mutex<PeerTable>,
}

impl DaemonContext {
    pub fn new(
        home: &Path,
        config: &Config,
        identity: DeviceIdentity,
        options: DaemonOptions,
    ) -> Self {
        let peers = config
            .devices
            .iter()
            .filter_map(|d| {
                Some(KnownPeer {
                    id: d.device_id()?,
                    name: d.name.clone(),
                    addresses: d.addresses.clone(),
                })
            })
            .collect();
        let control = SyncControl::with_tuning(SyncTuning {
            rescan_interval: Duration::from_secs(config.rescan_interval_secs.max(1)),
            keepalive_interval: KEEPALIVE_INTERVAL,
        });
        Self {
            hello: BepHello::new(&config.device_name, CLIENT_NAME, env!("CARGO_PKG_VERSION")),
            storage: build_storage(home, config),
            identity,
            control,
            secondary_inbox: Arc::new(SecondaryInbox::new()),
            peers,
            options,
            listen_port: Mutex::new(None),
            table: Mutex::new(PeerTable::default()),
        }
    }

    pub fn table(&self) -> MutexGuard<'_, PeerTable> {
        self.table.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub fn is_stopping(&self) -> bool {
        self.control.is_stop_requested()
    }

    pub fn sleep(&self, duration: Duration) -> bool {
        let mut left = duration;
        while !left.is_zero() {
            if self.is_stopping() {
                return false;
            }
            let step = left.min(STOP_CHECK_STEP);
            std::thread::sleep(step);
            left -= step;
        }
        !self.is_stopping()
    }

    pub fn peer(&self, id: &DeviceId) -> Option<&KnownPeer> {
        self.peers.iter().find(|p| p.id == *id)
    }

    pub fn first_report(&self, subject: &str, detail: &str) -> bool {
        self.table().reported.first(subject, detail)
    }

    pub fn report_unknown_device(
        &self,
        channel: &'static str,
        id: DeviceId,
        message: impl FnOnce() -> String,
    ) {
        let report = self.table().reported.unknown_device(channel, id);
        match report {
            UnknownReport::First => log(&message()),
            UnknownReport::LimitReached => {
                log("Too many unknown devices: not reporting more of them")
            }
            UnknownReport::Quiet => {}
        }
    }
}

impl PeerTable {
    pub fn claim(&mut self, id: DeviceId) -> bool {
        if self.claimed.contains(&id) {
            return false;
        }
        self.claimed.push(id);
        true
    }

    pub fn release(&mut self, id: DeviceId) {
        self.claimed.retain(|c| *c != id);
    }

    pub fn is_claimed(&self, id: &DeviceId) -> bool {
        self.claimed.contains(id)
    }

    pub fn set_lan_addrs(&mut self, id: DeviceId, addrs: Vec<SocketAddr>) {
        match self.lan.iter_mut().find(|(d, _)| *d == id) {
            Some(slot) => slot.1 = addrs,
            None => self.lan.push((id, addrs)),
        }
    }

    pub fn lan_addrs(&self, id: &DeviceId) -> Vec<SocketAddr> {
        self.lan
            .iter()
            .find(|(d, _)| d == id)
            .map(|(_, a)| a.clone())
            .unwrap_or_default()
    }

    pub fn set_global_endpoints(&mut self, id: DeviceId, endpoints: Vec<PeerEndpoint>) {
        match self.global.iter_mut().find(|(d, _)| *d == id) {
            Some(slot) => slot.1 = endpoints,
            None => self.global.push((id, endpoints)),
        }
    }

    pub fn global_endpoints(&self, id: &DeviceId) -> Vec<PeerEndpoint> {
        self.global
            .iter()
            .find(|(d, _)| d == id)
            .map(|(_, e)| e.clone())
            .unwrap_or_default()
    }

    pub fn set_relay_uris(&mut self, uris: Vec<String>) {
        self.relay_uris = uris;
    }

    pub fn relay_uris(&self) -> Vec<String> {
        self.relay_uris.clone()
    }
}

fn build_storage(home: &Path, config: &Config) -> FsSyncStorage {
    let mut storage = FsSyncStorage::new(db_dir(home));
    storage.set_sync_symlinks(cfg!(unix));
    storage.set_ignore_permissions(!cfg!(unix));
    for folder in &config.folders {
        let devices = folder.device_ids();
        storage.set_folder_path(&folder.id, &folder.path);
        storage.set_folder_devices(&folder.id, devices.clone());
        storage.set_folder_paused(&folder.id, folder.paused);
        storage.set_folder_type(&folder.id, folder.effective_folder_type().to_bep());
        storage.set_folder_versioning(&folder.id, folder.versioning.to_core());
        if !devices.is_empty() {
            storage.add_local_folder(BepFolder {
                id: folder.id.clone(),
                label: folder.label.clone(),
                device_ids: devices,
                ..Default::default()
            });
        }
    }
    storage
}
