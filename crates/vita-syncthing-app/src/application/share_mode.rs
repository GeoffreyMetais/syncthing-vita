use super::{ShareService, UserCommand};
use crate::domain::{AppState, ShareMode, UiText};
use crate::infrastructure::ConfigRepository;

pub struct ShareModeService;

impl ShareModeService {
    pub fn toggle(state: &mut AppState, repo: &ConfigRepository, share_idx: usize) {
        let Some(share) = state.shares.get_mut(share_idx) else {
            return;
        };
        share.mode = share.mode.toggled();
        let (id, mode) = (share.folder_id.clone(), share.mode);
        state.config_dirty = true;
        state.auto_reconnect_enabled = true;
        repo.save_shares(&state.shares);
        let log = match mode {
            ShareMode::ReadOnly => format!("Share {} is now read only", id),
            ShareMode::ReadWrite => format!("Share {} is now read & write", id),
            ShareMode::SendOnly => format!("Share {} is now send only", id),
        };
        state.show_toast(match mode {
            ShareMode::ReadOnly => UiText::ShareReadOnly { id },
            ShareMode::ReadWrite => UiText::ShareReadWrite { id },
            ShareMode::SendOnly => UiText::ShareSendOnly { id },
        });
        ShareService::log_event(state, repo, &log);
    }

    pub fn request_revert(
        state: &mut AppState,
        repo: &ConfigRepository,
        share_idx: usize,
    ) -> UserCommand {
        let Some(share) = state.shares.get(share_idx) else {
            return UserCommand::None;
        };
        if share.mode != ShareMode::ReadOnly {
            return UserCommand::None;
        }
        let id = share.folder_id.clone();
        if !state.pending_reverts.contains(&id) {
            state.pending_reverts.push(id.clone());
        }
        state.auto_reconnect_enabled = true;
        ShareService::log_event(
            state,
            repo,
            &format!("Revert of local changes requested for {}", id),
        );
        state.show_toast(UiText::RevertRequested { id });
        if state.sync_in_progress || state.session_connected {
            UserCommand::None
        } else {
            UserCommand::StartSync
        }
    }
}
