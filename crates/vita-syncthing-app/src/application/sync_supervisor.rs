use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::time::Instant;

use syncthing_core::{DeviceIdentity, SyncControl};

use crate::application::{DeviceOfferService, FolderOfferService, ShareService, SyncCoordinator};
use crate::domain::defaults::{AUTO_RECONNECT_DELAY, QUIT_WORKER_WAIT};
use crate::domain::{AppState, KnownDevice, ModalDialog, UiText};
use crate::infrastructure::{spawn_sync_worker, wait_for_worker, ConfigRepository, WorkerMsg};

pub struct SyncSupervisor {
    identity: DeviceIdentity,
    worker_rx: Option<Receiver<WorkerMsg>>,
    control: Option<Arc<SyncControl>>,
    last_finished: Instant,
}

impl SyncSupervisor {
    pub fn new(identity: DeviceIdentity) -> Self {
        Self {
            identity,
            worker_rx: None,
            control: None,
            last_finished: Instant::now(),
        }
    }

    pub fn is_running(&self) -> bool {
        self.worker_rx.is_some()
    }

    pub fn start_at_launch(&mut self, state: &mut AppState, repo: &ConfigRepository) {
        let approved = state.approved_devices();
        let dial = state.sync_peers();
        if approved.is_empty() {
            state.peer_label = UiText::NoPeerLinked;
            state.status_line = UiText::SelectDeviceToConnect;
        }
        self.spawn(state, repo, approved, dial);
    }

    pub fn start_sync(&mut self, state: &mut AppState, repo: &ConfigRepository) {
        state.auto_reconnect_enabled = true;
        if self.is_running() && state.session_connected && !state.config_dirty {
            state.prepare_manual_sync();
            ShareService::log_event(
                state,
                repo,
                "Triggering live local rescan over persistent 1+2 connection...",
            );
            if let Some(control) = &self.control {
                control.request_rescan();
            }
            return;
        }
        self.request_stop();
        state.config_dirty = false;
        state.reset_sessions();
        state.prepare_manual_sync();
        ShareService::log_event(state, repo, "Starting BEP/1.0 synchronization...");
        let approved = state.approved_devices();
        let dial = approved.clone();
        self.spawn(state, repo, approved, dial);
    }

    pub fn request_discovery(&self) -> bool {
        match &self.control {
            Some(control) => {
                control.request_discovery();
                true
            }
            None => false,
        }
    }

    pub fn shutdown(&mut self) {
        self.request_stop();
        wait_for_worker(QUIT_WORKER_WAIT);
    }

    pub fn tick(&mut self, state: &mut AppState, repo: &ConfigRepository) -> bool {
        let mut changed = false;

        if let (Some(control), false) = (&self.control, state.config_dirty) {
            for folder_id in std::mem::take(&mut state.pending_reverts) {
                control.request_revert(&folder_id);
            }
        }

        if state.config_dirty && state.modal == ModalDialog::None {
            changed = true;
            state.config_dirty = false;
            self.request_stop();
            self.worker_rx = None;
            self.control = None;
            state.reset_sessions();
            state.sync_in_progress = false;
            let approved = state.approved_devices();
            let dial = state.sync_peers();
            self.spawn(state, repo, approved, dial);
        }

        let was_running = self.is_running();
        changed |= SyncCoordinator::process_worker_messages(state, repo, &mut self.worker_rx);
        DeviceOfferService::prompt_next(state);
        FolderOfferService::prompt_next(state);
        if was_running && !self.is_running() {
            self.control = None;
            self.last_finished = Instant::now();
        }

        if !self.is_running()
            && state.auto_reconnect_enabled
            && self.last_finished.elapsed() >= AUTO_RECONNECT_DELAY
        {
            changed = true;
            let approved = state.approved_devices();
            let dial = state.sync_peers();
            self.spawn(state, repo, approved, dial);
        }
        changed
    }

    fn request_stop(&self) {
        if let Some(control) = &self.control {
            control.request_stop();
        }
    }

    fn spawn(
        &mut self,
        state: &mut AppState,
        repo: &ConfigRepository,
        approved: Vec<KnownDevice>,
        dial: Vec<KnownDevice>,
    ) {
        if !dial.is_empty() {
            state.progress_pct = None;
        }
        let offered = std::mem::take(&mut state.pending_folder_offers);
        let (rx, control) = spawn_sync_worker(
            repo.base_data_dir(),
            self.identity.clone(),
            state.shares.clone(),
            approved,
            dial,
            offered,
        );
        self.worker_rx = Some(rx);
        self.control = Some(control);
    }
}
