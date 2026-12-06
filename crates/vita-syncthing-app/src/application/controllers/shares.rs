use crate::domain::{AppState, ModalDialog, UiAction};

pub struct SharesController;

impl SharesController {
    pub fn scroll(state: &mut AppState, rows: i32) {
        state.scroll_shares(rows);
    }

    pub fn apply(state: &mut AppState, action: UiAction) {
        let share_idx = match action {
            UiAction::NewShare => {
                state.modal = ModalDialog::CreateShare { selected_idx: 0 };
                return;
            }
            UiAction::SelectShare(idx)
            | UiAction::ManageDevices(idx)
            | UiAction::DeleteShare(idx) => idx,
            _ => return,
        };
        if share_idx >= state.shares.len() {
            return;
        }
        state.selected_share_idx = share_idx;
        match action {
            UiAction::ManageDevices(_) => {
                state.modal = ModalDialog::ManageDevices {
                    share_idx,
                    selected_dev_idx: 0,
                };
            }
            UiAction::DeleteShare(_) => {
                state.modal = ModalDialog::ConfirmDeleteShare { share_idx };
            }
            _ => {}
        }
    }
}
