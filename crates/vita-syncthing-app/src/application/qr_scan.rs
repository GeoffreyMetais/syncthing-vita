use syncthing_core::DeviceId;

use crate::application::modal_input::confirm_add_device;
use crate::application::UserCommand;
use crate::domain::{AppState, ModalDialog, UiText};
use crate::infrastructure::{ConfigRepository, QrScanEvent};

pub struct QrScanFlow;

impl QrScanFlow {
    pub fn open(state: &mut AppState, return_share_idx: Option<usize>) {
        state.ime_active = false;
        state.qr_preview.clear();
        state.qr_camera_error = None;
        state.modal = ModalDialog::ScanDeviceQr { return_share_idx };
    }

    pub fn close(state: &mut AppState, return_share_idx: Option<usize>) {
        state.qr_preview.clear();
        state.modal = ModalDialog::AddDeviceById {
            return_share_idx,
            keypad_idx: 0,
        };
    }

    pub fn handle_event(
        state: &mut AppState,
        repo: &ConfigRepository,
        event: QrScanEvent,
    ) -> UserCommand {
        let ModalDialog::ScanDeviceQr { return_share_idx } = state.modal else {
            return UserCommand::None;
        };
        match event {
            QrScanEvent::CameraError(err) => {
                state.qr_camera_error = Some(err);
                UserCommand::None
            }
            QrScanEvent::Payload(payload) => match extract_device_id(&payload) {
                Some(device_id) => {
                    state.device_id_input = device_id;
                    let cmd = confirm_add_device(state, repo, return_share_idx);
                    if state.is_scanning_qr() {
                        Self::close(state, return_share_idx);
                    } else {
                        state.qr_preview.clear();
                    }
                    cmd
                }
                None => {
                    state.show_toast(UiText::QrNotDeviceId);
                    UserCommand::None
                }
            },
        }
    }
}

pub fn extract_device_id(payload: &str) -> Option<String> {
    let whole = payload.trim();
    let tokens = whole.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'));
    std::iter::once(whole)
        .chain(tokens)
        .filter(|token| token.len() >= 52)
        .filter_map(|token| DeviceId::parse_user_id(token).ok())
        .find(|id| !id.is_short_placeholder())
        .map(|id| id.to_syncthing_string())
}
