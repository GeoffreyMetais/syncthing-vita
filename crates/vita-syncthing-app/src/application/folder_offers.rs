use syncthing_core::DeviceId;

use crate::application::{FolderBrowser, ShareService};
use crate::domain::{
    ActiveTab, AppState, FolderOffer, IgnoredFolder, ModalDialog, PickerMode, ShareConfigEntry,
    ShareMode, UiText, NEW_SHARE_TEMPLATES,
};
use crate::infrastructure::ConfigRepository;

pub struct FolderOfferService;

impl FolderOfferService {
    pub fn receive(
        state: &mut AppState,
        repo: &ConfigRepository,
        peer_device_id: DeviceId,
        folder_id: &str,
        label: &str,
    ) {
        if let Some(share) = state
            .shares
            .iter_mut()
            .find(|s| s.folder_id == folder_id && s.shared_devices.contains(&peer_device_id))
        {
            if !label.is_empty() && share.label != label {
                share.label = label.to_owned();
                repo.save_shares(&state.shares);
            }
            return;
        }
        if state.is_folder_ignored(folder_id, &peer_device_id) {
            return;
        }
        if let Some(offer) = state
            .folder_offers
            .iter_mut()
            .find(|o| o.folder_id == folder_id && o.device_id.matches_peer(&peer_device_id))
        {
            if !label.is_empty() {
                offer.label = label.to_owned();
            }
            return;
        }
        let label = if label.is_empty() { folder_id } else { label };
        state.folder_offers.push(FolderOffer {
            folder_id: folder_id.to_owned(),
            label: label.to_owned(),
            device_id: peer_device_id,
            snoozed: false,
        });
        let msg = format!(
            "{} wants to share '{}' ({}): waiting for approval",
            Self::device_name(state, &peer_device_id),
            label,
            folder_id
        );
        ShareService::log_event(state, repo, &msg);
    }

    pub fn prompt_next(state: &mut AppState) {
        if state.modal != ModalDialog::None {
            return;
        }
        if let Some(offer_idx) = state.next_folder_offer_to_prompt() {
            state.modal = ModalDialog::FolderOffer { offer_idx };
        }
    }

    pub fn accept(state: &mut AppState, repo: &ConfigRepository, offer_idx: usize) {
        state.modal = ModalDialog::None;
        if offer_idx >= state.folder_offers.len() {
            return;
        }
        let offer = state.folder_offers.remove(offer_idx);
        let share_idx = match state
            .shares
            .iter()
            .position(|s| s.folder_id == offer.folder_id)
        {
            Some(idx) => {
                let share = &mut state.shares[idx];
                if !share.shared_devices.contains(&offer.device_id) {
                    share.shared_devices.push(offer.device_id);
                }
                idx
            }
            None => {
                state.shares.push(ShareConfigEntry {
                    folder_id: offer.folder_id.clone(),
                    label: offer.label.clone(),
                    target_path: Self::default_target(repo, &offer.folder_id),
                    enabled: false,
                    mode: ShareMode::ReadWrite,
                    shared_devices: vec![offer.device_id],
                });
                state.shares.len() - 1
            }
        };
        state
            .unpaired_lan_peers
            .retain(|id| !id.matches_peer(&offer.device_id));
        state.config_dirty = true;
        state.auto_reconnect_enabled = true;
        repo.save_devices(&state.approved_devices());
        repo.save_shares(&state.shares);
        let msg = format!("Accepted share '{}' ({})", offer.label, offer.folder_id);
        ShareService::log_event(state, repo, &msg);

        state.selected_share_idx = share_idx;
        if state.shares[share_idx].enabled {
            state.show_toast(UiText::OfferAccepted {
                label: offer.label.clone(),
                id: offer.folder_id.clone(),
            });
            state.active_tab = ActiveTab::Dashboard;
        } else {
            state.picker.mode = PickerMode::AcceptedShareTarget;
            FolderBrowser::refresh(state, repo);
            state.active_tab = ActiveTab::FolderPicker;
            state.reset_nav_for_tab();
            state.show_toast(UiText::ChooseWhereToStore {
                label: offer.label.clone(),
            });
        }
    }

    pub fn decline(state: &mut AppState, repo: &ConfigRepository, offer_idx: usize) {
        state.modal = ModalDialog::None;
        if offer_idx >= state.folder_offers.len() {
            return;
        }
        let offer = state.folder_offers.remove(offer_idx);
        Self::ignore(state, repo, &offer.folder_id, &[offer.device_id]);
        let msg = format!("Declined share '{}' ({})", offer.label, offer.folder_id);
        state.show_toast(UiText::OfferDeclined {
            label: offer.label.clone(),
            id: offer.folder_id.clone(),
        });
        ShareService::log_event(state, repo, &msg);
    }

    pub fn ignore(
        state: &mut AppState,
        repo: &ConfigRepository,
        folder_id: &str,
        devices: &[DeviceId],
    ) {
        for device_id in devices {
            state
                .folder_offers
                .retain(|o| !(o.folder_id == folder_id && o.device_id.matches_peer(device_id)));
            if !state.is_folder_ignored(folder_id, device_id) {
                state.ignored_folders.push(IgnoredFolder {
                    folder_id: folder_id.to_owned(),
                    device_id: *device_id,
                });
            }
        }
        if let ModalDialog::FolderOffer { offer_idx } = state.modal {
            if offer_idx >= state.folder_offers.len() {
                state.modal = ModalDialog::None;
            }
        }
        repo.save_ignored_folders(&state.ignored_folders);
    }

    pub fn later(state: &mut AppState, offer_idx: usize) {
        state.modal = ModalDialog::None;
        if let Some(offer) = state.folder_offers.get_mut(offer_idx) {
            offer.snoozed = true;
        }
    }

    pub fn clear_declined(state: &mut AppState, repo: &ConfigRepository) -> usize {
        let count = state.ignored_folders.len() + state.ignored_devices.len();
        if count == 0 {
            state.show_toast(UiText::NoDeclinedFolders);
            return 0;
        }
        if !state.ignored_folders.is_empty() {
            state.ignored_folders.clear();
            repo.save_ignored_folders(&state.ignored_folders);
        }
        if !state.ignored_devices.is_empty() {
            state.ignored_devices.clear();
            repo.save_ignored_devices(&state.ignored_devices);
        }
        state.config_dirty = true;
        state.auto_reconnect_enabled = true;
        let msg = format!(
            "Cleared {} declined offer(s): they will be prompted again",
            count
        );
        state.show_toast(UiText::DeclinedCleared { count });
        ShareService::log_event(state, repo, &msg);
        count
    }

    pub fn device_name(state: &AppState, device_id: &DeviceId) -> String {
        state
            .devices
            .iter()
            .find(|d| d.device_id.matches_peer(device_id))
            .map(|d| d.name.clone())
            .unwrap_or_else(|| format!("Device {}", device_id.short()))
    }

    fn default_target(repo: &ConfigRepository, folder_id: &str) -> String {
        NEW_SHARE_TEMPLATES
            .iter()
            .find(|&&(id, _, _)| id == folder_id && id != "__browse__")
            .map(|&(_, _, p)| p.to_owned())
            .unwrap_or_else(|| repo.default_share_dir(folder_id))
    }
}
