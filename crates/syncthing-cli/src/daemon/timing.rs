use std::time::Duration;

pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
pub const KEEPALIVE_INTERVAL: Duration = Duration::from_secs(30);
pub const STOP_CHECK_STEP: Duration = Duration::from_millis(200);

pub const RETRY_AFTER_ERROR: Duration = Duration::from_secs(10);
pub const RETRY_AFTER_SESSION: Duration = Duration::from_secs(3);
pub const RETRY_AWAITING_PAIRING: Duration = Duration::from_secs(30);
pub const RETRY_JITTER: Duration = Duration::from_millis(2500);
pub const NO_ADDRESS_POLL: Duration = Duration::from_secs(2);
pub const CONNECTED_POLL: Duration = Duration::from_secs(1);

pub const LAN_ANNOUNCE_INTERVAL: Duration = Duration::from_secs(30);
pub const LAN_REPLY_INTERVAL: Duration = Duration::from_secs(5);
pub const LAN_RECV_TIMEOUT: Duration = Duration::from_millis(500);

pub const GLOBAL_LOOKUP_INTERVAL: Duration = Duration::from_secs(60);
pub const HTTPS_TIMEOUT: Duration = Duration::from_secs(15);

pub const RELAY_POLL: Duration = Duration::from_secs(1);
pub const RELAY_RETRY: Duration = Duration::from_secs(20);
pub const RELAY_POOL_RETRY: Duration = Duration::from_secs(300);

pub const SYNCED_QUIET_PERIOD: Duration = Duration::from_secs(3);

pub const MAX_UNAUTHENTICATED_CONNECTIONS: usize = 32;
pub const MAX_PENDING_RELAY_INVITATIONS: usize = 16;
pub const MAX_UNKNOWN_DEVICE_REPORTS: usize = 256;
pub const MAX_REPORTS_PER_SUBJECT: usize = 32;
pub const MAX_LAN_REPLIES_TO_UNKNOWN: usize = 64;
