use std::collections::VecDeque;
use std::time::Instant;

use super::control::SyncControl;
use super::events::SyncEvent;
use super::tuning::SyncTuning;
use crate::bep::{BepDeviceCompression, BepHello, BepMessageType};
use crate::cert::DeviceIdentity;
use crate::device_id::DeviceId;
use crate::storage::FsSyncStorage;

#[derive(Debug, Default, Clone, Copy)]
pub struct SyncStats {
    pub files_up_to_date: usize,
    pub files_downloaded: usize,
    pub bytes_downloaded: u64,
    pub blocks_uploaded: usize,
    pub bytes_uploaded: u64,
}

impl SyncStats {
    pub fn cycle_completed(
        &self,
        peer_device_id: DeviceId,
        active_connections: usize,
    ) -> SyncEvent {
        SyncEvent::SyncCycleCompleted {
            peer_device_id,
            active_connections,
            files_up_to_date: self.files_up_to_date,
            files_downloaded: self.files_downloaded,
            bytes_downloaded: self.bytes_downloaded,
            blocks_uploaded: self.blocks_uploaded,
            bytes_uploaded: self.bytes_uploaded,
        }
    }
}

pub struct SessionContext<'a> {
    pub identity: &'a DeviceIdentity,
    pub hello: &'a BepHello,
    pub storage: &'a FsSyncStorage,
    pub peer_device_id: DeviceId,
    pub peer_compression: BepDeviceCompression,
    pub stats: SyncStats,
    pub control: Option<&'a SyncControl>,
    pub tuning: SyncTuning,
    deferred: VecDeque<(BepMessageType, Vec<u8>)>,
    incomplete_folders: Vec<String>,
    last_keepalive: Instant,
    next_request_id: i32,
    peer_connected: bool,
    on_event: &'a mut dyn FnMut(SyncEvent),
}

impl<'a> SessionContext<'a> {
    pub fn new(
        identity: &'a DeviceIdentity,
        hello: &'a BepHello,
        storage: &'a FsSyncStorage,
        peer_device_id: DeviceId,
        on_event: &'a mut dyn FnMut(SyncEvent),
    ) -> Self {
        Self {
            identity,
            hello,
            storage,
            peer_device_id,
            peer_compression: BepDeviceCompression::Metadata,
            stats: SyncStats::default(),
            control: None,
            tuning: SyncTuning::default(),
            deferred: VecDeque::new(),
            incomplete_folders: Vec::new(),
            last_keepalive: Instant::now(),
            next_request_id: 1,
            peer_connected: false,
            on_event,
        }
    }

    pub fn own_id(&self) -> DeviceId {
        self.identity.device_id
    }

    pub fn is_stop_requested(&self) -> bool {
        self.control.is_some_and(|c| c.is_stop_requested())
    }

    pub fn set_control(&mut self, control: &'a SyncControl) {
        self.tuning = control.tuning();
        self.control = Some(control);
    }

    pub fn defer_message(&mut self, msg_type: BepMessageType, payload: Vec<u8>) {
        self.deferred.push_back((msg_type, payload));
    }

    pub fn take_deferred_message(&mut self) -> Option<(BepMessageType, Vec<u8>)> {
        self.deferred.pop_front()
    }

    pub fn mark_folder_incomplete(&mut self, folder_id: &str) {
        if !self.incomplete_folders.iter().any(|f| f == folder_id) {
            self.incomplete_folders.push(folder_id.to_owned());
        }
    }

    pub fn take_incomplete_folders(&mut self) -> Vec<String> {
        std::mem::take(&mut self.incomplete_folders)
    }

    pub fn keepalive_due(&mut self) -> bool {
        if self.last_keepalive.elapsed() < self.tuning.keepalive_interval {
            return false;
        }
        self.last_keepalive = Instant::now();
        true
    }

    pub fn emit(&mut self, event: SyncEvent) {
        if matches!(event, SyncEvent::PeerConnected { .. }) {
            self.peer_connected = true;
        }
        (self.on_event)(event);
    }

    pub fn peer_connected(&self) -> bool {
        self.peer_connected
    }

    pub fn emit_cycle_completed(&mut self, active_connections: usize) {
        let event = self
            .stats
            .cycle_completed(self.peer_device_id, active_connections);
        self.emit(event);
    }

    pub fn next_request_id(&mut self) -> i32 {
        let id = self.next_request_id;
        self.next_request_id = self.next_request_id.wrapping_add(1).max(1);
        id
    }
}
