use std::time::Duration;

pub use crate::domain::defaults::{CPU_INTERACTIVE_GRACE, CPU_TRANSFER_GRACE, TRANSFER_GRACE};

pub fn should_block_standby(
    sync_active: bool,
    charging: bool,
    since_last_transfer: Option<Duration>,
) -> bool {
    if !sync_active {
        return false;
    }
    charging || since_last_transfer.is_some_and(|d| d <= TRANSFER_GRACE)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CpuClock {
    Low,
    Medium,
    Full,
}

impl CpuClock {
    pub fn mhz(self) -> u32 {
        match self {
            CpuClock::Low => 111,
            CpuClock::Medium => 222,
            CpuClock::Full => 333,
        }
    }
}

pub fn cpu_clock(
    initial_sync: bool,
    since_last_transfer: Option<Duration>,
    since_last_input: Duration,
    camera_active: bool,
) -> CpuClock {
    if initial_sync || since_last_transfer.is_some_and(|d| d <= CPU_TRANSFER_GRACE) {
        CpuClock::Full
    } else if camera_active || since_last_input <= CPU_INTERACTIVE_GRACE {
        CpuClock::Medium
    } else {
        CpuClock::Low
    }
}
