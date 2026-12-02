use std::net::SocketAddr;

use crate::bep::{BepFolder, BepHello};
use crate::device_id::DeviceId;

#[derive(Debug, Clone)]
pub enum SyncSessionStatus {
    AwaitingPairing,
    ClosedByPeer(String),
    Active {
        shared_folders: Vec<BepFolder>,
        files_up_to_date: usize,
        files_downloaded: usize,
        bytes_downloaded: u64,
        blocks_uploaded: usize,
        bytes_uploaded: u64,
    },
}

#[derive(Debug, Clone)]
pub struct PeerHandshakeResult {
    pub peer_addr: SocketAddr,
    pub peer_device_id: DeviceId,
    pub peer_hello: Option<BepHello>,
    pub session_status: SyncSessionStatus,
}
