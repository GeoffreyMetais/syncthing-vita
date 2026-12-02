use std::time::{Duration, Instant};

use syncthing_core::DeviceId;

#[derive(Debug, Default)]
pub struct SyncActivity {
    in_sync: Vec<DeviceId>,
    last_activity: Option<Instant>,
}

impl SyncActivity {
    pub fn record_cycle(&mut self, device: DeviceId) {
        if !self.in_sync.contains(&device) {
            self.in_sync.push(device);
        }
        self.last_activity = Some(Instant::now());
    }

    pub fn record_transfer(&mut self) {
        self.last_activity = Some(Instant::now());
    }

    pub fn is_synced(&self, required: &[DeviceId], quiet: Duration) -> bool {
        !required.is_empty()
            && required.iter().all(|d| self.in_sync.contains(d))
            && self.last_activity.is_some_and(|t| t.elapsed() >= quiet)
    }
}
