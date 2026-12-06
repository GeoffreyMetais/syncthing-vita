use std::sync::Arc;
use std::time::Duration;

use super::control::SyncControl;
use super::secondary::SecondaryInbox;
use crate::bep::BepHello;
use crate::cert::DeviceIdentity;
use crate::device_id::DeviceId;
use crate::storage::FsSyncStorage;

#[derive(Clone)]
pub struct SessionParams<'a> {
    pub identity: &'a DeviceIdentity,
    pub hello: &'a BepHello,
    pub storage: &'a FsSyncStorage,
    pub expected_device_id: Option<DeviceId>,
    pub timeout: Duration,
    pub control: Option<Arc<SyncControl>>,
    pub secondary_inbox: Option<Arc<SecondaryInbox>>,
}
