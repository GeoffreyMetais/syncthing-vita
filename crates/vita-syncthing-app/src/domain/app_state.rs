use syncthing_core::DeviceId;

use crate::domain::defaults::LOG_BUFFER_LINES;
use crate::domain::folder_picker::FolderPicker;
use crate::domain::initial_sync::{ConnectedPeers, InitialSyncPeers};
use crate::domain::interaction::{FocusSlot, HitMap};
use crate::domain::log_view::{sanitize_log_line, LogView};
use crate::domain::models::{
    ActiveTab, CameraPreview, DeviceOffer, FolderOffer, IgnoredFolder, KnownDevice, Language,
    LanguagePreference, ModalDialog, ShareConfigEntry, SyncActivity, ThemeMode, VISIBLE_SHARES,
};
use crate::domain::navigation::{
    default_col, starts_on_header, NavFocus, NavState, DASHBOARD_HEADER_ACTIONS,
};
use crate::domain::screensaver::ScreensaverMotion;
use crate::domain::scroll_window;
use crate::domain::ui_text::UiText;

pub struct AppState {
    pub theme_mode: ThemeMode,
    pub language: Language,
    pub language_pref: LanguagePreference,
    pub system_language: Language,
    pub active_tab: ActiveTab,
    pub nav: NavState,
    pub hit_map: HitMap,
    pub picker: FolderPicker,
    pub modal: ModalDialog,
    pub oled_saver_active: bool,
    pub saver: ScreensaverMotion,
    pub sync_in_progress: bool,
    pub uploading: bool,
    pub vita_device_id: String,
    pub peer_label: UiText,
    pub folder_label: UiText,
    pub status_line: UiText,
    pub current_file: UiText,
    pub progress_pct: Option<u32>,
    pub progress_anim_tick: u32,
    pub devices_scan_countdown: Option<u32>,
    pub files_up_to_date: usize,
    pub files_downloaded: usize,
    pub blocks_uploaded: usize,
    pub bytes_transferred: u64,
    pub shares: Vec<ShareConfigEntry>,
    pub devices: Vec<KnownDevice>,
    pub unpaired_lan_peers: Vec<DeviceId>,
    pub session_connected: bool,
    pub connected_peers: ConnectedPeers,
    pub initial_sync: InitialSyncPeers,
    pub auto_reconnect_enabled: bool,
    pub transfer_activity: u64,
    pub config_dirty: bool,
    pub pending_folder_offers: Vec<String>,
    pub pending_reverts: Vec<String>,
    pub pending_share_creation: Option<String>,
    pub folder_offers: Vec<FolderOffer>,
    pub ignored_folders: Vec<IgnoredFolder>,
    pub device_offers: Vec<DeviceOffer>,
    pub ignored_devices: Vec<DeviceId>,
    pub selected_share_idx: usize,
    pub share_top_idx: usize,
    pub drag_scrolled_rows: i32,
    pub logs: Vec<String>,
    pub log_view: Option<LogView>,
    pub toast_msg: Option<(UiText, u32)>,
    pub device_id_input: String,
    pub ime_active: bool,
    pub fallback_keypad_visible: bool,
    pub qr_preview: CameraPreview,
    pub qr_camera_error: Option<String>,
}

impl AppState {
    pub fn new(
        shares: Vec<ShareConfigEntry>,
        devices: Vec<KnownDevice>,
        default_browse_root: &str,
    ) -> Self {
        Self {
            theme_mode: ThemeMode::Oled,
            language: Language::English,
            language_pref: LanguagePreference::System,
            system_language: Language::English,
            active_tab: ActiveTab::Dashboard,
            nav: NavState::new(ActiveTab::Dashboard),
            hit_map: HitMap::default(),
            picker: FolderPicker::new(default_browse_root),
            modal: ModalDialog::None,
            oled_saver_active: false,
            saver: ScreensaverMotion::default(),
            sync_in_progress: false,
            uploading: false,
            vita_device_id: "Initializing...".to_owned(),
            peer_label: UiText::ReadyManualPairing,
            folder_label: UiText::NoFoldersSynced,
            status_line: UiText::ReadyTapSyncCard,
            current_file: UiText::raw("-"),
            progress_pct: Some(0),
            progress_anim_tick: 0,
            devices_scan_countdown: None,
            files_up_to_date: 0,
            files_downloaded: 0,
            blocks_uploaded: 0,
            bytes_transferred: 0,
            shares,
            devices,
            unpaired_lan_peers: Vec::new(),
            session_connected: false,
            connected_peers: ConnectedPeers::default(),
            initial_sync: InitialSyncPeers::default(),
            auto_reconnect_enabled: true,
            transfer_activity: 0,
            config_dirty: false,
            pending_folder_offers: Vec::new(),
            pending_reverts: Vec::new(),
            pending_share_creation: None,
            folder_offers: Vec::new(),
            ignored_folders: Vec::new(),
            device_offers: Vec::new(),
            ignored_devices: Vec::new(),
            selected_share_idx: 0,
            share_top_idx: 0,
            drag_scrolled_rows: 0,
            logs: Vec::with_capacity(32),
            log_view: None,
            toast_msg: None,
            device_id_input: String::new(),
            ime_active: false,
            fallback_keypad_visible: false,
            qr_preview: CameraPreview::default(),
            qr_camera_error: None,
        }
    }

