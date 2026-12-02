use std::io;
use std::sync::Arc;
use std::time::Duration;

use syncthing_core::session::PeerHandshakeResult;
use syncthing_core::{
    connect_and_sync, BepClusterConfig, BepHello, BepIndex, BepMessageType, DeviceIdentity,
    FsSyncStorage, SessionParams, SyncControl, SyncEvent, SyncTuning,
};

use super::fake_peer::{FakePeer, Received};

pub fn payloads(received: &[Received], wanted: BepMessageType) -> Vec<&[u8]> {
    received
        .iter()
        .filter(|(t, _)| *t == wanted)
        .map(|(_, p)| p.as_slice())
        .collect()
}

pub fn device_under_test() -> DeviceIdentity {
    DeviceIdentity::from_seed(&[7u8; 32]).expect("device identity")
}

pub fn hello_under_test(connections: i32) -> BepHello {
    let mut hello = BepHello::new("Test device", "syncthing-core-tests", "0.0.0");
    hello.num_connections = connections;
    hello
}

pub fn tuning(rescan: Duration, keepalive: Duration) -> SyncTuning {
    SyncTuning {
        rescan_interval: rescan,
        keepalive_interval: keepalive,
    }
}

pub fn control_with(rescan: Duration, keepalive: Duration) -> Arc<SyncControl> {
    SyncControl::with_tuning(tuning(rescan, keepalive))
}

pub fn run_session(
    peer: &FakePeer,
    storage: &FsSyncStorage,
    hello: &BepHello,
    control: Option<Arc<SyncControl>>,
    on_event: impl FnMut(SyncEvent),
) -> io::Result<PeerHandshakeResult> {
    let identity = device_under_test();
    let params = SessionParams {
        identity: &identity,
        hello,
        storage,
        expected_device_id: Some(peer.device_id),
        timeout: Duration::from_secs(4),
        control,
        secondary_inbox: None,
    };
    connect_and_sync(&params, peer.addr, on_event)
}

pub fn index_messages(received: &[Received]) -> Vec<BepIndex> {
    received
        .iter()
        .filter(|(t, _)| matches!(t, BepMessageType::Index | BepMessageType::IndexUpdate))
        .map(|(_, p)| BepIndex::decode(p).expect("index"))
        .collect()
}

pub fn announced_folders(payload: &[u8]) -> Vec<String> {
    BepClusterConfig::decode(payload)
        .expect("ClusterConfig")
        .folders
        .into_iter()
        .map(|f| f.id)
        .collect()
}
