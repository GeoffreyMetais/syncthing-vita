use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncTuning {
    pub rescan_interval: Duration,
    pub keepalive_interval: Duration,
}

impl Default for SyncTuning {
    fn default() -> Self {
        Self {
            rescan_interval: Duration::from_secs(60),
            keepalive_interval: Duration::from_secs(20),
        }
    }
}