    pub fn reset_sessions(&mut self) {
        self.session_connected = false;
        self.connected_peers.clear();
        self.initial_sync.clear();
    }

    pub fn is_unpaired_lan_peer(&self, device_id: &DeviceId) -> bool {
        self.unpaired_lan_peers
            .iter()
            .any(|id| id.matches_peer(device_id))
    }

    pub fn approved_devices(&self) -> Vec<KnownDevice> {
        self.devices
            .iter()
            .filter(|d| {
                let is_linked_to_share = self.shares.iter().any(|s| s.is_linked_to(&d.device_id));
                is_linked_to_share || !self.is_unpaired_lan_peer(&d.device_id)
            })
            .cloned()
            .collect()
    }

    pub fn sync_peers(&self) -> Vec<KnownDevice> {
        let approved = self.approved_devices();
        if self.shares.is_empty() {
            return approved;
        }
        approved
            .into_iter()
            .filter(|d| {
                self.shares
                    .iter()
                    .any(|s| s.enabled && s.is_linked_to(&d.device_id))
            })
            .collect()
    }

    pub fn has_configured_peers(&self) -> bool {
        !self.approved_devices().is_empty()
    }

    pub fn is_sync_ready(&self) -> bool {
        self.session_connected && !self.sync_in_progress
    }

    pub fn sync_activity(&self) -> SyncActivity {
        if self.sync_in_progress {
            SyncActivity::Downloading
        } else if self.uploading {
            SyncActivity::Uploading
        } else if self.is_sync_ready() {
            SyncActivity::Ready
        } else {
            SyncActivity::Idle
        }
    }

    pub fn queue_folder_offer(&mut self, folder_id: &str) {
        if !self.pending_folder_offers.iter().any(|f| f == folder_id) {
            self.pending_folder_offers.push(folder_id.to_owned());
        }
    }

    pub fn is_folder_ignored(&self, folder_id: &str, device_id: &DeviceId) -> bool {
        self.ignored_folders
            .iter()
            .any(|f| f.folder_id == folder_id && f.device_id.matches_peer(device_id))
    }

    pub fn next_folder_offer_to_prompt(&self) -> Option<usize> {
        self.folder_offers.iter().position(|o| !o.snoozed)
    }

    pub fn is_device_ignored(&self, device_id: &DeviceId) -> bool {
        self.ignored_devices
            .iter()
            .any(|id| id.matches_peer(device_id))
    }

    pub fn next_device_offer_to_prompt(&self) -> Option<usize> {
        self.device_offers.iter().position(|o| !o.snoozed)
    }

    pub fn is_share_creation_incomplete(&self, share_idx: usize) -> bool {
        self.shares.get(share_idx).is_some_and(|s| {
            s.shared_devices.is_empty()
                && self.pending_share_creation.as_deref() == Some(s.folder_id.as_str())
        })
    }

    pub fn reset_nav_for_tab(&mut self) {
        self.nav.col = default_col(self.active_tab);
        self.nav.header = starts_on_header(self.active_tab);
        self.nav.row = 0;
    }

    pub fn focus_slot(&self) -> FocusSlot {
        match self.active_tab {
            ActiveTab::Dashboard if self.nav.header || self.shares.is_empty() => {
                FocusSlot::Header {
                    col: self.nav.col.min(DASHBOARD_HEADER_ACTIONS - 1),
                }
            }
            ActiveTab::Dashboard => FocusSlot::RowAction {
                row: self.selected_share_idx,
                col: self.nav.col,
            },
            ActiveTab::FolderPicker if self.nav.header => FocusSlot::Header { col: 0 },
            ActiveTab::FolderPicker => FocusSlot::RowAction {
                row: self.picker.selected_idx,
                col: 0,
            },
            ActiveTab::Settings => FocusSlot::RowAction {
                row: self.nav.row,
                col: self
                    .nav
                    .col
                    .min(crate::domain::settings_row_action_count(self.nav.row).saturating_sub(1)),
            },
        }
    }

    pub fn is_focused(&self, slot: FocusSlot) -> bool {
        self.nav.focus == NavFocus::Content && self.focus_slot() == slot
    }

    pub fn focused_action(&self, tab: ActiveTab) -> Option<usize> {
        (self.active_tab == tab && self.nav.focus == NavFocus::Content && !self.nav.header)
            .then_some(self.nav.col)
    }

