use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use super::tuning::SyncTuning;

#[derive(Debug, Default)]
pub struct SyncControl {
    stop_requested: AtomicBool,
    rescan_requested: AtomicBool,
    rescan_epoch: AtomicU64,
    discovery_requested: AtomicBool,
    revert_requests: Mutex<Vec<String>>,
    override_requests: Mutex<Vec<String>>,
    tuning: SyncTuning,
}

impl SyncControl {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn with_tuning(tuning: SyncTuning) -> Arc<Self> {
        Arc::new(Self {
            tuning,
            ..Self::default()
        })
    }

    pub fn tuning(&self) -> SyncTuning {
        self.tuning
    }

    pub fn request_stop(&self) {
        self.stop_requested.store(true, Ordering::SeqCst);
    }

    pub fn is_stop_requested(&self) -> bool {
        self.stop_requested.load(Ordering::SeqCst)
    }

    pub fn request_rescan(&self) {
        self.rescan_requested.store(true, Ordering::SeqCst);
        self.rescan_epoch.fetch_add(1, Ordering::SeqCst);
    }

    pub fn take_rescan_request(&self) -> bool {
        self.rescan_requested.swap(false, Ordering::SeqCst)
    }

    pub fn rescan_epoch(&self) -> u64 {
        self.rescan_epoch.load(Ordering::SeqCst)
    }

    pub fn request_discovery(&self) {
        self.discovery_requested.store(true, Ordering::SeqCst);
    }

    pub fn take_discovery_request(&self) -> bool {
        self.discovery_requested.swap(false, Ordering::SeqCst)
    }

    pub fn request_revert(&self, folder_id: &str) {
        let mut requests = self
            .revert_requests
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        if !requests.iter().any(|f| f == folder_id) {
            requests.push(folder_id.to_owned());
        }
    }

    pub fn take_revert_requests(&self, handles: impl Fn(&str) -> bool) -> Vec<String> {
        let mut requests = self
            .revert_requests
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        let (taken, kept): (Vec<String>, Vec<String>) =
            requests.drain(..).partition(|f| handles(f));
        *requests = kept;
        taken
    }

    pub fn request_override(&self, folder_id: &str) {
        let mut requests = self
            .override_requests
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        if !requests.iter().any(|f| f == folder_id) {
            requests.push(folder_id.to_owned());
        }
    }

    pub fn take_override_requests(&self, handles: impl Fn(&str) -> bool) -> Vec<String> {
        let mut requests = self
            .override_requests
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        let (taken, kept): (Vec<String>, Vec<String>) =
            requests.drain(..).partition(|f| handles(f));
        *requests = kept;
        taken
    }
}
