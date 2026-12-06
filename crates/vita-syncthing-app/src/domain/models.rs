use syncthing_core::DeviceId;

use crate::domain::ui_text::UiText;

pub const VISIBLE_DEVICES: usize = 5;

pub const BROWSER_ROWS: usize = 8;

pub const VISIBLE_SHARES: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    English = 0,
    French = 1,
    Spanish = 2,
    German = 3,
    Italian = 4,
}

impl Language {
    pub const ALL: [Language; 5] = [
        Language::English,
        Language::French,
        Language::Spanish,
        Language::German,
        Language::Italian,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::French => "Français",
            Language::Spanish => "Español",
            Language::German => "Deutsch",
            Language::Italian => "Italiano",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Language::English => Language::French,
            Language::French => Language::Spanish,
            Language::Spanish => Language::German,
            Language::German => Language::Italian,
            Language::Italian => Language::English,
        }
    }

    pub const fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::French => "fr",
            Language::Spanish => "es",
            Language::German => "de",
            Language::Italian => "it",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        let code = s.trim().to_ascii_lowercase();
        Self::ALL.into_iter().find(|l| l.code() == code)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LanguagePreference {
    #[default]
    System,
    Fixed(Language),
}

impl LanguagePreference {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Fixed(lang) => lang.code(),
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        if s.trim().eq_ignore_ascii_case("system") {
            return Some(Self::System);
        }
        Language::from_code(s).map(Self::Fixed)
    }

    pub fn next(self) -> Self {
        match self {
            Self::System => Self::Fixed(Language::English),
            Self::Fixed(Language::Italian) => Self::System,
            Self::Fixed(lang) => Self::Fixed(lang.next()),
        }
    }

    pub const fn resolve(self, system: Language) -> Language {
        match self {
            Self::System => system,
            Self::Fixed(lang) => lang,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncActivity {
    Downloading,
    Uploading,
    Ready,
    Idle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    Dark = 0,
    #[default]
    Oled = 1,
    SyncthingDark = 2,
    SyncthingLight = 3,
}

impl ThemeMode {
    pub const fn next(self) -> Self {
        match self {
            Self::Oled => Self::Dark,
            Self::Dark => Self::SyncthingDark,
            Self::SyncthingDark => Self::SyncthingLight,
            Self::SyncthingLight => Self::Oled,
        }
    }

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Oled => "oled",
            Self::SyncthingDark => "syncthing-dark",
            Self::SyncthingLight => "syncthing-light",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "dark" | "0" => Some(Self::Dark),
            "oled" | "1" => Some(Self::Oled),
            "syncthing-dark" | "syncthing_dark" | "2" => Some(Self::SyncthingDark),
            "syncthing-light" | "syncthing_light" | "3" => Some(Self::SyncthingLight),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Dashboard = 0,
    FolderPicker = 1,
    Settings = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerMode {
    AcceptedShareTarget,
    CreateNewShare,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalDialog {
    None,
    CreateShare {
        selected_idx: usize,
    },
    ManageDevices {
        share_idx: usize,
        selected_dev_idx: usize,
    },
    AddDeviceById {
        return_share_idx: Option<usize>,
        keypad_idx: usize,
    },
    ScanDeviceQr {
        return_share_idx: Option<usize>,
    },
    ShowDeviceId,
    ConfirmQuit,
    ConfirmDeleteShare {
        share_idx: usize,
    },
    ConfirmRevertShare {
        share_idx: usize,
    },
    FolderOffer {
        offer_idx: usize,
    },
    DeviceOffer {
        offer_idx: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownDevice {
    pub device_id: DeviceId,
    pub name: String,
    pub address: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ShareMode {
    #[default]
    ReadWrite,
    ReadOnly,
    SendOnly,
}

impl ShareMode {
    pub fn toggled(self) -> Self {
        match self {
            Self::ReadWrite => Self::ReadOnly,
            Self::ReadOnly => Self::SendOnly,
            Self::SendOnly => Self::ReadWrite,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::ReadWrite => "rw",
            Self::ReadOnly => "ro",
            Self::SendOnly => "so",
        }
    }

    pub fn from_code(code: &str) -> Self {
        match code.trim() {
            "ro" => Self::ReadOnly,
            "so" => Self::SendOnly,
            _ => Self::ReadWrite,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShareConfigEntry {
    pub folder_id: String,
    pub label: String,
    pub target_path: String,
    pub enabled: bool,
    pub mode: ShareMode,
    pub shared_devices: Vec<DeviceId>,
}

impl ShareConfigEntry {
    pub fn is_linked_to(&self, device: &DeviceId) -> bool {
        self.shared_devices.iter().any(|id| id.matches_peer(device))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderOffer {
    pub folder_id: String,
    pub label: String,
    pub device_id: DeviceId,
    pub snoozed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IgnoredFolder {
    pub folder_id: String,
    pub device_id: DeviceId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceOffer {
    pub device_id: DeviceId,
    pub address: String,
    pub via_relay: bool,
    pub snoozed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CameraPreview {
    pub width: usize,
    pub height: usize,
    pub gray: Vec<u8>,
}

impl CameraPreview {
    pub fn has_frame(&self) -> bool {
        self.width > 0 && self.height > 0 && self.gray.len() == self.width * self.height
    }

    pub fn clear(&mut self) {
        self.width = 0;
        self.height = 0;
        self.gray.clear();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickerItem {
    pub label: UiText,
    pub path: String,
    pub is_preset: bool,
    pub template: Option<usize>,
    pub is_shared: bool,
}

pub use crate::domain::defaults::{BROWSE_TEMPLATE_ID, NEW_SHARE_TEMPLATES};

pub const ADD_DEVICE_KEYPAD: &[&str; 36] = &[
    "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S",
    "T", "U", "V", "W", "X", "Y", "Z", "-", "2", "3", "4", "5", "6", "7", "Bksp", "Clear", "Add",
];

pub fn fmt_size(b: usize) -> String {
    if b < 1024 {
        format!("{} B", b)
    } else if b < 1024 * 1024 {
        format!("{:.1} KB", (b as f64) / 1024.0)
    } else {
        format!("{:.1} MB", (b as f64) / (1024.0 * 1024.0))
    }
}
