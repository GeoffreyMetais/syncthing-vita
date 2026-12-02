use std::time::Duration;

pub const DEVICE_NAME: &str = "PS-Vita";
pub const CLIENT_NAME: &str = "vita-syncthing";

pub const RESCAN_INTERVAL: Duration = Duration::from_secs(60);
pub const KEEPALIVE_INTERVAL: Duration = Duration::from_secs(20);
pub const MAX_DISCOVERED_PEERS: usize = 32;
pub const MAX_PEER_SESSIONS: usize = 4;
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);
pub const RETRY_AFTER_SESSION: Duration = Duration::from_secs(2);
pub const RETRY_AWAITING_PAIRING: Duration = Duration::from_secs(5);
pub const RETRY_AFTER_ERROR: Duration = Duration::from_secs(3);
pub const NO_ADDRESS_POLL: Duration = Duration::from_millis(300);
pub const AUTO_RECONNECT_DELAY: Duration = Duration::from_secs(2);
pub const QUIT_WORKER_WAIT: Duration = Duration::from_secs(3);

pub const DISCOVERY_INTERVAL: Duration = Duration::from_secs(20);
pub const DISCOVERY_LISTEN: Duration = Duration::from_millis(1500);
pub const DISCOVERY_SCAN_LISTEN: Duration = Duration::from_secs(2);
pub const DEVICES_DIALOG_SCAN_DELAY: u32 = 3 * VBLANK_HZ;
pub const GLOBAL_DISCOVERY_INTERVAL: Duration = Duration::from_secs(60);
pub const GLOBAL_DISCOVERY_RETRY: Duration = Duration::from_secs(10);
pub const GLOBAL_DISCOVERY_TIMEOUT: Duration = Duration::from_secs(6);

pub const BEP_LISTEN_PORT: u16 = 22000;
pub const MAX_INCOMING_HANDSHAKES: usize = 2;
pub const MAX_PENDING_RELAY_INVITATIONS: usize = 2;
pub const MAX_UNKNOWN_DEVICE_REPORTS: usize = 16;
pub const MAX_DEVICE_OFFERS: usize = 16;
pub const INCOMING_ACCEPT_POLL: Duration = Duration::from_millis(200);
pub const RELAY_POLL: Duration = Duration::from_millis(250);
pub const RELAY_RETRY: Duration = Duration::from_secs(10);
pub const RELAY_POOL_RETRY: Duration = Duration::from_secs(60);
pub const GLOBAL_ANNOUNCE_POLL: Duration = Duration::from_secs(5);

pub const TRANSFER_GRACE: Duration = Duration::from_secs(120);
pub const CPU_TRANSFER_GRACE: Duration = Duration::from_secs(10);
pub const CPU_INTERACTIVE_GRACE: Duration = Duration::from_secs(3);
pub const UPLOAD_DISPLAY_GRACE: Duration = Duration::from_secs(5);
pub const POWER_TICK_INTERVAL: Duration = Duration::from_secs(10);

pub const VBLANK_HZ: u32 = 60;
pub const ANIMATION_INTERVAL: u32 = 2;
pub const BACKGROUND_INTERVAL: u32 = 6;
pub const IDLE_REFRESH_INTERVAL: u32 = VBLANK_HZ;
pub const SCREENSAVER_TIMEOUT_SYNCING: Duration = Duration::from_secs(10);
pub const SCREENSAVER_TIMEOUT_IDLE: Duration = Duration::from_secs(30);

pub const KEY_REPEAT_DELAY: u32 = 24;
pub const KEY_REPEAT_INTERVAL: u32 = 4;
pub const TOUCH_DRAG_THRESHOLD: i32 = 12;

pub const LOG_BUFFER_LINES: usize = 200;
pub const LOG_MAX_BYTES: u64 = 512 * 1024;
pub const LOG_HISTORY_MAX_LINES: usize = 2000;

pub const BROWSE_TEMPLATE_ID: &str = "__browse__";

pub const NEW_SHARE_TEMPLATES: &[(&str, &str, &str)] = &[
    ("vita-savedata", "Vita Games Saves", "ux0:user/00/savedata"),
    (
        "retroarch-saves",
        "RetroArch Savefiles",
        "ux0:data/retroarch/savefiles",
    ),
    (
        "retroarch-savetate",
        "RetroArch Savestates files",
        "ux0:data/retroarch/savestates",
    ),
    ("screenshots", "Vita Screenshots", "ux0:picture/SCREENSHOT"),
    ("music", "Music folder", "ux0:music"),
    (
        "__browse__",
        "Browse ux0: to pick any custom folder...",
        "ux0:",
    ),
];
