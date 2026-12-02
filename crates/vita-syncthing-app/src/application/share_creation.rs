use crate::application::ShareService;
use crate::domain::{ActiveTab, AppState, ModalDialog, UiText, NEW_SHARE_TEMPLATES};
use crate::infrastructure::ConfigRepository;

pub struct ShareCreation;

impl ShareCreation {
    pub fn begin(
        state: &mut AppState,
        repo: &ConfigRepository,
        folder_id: &str,
        label: &str,
        target_path: &str,
    ) -> usize {
        let is_new = !state.shares.iter().any(|s| s.folder_id == folder_id);
        let share_idx = ShareService::create_share(state, repo, folder_id, label, target_path);
        if is_new {
            state.pending_share_creation = Some(folder_id.to_owned());
        }
        state.show_toast(UiText::LinkDeviceToShare {
            label: label.to_owned(),
        });
        state.modal = ModalDialog::ManageDevices {
            share_idx,
            selected_dev_idx: 0,
        };
        share_idx
    }

    pub fn begin_from_path(state: &mut AppState, repo: &ConfigRepository, raw_path: &str) -> usize {
        let chosen_path = raw_path.trim_end_matches('/').to_owned();
        let raw_name = chosen_path
            .rsplit(['/', ':'])
            .next()
            .filter(|s| !s.is_empty() && *s != "ux0")
            .unwrap_or("vita-shared");
        let folder_id: String = raw_name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        let label = format!("Vita {}", raw_name);
        state.active_tab = ActiveTab::Dashboard;
        Self::begin(state, repo, &folder_id, &label, &chosen_path)
    }

    pub fn begin_from_template(state: &mut AppState, repo: &ConfigRepository, idx: usize) -> usize {
        let (folder_id, label, path) = NEW_SHARE_TEMPLATES[idx];
        state.active_tab = ActiveTab::Dashboard;
        Self::begin(state, repo, folder_id, label, path)
    }

    pub fn finish(state: &mut AppState, repo: &ConfigRepository) -> bool {
        let Some(folder_id) = state.pending_share_creation.take() else {
            return true;
        };
        let Some(idx) = state.shares.iter().position(|s| s.folder_id == folder_id) else {
            return true;
        };
        let share = &state.shares[idx];
        let (label, path) = (share.label.clone(), share.target_path.clone());
        if !share.shared_devices.is_empty() {
            ShareService::log_event(
                state,
                repo,
                &format!("Created share '{}' ({}) -> {}", label, folder_id, path),
            );
            state.show_toast(UiText::ShareCreated { label });
            return true;
        }
        ShareService::remove_share(state, repo, idx);
        ShareService::log_event(
            state,
            repo,
            &format!("Share '{}' not created: no device linked", label),
        );
        state.show_toast(UiText::ShareNotCreated { label });
        false
    }
}
