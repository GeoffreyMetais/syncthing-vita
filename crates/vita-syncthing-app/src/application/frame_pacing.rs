pub use crate::domain::defaults::{
    ANIMATION_INTERVAL, BACKGROUND_INTERVAL, IDLE_REFRESH_INTERVAL, VBLANK_HZ,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrameSignals {
    pub user_change: bool,
    pub background_change: bool,
    pub animating: bool,
}

#[derive(Debug, Clone)]
pub struct FramePacer {
    since_render: u32,
    pending_background: bool,
}

impl Default for FramePacer {
    fn default() -> Self {
        Self::new()
    }
}

impl FramePacer {
    pub fn new() -> Self {
        Self {
            since_render: IDLE_REFRESH_INTERVAL,
            pending_background: false,
        }
    }

    pub fn tick(&mut self, signals: FrameSignals) -> Option<u32> {
        self.since_render = self.since_render.saturating_add(1);
        self.pending_background |= signals.background_change;

        let render = signals.user_change
            || (signals.animating && self.since_render >= ANIMATION_INTERVAL)
            || (self.pending_background && self.since_render >= BACKGROUND_INTERVAL)
            || self.since_render >= IDLE_REFRESH_INTERVAL;
        if !render {
            return None;
        }
        let elapsed = self.since_render;
        self.since_render = 0;
        self.pending_background = false;
        Some(elapsed)
    }
}
