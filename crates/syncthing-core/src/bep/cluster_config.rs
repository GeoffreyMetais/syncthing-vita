use std::io;

use crate::device_id::DeviceId;
use crate::proto::{decode_varint, encode_bytes_field, encode_varint_field, WireIter};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BepDeviceCompression {
    #[default]
    Metadata = 0,
    Never = 1,
    Always = 2,
}

impl BepDeviceCompression {
    pub fn from_wire(v: u64) -> Self {
        match v {
            0 => Self::Metadata,
            1 => Self::Never,
            2 => Self::Always,
            _ => Self::Metadata,
        }
    }

    pub fn wire_value(self) -> u64 {
        self as u64
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BepClusterDevice {
    pub id: DeviceId,
    pub name: String,
    pub compression: BepDeviceCompression,
    pub introducer: bool,
}

impl Default for BepClusterDevice {
    fn default() -> Self {
        Self {
            id: DeviceId([0u8; 32]),
            name: String::new(),
            compression: BepDeviceCompression::default(),
            introducer: false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BepFolder {
    pub id: String,
    pub label: String,
    pub folder_type: FolderType,
    pub ignore_permissions: bool,
    pub ignore_delete: bool,
    pub device_ids: Vec<DeviceId>,
    pub devices: Vec<BepClusterDevice>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FolderType {
    #[default]
    SendReceive,
    SendOnly,
    ReceiveOnly,
    ReceiveEncrypted,
}

impl FolderType {
    pub fn wire_value(self) -> u64 {
        match self {
            Self::SendReceive => 0,
            Self::SendOnly => 1,
            Self::ReceiveOnly => 2,
            Self::ReceiveEncrypted => 3,
        }
    }

    pub fn from_wire(v: u64) -> Self {
        match v {
            1 => Self::SendOnly,
            2 => Self::ReceiveOnly,
            3 => Self::ReceiveEncrypted,
            _ => Self::SendReceive,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct FolderIndexState {
    pub index_id: u64,
    pub max_sequence: i64,
    pub paused: bool,
    pub folder_type: FolderType,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BepClusterConfig {
    pub folders: Vec<BepFolder>,
    pub secondary: bool,
}

impl BepClusterConfig {
    pub fn decode(payload: &[u8]) -> io::Result<Self> {
        let mut folders = Vec::new();
        let mut secondary = false;
        for item in WireIter::new(payload) {
            let (field_num, wire_type, data) = item?;
            match (field_num, wire_type) {
                (1, 2) => folders.push(Self::decode_folder(data)?),
                (2, 0) => {
                    let (v, _) = decode_varint(data)?;
                    secondary = v != 0;
                }
                _ => {}
            }
        }
        Ok(Self { folders, secondary })
    }

    pub fn encode_secondary() -> Vec<u8> {
        let mut out = Vec::with_capacity(4);
        encode_varint_field(&mut out, 2, 1);
        out
    }

    pub fn decode_peer_compression(payload: &[u8], peer_id: &DeviceId) -> BepDeviceCompression {
        for item in WireIter::new(payload) {
            let Ok((field_num, wire_type, data)) = item else {
                break;
            };
            if field_num != 1 || wire_type != 2 {
                continue;
            }
            for f_item in WireIter::new(data) {
                let Ok((ff, fw, fdata)) = f_item else {
                    break;
                };
                if ff != 16 || fw != 2 {
                    continue;
                }
                let mut dev_id: Option<DeviceId> = None;
                let mut compression = BepDeviceCompression::Metadata;
                for d_item in WireIter::new(fdata) {
                    let Ok((df, dw, ddata)) = d_item else {
                        break;
                    };
                    match (df, dw) {
                        (1, 2) if ddata.len() == 32 => {
                            let mut raw = [0u8; 32];
                            raw.copy_from_slice(ddata);
                            dev_id = Some(DeviceId(raw));
                        }
                        (4, 0) => {
                            if let Ok((v, _)) = decode_varint(ddata) {
                                compression = BepDeviceCompression::from_wire(v);
                            }
                        }
                        _ => {}
                    }
                }
                if dev_id.is_some_and(|id| id.matches_peer(peer_id)) {
                    return compression;
                }
            }
        }
        BepDeviceCompression::Metadata
    }

    fn decode_folder(bytes: &[u8]) -> io::Result<BepFolder> {
        let mut id = String::new();
        let mut label = String::new();
        let mut folder_type = FolderType::SendReceive;
        let mut ignore_permissions = false;
        let mut ignore_delete = false;
        let mut device_ids = Vec::new();
        let mut devices = Vec::new();

        for item in WireIter::new(bytes) {
            let (field_num, wire_type, data) = item?;
            match (field_num, wire_type) {
                (1, 2) => id = String::from_utf8_lossy(data).into_owned(),
                (2, 2) => label = String::from_utf8_lossy(data).into_owned(),
                (3, 0) => {
                    let (v, _) = decode_varint(data)?;
                    folder_type = FolderType::from_wire(v);
                }
                (4, 0) => {
                    let (v, _) = decode_varint(data)?;
                    ignore_permissions = v != 0;
                }
                (5, 0) => {
                    let (v, _) = decode_varint(data)?;
                    ignore_delete = v != 0;
                }
                (16, 2) => {
                    if let Some(dev) = Self::decode_cluster_device(data)? {
                        device_ids.push(dev.id);
                        devices.push(dev);
                    }
                }
                _ => {}
            }
        }

        Ok(BepFolder {
            id,
            label,
            folder_type,
            ignore_permissions,
            ignore_delete,
            device_ids,
            devices,
        })
    }

    fn decode_cluster_device(bytes: &[u8]) -> io::Result<Option<BepClusterDevice>> {
        let mut dev_id: Option<DeviceId> = None;
        let mut name = String::new();
        let mut compression = BepDeviceCompression::Metadata;
        let mut introducer = false;

        for dev_item in WireIter::new(bytes) {
            let (df, dw, ddata) = dev_item?;
            match (df, dw) {
                (1, 2) if ddata.len() == 32 => {
                    let mut raw = [0u8; 32];
                    raw.copy_from_slice(ddata);
                    dev_id = Some(DeviceId(raw));
                }
                (2, 2) => name = String::from_utf8_lossy(ddata).into_owned(),
                (4, 0) => {
                    let (v, _) = decode_varint(ddata)?;
                    compression = BepDeviceCompression::from_wire(v);
                }
                (7, 0) => {
                    let (v, _) = decode_varint(ddata)?;
                    introducer = v != 0;
                }
                _ => {}
            }
        }

        Ok(dev_id.map(|id| BepClusterDevice {
            id,
            name,
            compression,
            introducer,
        }))
    }

    pub fn encode_for_peers(
        folders: &[(BepFolder, FolderIndexState)],
        own_id: DeviceId,
        own_name: &str,
        peer_id: DeviceId,
    ) -> Vec<u8> {
        Self::encode_for_peers_with_compression(
            folders,
            own_id,
            own_name,
            peer_id,
            BepDeviceCompression::Metadata,
        )
    }

    pub fn encode_for_peers_with_compression(
        folders: &[(BepFolder, FolderIndexState)],
        own_id: DeviceId,
        own_name: &str,
        peer_id: DeviceId,
        compression: BepDeviceCompression,
    ) -> Vec<u8> {
        let mut out = Vec::new();

        for (folder, state) in folders {
            let mut folder_buf = Vec::new();
            encode_bytes_field(&mut folder_buf, 1, folder.id.as_bytes());
            if !folder.label.is_empty() {
                encode_bytes_field(&mut folder_buf, 2, folder.label.as_bytes());
            }
            if state.folder_type != FolderType::SendReceive {
                encode_varint_field(&mut folder_buf, 3, state.folder_type.wire_value());
            }
            if folder.ignore_permissions {
                encode_varint_field(&mut folder_buf, 4, 1);
            }
            if folder.ignore_delete {
                encode_varint_field(&mut folder_buf, 5, 1);
            }
            if state.paused {
                encode_varint_field(&mut folder_buf, 7, 1);
            }

            {
                let mut dev_buf = Vec::new();
                encode_bytes_field(&mut dev_buf, 1, &own_id.0);
                if !own_name.is_empty() {
                    encode_bytes_field(&mut dev_buf, 2, own_name.as_bytes());
                }
                encode_bytes_field(&mut dev_buf, 3, b"dynamic");
                if compression != BepDeviceCompression::Metadata {
                    encode_varint_field(&mut dev_buf, 4, compression.wire_value());
                }
                if state.max_sequence > 0 {
                    encode_varint_field(&mut dev_buf, 6, state.max_sequence as u64);
                }
                if state.index_id != 0 {
                    encode_varint_field(&mut dev_buf, 8, state.index_id);
                }
                encode_bytes_field(&mut folder_buf, 16, &dev_buf);
            }

            let mut peer_encoded = false;
            for dev in &folder.devices {
                if dev.id.matches_peer(&own_id) {
                    continue;
                }
                let is_peer = dev.id.matches_peer(&peer_id);
                if is_peer {
                    peer_encoded = true;
                }
                let dev_comp = if is_peer && compression != BepDeviceCompression::Metadata {
                    compression
                } else {
                    dev.compression
                };
                encode_device_entry(
                    &mut folder_buf,
                    dev.id,
                    &dev.name,
                    dev_comp,
                    if is_peer { false } else { dev.introducer },
                );
            }
            for &id in &folder.device_ids {
                if id.matches_peer(&own_id) || folder.devices.iter().any(|d| d.id.matches_peer(&id))
                {
                    continue;
                }
                let is_peer = id.matches_peer(&peer_id);
                if is_peer {
                    peer_encoded = true;
                }
                encode_device_entry(
                    &mut folder_buf,
                    id,
                    "",
                    if is_peer {
                        compression
                    } else {
                        BepDeviceCompression::Metadata
                    },
                    false,
                );
            }
            if !peer_encoded {
                encode_device_entry(&mut folder_buf, peer_id, "", compression, false);
            }

            encode_bytes_field(&mut out, 1, &folder_buf);
        }

        out
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for folder in &self.folders {
            let mut folder_buf = Vec::new();
            encode_bytes_field(&mut folder_buf, 1, folder.id.as_bytes());
            if !folder.label.is_empty() {
                encode_bytes_field(&mut folder_buf, 2, folder.label.as_bytes());
            }
            if folder.folder_type != FolderType::SendReceive {
                encode_varint_field(&mut folder_buf, 3, folder.folder_type.wire_value());
            }
            if folder.ignore_permissions {
                encode_varint_field(&mut folder_buf, 4, 1);
            }
            if folder.ignore_delete {
                encode_varint_field(&mut folder_buf, 5, 1);
            }
            for dev in &folder.devices {
                encode_device_entry(
                    &mut folder_buf,
                    dev.id,
                    &dev.name,
                    dev.compression,
                    dev.introducer,
                );
            }
            for &id in &folder.device_ids {
                if !folder.devices.iter().any(|d| d.id.matches_peer(&id)) {
                    encode_device_entry(
                        &mut folder_buf,
                        id,
                        "",
                        BepDeviceCompression::Metadata,
                        false,
                    );
                }
            }
            encode_bytes_field(&mut out, 1, &folder_buf);
        }
        if self.secondary {
            encode_varint_field(&mut out, 2, 1);
        }
        out
    }
}

fn encode_device_entry(
    folder_buf: &mut Vec<u8>,
    id: DeviceId,
    name: &str,
    compression: BepDeviceCompression,
    introducer: bool,
) {
    let mut dev_buf = Vec::new();
    encode_bytes_field(&mut dev_buf, 1, &id.0);
    if !name.is_empty() {
        encode_bytes_field(&mut dev_buf, 2, name.as_bytes());
    }
    encode_bytes_field(&mut dev_buf, 3, b"dynamic");
    if compression != BepDeviceCompression::Metadata {
        encode_varint_field(&mut dev_buf, 4, compression.wire_value());
    }
    if introducer {
        encode_varint_field(&mut dev_buf, 7, 1);
    }
    encode_bytes_field(folder_buf, 16, &dev_buf);
}
