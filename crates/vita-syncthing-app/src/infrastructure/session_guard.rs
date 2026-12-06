use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use syncthing_core::DeviceId;

#[derive(Debug)]
pub struct ConnectionSlots {
    in_use: AtomicUsize,
    limit: usize,
}

#[derive(Debug)]
pub struct ConnectionSlot {
    slots: Arc<ConnectionSlots>,
}

impl ConnectionSlots {
    pub fn new(limit: usize) -> Self {
        Self {
            in_use: AtomicUsize::new(0),
            limit,
        }
    }

    pub fn try_take(self: &Arc<Self>) -> Option<ConnectionSlot> {
        let mut current = self.in_use.load(Ordering::Acquire);
        loop {
            if current >= self.limit {
                return None;
            }
            match self.in_use.compare_exchange_weak(
                current,
                current + 1,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => {
                    return Some(ConnectionSlot {
                        slots: Arc::clone(self),
                    });
                }
                Err(actual) => current = actual,
            }
        }
    }

    pub fn in_use(&self) -> usize {
        self.in_use.load(Ordering::Acquire)
    }
}

impl Drop for ConnectionSlot {
    fn drop(&mut self) {
        self.slots.in_use.fetch_sub(1, Ordering::AcqRel);
    }
}

#[derive(Debug)]
pub struct SessionClaims {
    max_sessions: usize,
    active: Mutex<Vec<(DeviceId, bool)>>,
}

#[derive(Debug)]
pub struct SessionClaim {
    claims: Arc<SessionClaims>,
    device_id: DeviceId,
}

impl SessionClaims {
    pub fn new(max_sessions: usize) -> Self {
        Self {
            max_sessions,
            active: Mutex::new(Vec::new()),
        }
    }

    pub fn try_claim(self: &Arc<Self>, device_id: DeviceId) -> Option<SessionClaim> {
        let mut active = self.active.lock().unwrap_or_else(|p| p.into_inner());
        if active.len() >= self.max_sessions
            || active.iter().any(|(id, _)| id.matches_peer(&device_id))
        {
            return None;
        }
        active.push((device_id, false));
        Some(SessionClaim {
            claims: Arc::clone(self),
            device_id,
        })
    }

    pub fn mark_established(&self, device_id: &DeviceId) {
        let mut active = self.active.lock().unwrap_or_else(|p| p.into_inner());
        for (id, established) in active.iter_mut() {
            if id.matches_peer(device_id) {
                *established = true;
            }
        }
    }

    pub fn is_claimed(&self, device_id: &DeviceId) -> bool {
        let active = self.active.lock().unwrap_or_else(|p| p.into_inner());
        active.iter().any(|(id, _)| id.matches_peer(device_id))
    }

    pub fn claimed_ids(&self) -> Vec<DeviceId> {
        let active = self.active.lock().unwrap_or_else(|p| p.into_inner());
        active.iter().map(|(id, _)| *id).collect()
    }

    pub fn established_ids(&self) -> Vec<DeviceId> {
        let active = self.active.lock().unwrap_or_else(|p| p.into_inner());
        active
            .iter()
            .filter_map(|(id, established)| established.then_some(*id))
            .collect()
    }
}

impl Drop for SessionClaim {
    fn drop(&mut self) {
        let mut active = self.claims.active.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(pos) = active.iter().position(|(id, _)| *id == self.device_id) {
            active.swap_remove(pos);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnknownReport {
    First,
    Quiet,
    LimitReached,
}

#[derive(Debug, Default)]
struct UnknownLogState {
    seen: HashSet<DeviceId>,
    limit_reported: bool,
}

#[derive(Debug)]
pub struct UnknownDeviceLog {
    limit: usize,
    state: Mutex<UnknownLogState>,
}

impl UnknownDeviceLog {
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            state: Mutex::new(UnknownLogState::default()),
        }
    }

    pub fn record(&self, device_id: DeviceId) -> UnknownReport {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        if state.seen.contains(&device_id) {
            return UnknownReport::Quiet;
        }
        if state.seen.len() < self.limit {
            state.seen.insert(device_id);
            return UnknownReport::First;
        }
        if state.limit_reported {
            UnknownReport::Quiet
        } else {
            state.limit_reported = true;
            UnknownReport::LimitReached
        }
    }
}