    pub fn is_share_row_focused(&self) -> bool {
        self.active_tab == ActiveTab::Dashboard
            && self.nav.focus == NavFocus::Content
            && !self.nav.header
            && self.selected_share_idx < self.shares.len()
    }

    pub fn first_visible_share(&self) -> usize {
        scroll_window::first_visible(
            self.share_top_idx,
            VISIBLE_SHARES,
            self.shares.len(),
            self.selected_share_idx,
        )
    }

    pub fn settle_share_window(&mut self) {
        scroll_window::settle(
            &mut self.share_top_idx,
            VISIBLE_SHARES,
            self.shares.len(),
            self.selected_share_idx,
        );
    }

    pub fn scroll_shares(&mut self, rows: i32) {
        scroll_window::scroll_by(
            &mut self.share_top_idx,
            VISIBLE_SHARES,
            self.shares.len(),
            &mut self.selected_share_idx,
            rows,
        );
    }

    pub fn is_settings_row_focused(&self, row: usize) -> bool {
        self.active_tab == ActiveTab::Settings
            && self.nav.focus == NavFocus::Content
            && self.nav.row == row
    }

    pub fn is_header_focused(&self, tab: ActiveTab) -> bool {
        self.active_tab == tab && self.nav.focus == NavFocus::Content && self.nav.header
    }

    pub fn sanitize_legacy_unpaired_peers(&mut self) -> bool {
        let mut unlinked = Vec::new();
        for dev in &self.devices {
            let is_legacy_unpaired_name = dev.name == "LAN Peer"
                || dev.name == "Syncthing Peer"
                || dev.name.starts_with("Syncthing (")
                || dev.name.starts_with("LAN Peer (");
            if is_legacy_unpaired_name && !self.is_unpaired_lan_peer(&dev.device_id) {
                self.unpaired_lan_peers.push(dev.device_id);
                unlinked.push(dev.device_id);
            }
        }
        if unlinked.is_empty() {
            return false;
        }
        for s in &mut self.shares {
            s.shared_devices.retain(|h| !unlinked.contains(h));
        }
        true
    }

    pub fn is_scanning_qr(&self) -> bool {
        matches!(self.modal, ModalDialog::ScanDeviceQr { .. })
    }

    pub fn toggle_theme(&mut self) {
        self.theme_mode = self.theme_mode.next();
        self.show_toast(match self.theme_mode {
            ThemeMode::Dark => UiText::ThemeDark,
            ThemeMode::Oled => UiText::ThemeOled,
            ThemeMode::SyncthingDark => UiText::ThemeSyncthingDark,
            ThemeMode::SyncthingLight => UiText::ThemeSyncthingLight,
        });
    }

    pub fn set_language_preference(&mut self, pref: LanguagePreference) {
        self.language_pref = pref;
        self.language = pref.resolve(self.system_language);
    }

    pub fn set_system_language(&mut self, lang: Language) {
        self.system_language = lang;
        self.language = self.language_pref.resolve(lang);
    }

    pub fn cycle_language(&mut self) {
        self.set_language_preference(self.language_pref.next());
        self.show_toast(UiText::LanguageChanged(self.language));
    }

    pub fn show_toast(&mut self, msg: UiText) {
        self.toast_msg = Some((msg, 110));
    }

    pub fn tick_toast(&mut self) -> bool {
        if let Some((_, ref mut ticks)) = self.toast_msg {
            if *ticks <= 1 {
                self.toast_msg = None;
                return true;
            }
            *ticks -= 1;
        }
        false
    }

    pub fn tick_progress_anim(&mut self) {
        if self.progress_pct.is_none() {
            self.progress_anim_tick = self.progress_anim_tick.wrapping_add(1);
        }
    }

    pub fn push_log(&mut self, line: &str) {
        let clean = sanitize_log_line(line);
        if let Some(view) = self.log_view.as_mut() {
            view.on_line_logged(&clean);
        }
        self.logs.push(clean);
        if self.logs.len() > LOG_BUFFER_LINES {
            self.logs.remove(0);
        }
    }

    pub fn prepare_manual_sync(&mut self) {
        self.sync_in_progress = self.session_connected || self.sync_peers().is_empty();
        self.files_up_to_date = 0;
        self.files_downloaded = 0;
        self.blocks_uploaded = 0;
        self.bytes_transferred = 0;
        self.progress_pct = None;
        self.status_line = UiText::StartingSync;
        self.show_toast(UiText::SyncingWithPeers);
    }

    pub fn share_devices_summary(&self, share: &ShareConfigEntry) -> UiText {
        if share.shared_devices.is_empty() {
            return UiText::NoDevicesLinked;
        }
        let mut names = Vec::new();
        for id in &share.shared_devices {
            match self.devices.iter().find(|d| d.device_id == *id) {
                Some(dev) => names.push(format!("{} ({})", dev.name, dev.device_id.short())),
                None => names.push(id.short()),
            }
        }
        UiText::SharedWith {
            devices: names.join(", "),
        }
    }
}
