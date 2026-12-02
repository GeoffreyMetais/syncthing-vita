use std::net::SocketAddr;

use crate::bep::BepFolder;
use crate::device_id::DeviceId;

#[derive(Debug, Clone)]
pub enum SyncEvent {
    PeerConnected {
        peer_addr: SocketAddr,
        peer_device_id: DeviceId,
        peer_name: String,
        client_version: String,
    },
    ClusterConfigReceived {
        peer_device_id: DeviceId,
        folders: Vec<BepFolder>,
    },
    DevicesIntroduced {
        introducer: DeviceId,
        devices: Vec<(DeviceId, String)>,
    },
    FileUpToDate {
        folder: String,
        name: String,
        size: u64,
    },
    BlockDownloaded {
        folder: String,
        name: String,
        offset: u64,
        size: usize,
        total_size: u64,
    },
    FileSynced {
        folder: String,
        name: String,
        blocks_downloaded: usize,
        bytes_downloaded: u64,
        total_size: u64,
    },
    LocalIndexPublished {
        folder: String,
        file_count: usize,
    },
    BlockUploaded {
        folder: String,
        name: String,
        offset: u64,
        size: usize,
    },
    SyncCycleCompleted {
        peer_device_id: DeviceId,
        active_connections: usize,
        files_up_to_date: usize,
        files_downloaded: usize,
        bytes_downloaded: u64,
        blocks_uploaded: usize,
        bytes_uploaded: u64,
    },
    FolderUnavailable {
        folder: String,
        error: String,
    },
    LocalChangeApplied {
        folder: String,
        description: String,
    },
    LocalChangesReverted {
        folder: String,
        reverted: usize,
    },
    RemoteChangesOverridden {
        folder: String,
        overridden: usize,
    },
    FileError {
        folder: String,
        name: String,
        error: String,
    },
    SessionEnded {
        peer_device_id: DeviceId,
        reason: String,
    },
}
