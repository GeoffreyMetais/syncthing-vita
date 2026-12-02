use super::UserCommand;
use crate::domain::defaults::DEVICES_DIALOG_SCAN_DELAY;
use crate::domain::{AppState, ModalDialog};

pub struct DevicesScan;

impl DevicesScan {
    pub fn on_input(before: ModalDialog, state: &mut AppState) -> UserCommand {
        let was_open = matches!(before, ModalDialog::ManageDevices { .. });
        let ModalDialog::ManageDevices { share_idx, .. } = state.modal else {
            state.devices_scan_countdown = None;
            return UserCommand::None;
        };
        if was_open {
            return UserCommand::None;
        }
        let has_linked_device = state
            .shares
            .get(share_idx)
            .is_some_and(|share| !share.shared_devices.is_empty());
        if has_linked_device {
            state.devices_scan_countdown = Some(DEVICES_DIALOG_SCAN_DELAY);
            UserCommand::None
        } else {
            state.devices_scan_countdown = None;
            UserCommand::ScanLan
        }
    }

    pub fn tick(state: &mut AppState) -> UserCommand {
        if !matches!(state.modal, ModalDialog::ManageDevices { .. }) {
            state.devices_scan_countdown = None;
            return UserCommand::None;
        }
        match state.devices_scan_countdown {
            Some(left) if left > 1 => {
                state.devices_scan_countdown = Some(left - 1);
                UserCommand::None
            }
            Some(_) => {
                state.devices_scan_countdown = None;
                UserCommand::ScanLan
            }
            None => UserCommand::None,
        }
    }
}
