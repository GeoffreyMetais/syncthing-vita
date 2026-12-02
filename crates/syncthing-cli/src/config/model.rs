use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use syncthing_core::{
    DeviceId, DEFAULT_ANNOUNCE_SERVERS, DEFAULT_LOOKUP_SERVER, DEFAULT_RELAY_POOL,
};

use super::error::ConfigError;

pub const DEFAULT_DEVICE_NAME: &str = "syncthing-cli";
pub const DEFAULT_LISTEN: &str = "0.0.0.0:22000";
pub const DEFAULT_RESCAN_INTERVAL_SECS: u64 = 60;

pub const DYNAMIC_ADDRESS: &str = "dynamic";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub device_name: String,
    pub listen: String,
    pub local_discovery: bool,
    pub global_discovery: bool,
    pub relays: bool,
    pub rescan_interval_secs: u64,
    pub global_announce_servers: Vec<String>,
    pub global_lookup_servers: Vec<String>,
    pub relay_pool_url: String,
    pub static_relays: Vec<String>,
    pub devices: Vec<DeviceConfig>,
    pub folders: Vec<FolderConfig>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            device_name: DEFAULT_DEVICE_NAME.to_owned(),
            listen: DEFAULT_LISTEN.to_owned(),
            local_discovery: true,
            global_discovery: true,
            relays: true,
            rescan_interval_secs: DEFAULT_RESCAN_INTERVAL_SECS,
            global_announce_servers: DEFAULT_ANNOUNCE_SERVERS
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
            global_lookup_servers: vec![DEFAULT_LOOKUP_SERVER.to_owned()],
            relay_pool_url: DEFAULT_RELAY_POOL.to_owned(),
            static_relays: Vec::new(),
            devices: Vec::new(),
            folders: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeviceConfig {
    pub id: String,
    pub name: String,
    #[serde(default = "default_addresses")]
    pub addresses: Vec<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConfigFolderType {
    #[default]
    SendReceive,
    SendOnly,
    ReceiveOnly,
}

impl ConfigFolderType {
    pub fn to_bep(self) -> syncthing_core::FolderType {
        match self {
            Self::SendReceive => syncthing_core::FolderType::SendReceive,
            Self::SendOnly => syncthing_core::FolderType::SendOnly,
            Self::ReceiveOnly => syncthing_core::FolderType::ReceiveOnly,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SendReceive => "send-receive",
            Self::SendOnly => "send-only",
            Self::ReceiveOnly => "receive-only",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum FolderVersioningConfig {
    #[default]
    None,
    TrashCan {
        #[serde(default)]
        cleanout_days: u32,
    },
    Simple {
        #[serde(default = "default_simple_keep")]
        keep: usize,
    },
}

const fn default_simple_keep() -> usize {
    5
}

impl FolderVersioningConfig {
    pub fn to_core(self) -> syncthing_core::FileVersioning {
        match self {
            Self::None => syncthing_core::FileVersioning::None,
            Self::TrashCan { cleanout_days } => {
                syncthing_core::FileVersioning::TrashCan { cleanout_days }
            }
            Self::Simple { keep } => syncthing_core::FileVersioning::Simple { keep },
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FolderConfig {
    pub id: String,
    pub label: String,
    pub path: PathBuf,
    pub devices: Vec<String>,
    pub folder_type: ConfigFolderType,
    #[serde(skip_serializing_if = "is_false")]
    pub receive_only: bool,
    pub paused: bool,
    #[serde(default, skip_serializing_if = "is_versioning_none")]
    pub versioning: FolderVersioningConfig,
}

fn is_false(v: &bool) -> bool {
    !*v
}

fn is_versioning_none(v: &FolderVersioningConfig) -> bool {
    *v == FolderVersioningConfig::None
}

pub(crate) fn default_addresses() -> Vec<String> {
    vec![DYNAMIC_ADDRESS.to_owned()]
}

impl DeviceConfig {
    pub fn device_id(&self) -> Option<DeviceId> {
        parse_device_id(&self.id).ok()
    }
}

impl FolderConfig {
    pub fn effective_folder_type(&self) -> ConfigFolderType {
        if self.folder_type == ConfigFolderType::SendReceive && self.receive_only {
            ConfigFolderType::ReceiveOnly
        } else {
            self.folder_type
        }
    }

    pub fn device_ids(&self) -> Vec<DeviceId> {
        self.devices
            .iter()
            .filter_map(|entry| parse_device_id(entry).ok())
            .collect()
    }
}

pub fn parse_device_id(input: &str) -> Result<DeviceId, ConfigError> {
    let trimmed = input.trim();
    let id = DeviceId::parse_user_id(trimmed)
        .map_err(|e| ConfigError::InvalidDeviceId(format!("`{trimmed}`: {e}")))?;
    if id.is_short_placeholder() {
        return Err(ConfigError::InvalidDeviceId(format!(
            "`{trimmed}`: a full device ID is required"
        )));
    }
    Ok(id)
}

pub(crate) fn is_device(entry: &str, id: &DeviceId) -> bool {
    parse_device_id(entry).ok() == Some(*id)
}
