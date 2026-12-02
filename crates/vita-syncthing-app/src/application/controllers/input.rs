use crate::application::dpad_navigation::DpadNavigation;
use crate::application::modal_input::{open_add_device_modal, ModalInput};
use crate::application::{
    DevicesScan, FilesController, FolderBrowser, LogsController, SettingsController, ShareService,
    SharesController,
};
use crate::domain::{
    ActiveTab, AppState, ModalDialog, PickerMode, ScrollTarget, ShortcutKey, UiAction, TAB_ORDER,
};
use crate::infrastructure::{
    ConfigRepository, InputFrame, TouchDrag, BTN_CIRCLE, BTN_L, BTN_R, BTN_SQUARE, BTN_START,
    BTN_TRIANGLE,
};

const SHORTCUT_BUTTONS: [(u32, ShortcutKey); 3] = [
    (BTN_CIRCLE, ShortcutKey::Circle),
    (BTN_SQUARE, ShortcutKey::Square),
    (BTN_TRIANGLE, ShortcutKey::Triangle),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserCommand {
    None,
    StartSync,
    ScanLan,
    OpenSystemKeyboard,
    QuitApp,
}

pub struct InputController;

impl InputController {
    pub fn handle_input(
        state: &mut AppState,
        repo: &ConfigRepository,
        input: InputFrame,
    ) -> UserCommand {
        let prev_tab = state.active_tab;
        let prev_modal = state.modal;
        state.settle_share_window();
        let mut cmd = Self::handle_frame(state, repo, input);
        if state.active_tab != prev_tab {
            state.reset_nav_for_tab();
        }
        let scan = DevicesScan::on_input(prev_modal, state);
        if cmd == UserCommand::None {
            cmd = scan;
        }
        cmd
    }

    fn handle_frame(
        state: &mut AppState,
        repo: &ConfigRepository,
        input: InputFrame,
    ) -> UserCommand {
        if state.oled_saver_active {
            if input.pressed != 0 || input.touch_pos.is_some() || input.touch_tap.is_some() {
                state.oled_saver_active = false;
                ShareService::log_event(state, repo, "Exited OLED screensaver mode.");
            }
            return UserCommand::None;
        }

        if state.modal != ModalDialog::None {
            return ModalInput::handle(state, repo, input);
        }

        if let Some(drag) = input.touch_drag {
            Self::drag_scroll(state, drag);
            return UserCommand::None;
        }
        if let Some((tx, ty)) = input.touch_tap {
            if let Some(action) = state.hit_map.action_at(tx as i32, ty as i32) {
                return Self::execute(state, repo, action);
            }
        }

        if (input.pressed & BTN_START) != 0 {
            return Self::execute(state, repo, UiAction::ConfirmQuit);
        }
        let mut pressed = input.pressed;
        if state.log_view.is_some() {
            LogsController::scroll(state, &mut pressed);
        } else {
            let tab_pos = TAB_ORDER
                .iter()
                .position(|&t| t == state.active_tab)
                .unwrap_or(0);
            if (input.pressed & BTN_L) != 0 {
                let tab = TAB_ORDER[(tab_pos + TAB_ORDER.len() - 1) % TAB_ORDER.len()];
                Self::switch_tab(state, repo, tab);
            }
            if (input.pressed & BTN_R) != 0 {
                Self::switch_tab(state, repo, TAB_ORDER[(tab_pos + 1) % TAB_ORDER.len()]);
            }

            if let Some(action) = DpadNavigation::handle(state, &mut pressed) {
                return Self::execute(state, repo, action);
            }
        }

        let selected_row = match state.active_tab {
            _ if state.log_view.is_some() => None,
            ActiveTab::Dashboard => state
                .is_share_row_focused()
                .then_some(state.selected_share_idx),
            ActiveTab::FolderPicker => Some(state.picker.selected_idx),
            ActiveTab::Settings => Some(0),
        };
        let shortcut = SHORTCUT_BUTTONS
            .iter()
            .filter(|(button, _)| pressed & button != 0)
            .find_map(|(_, key)| state.hit_map.shortcut_action(*key, selected_row));
        match shortcut {
            Some(action) => Self::execute(state, repo, action),
            None => UserCommand::None,
        }
    }

    pub fn execute(state: &mut AppState, repo: &ConfigRepository, action: UiAction) -> UserCommand {
        match action {
            UiAction::SwitchTab(tab) => Self::switch_tab(state, repo, tab),
            UiAction::StartSync => {
                if !state.sync_in_progress && !state.uploading {
                    return UserCommand::StartSync;
                }
            }
            UiAction::ShowDeviceId => state.modal = ModalDialog::ShowDeviceId,
            UiAction::AddDevice => return open_add_device_modal(state, None),
            UiAction::ConfirmQuit => state.modal = ModalDialog::ConfirmQuit,
            UiAction::NewShare
            | UiAction::SelectShare(_)
            | UiAction::ManageDevices(_)
            | UiAction::DeleteShare(_) => SharesController::apply(state, action),
            UiAction::PickerUp | UiAction::PickerSelect(_) | UiAction::PickerOpen(_) => {
                FilesController::apply(state, repo, action)
            }
            UiAction::ToggleTheme | UiAction::CycleLanguage | UiAction::ClearDeclinedFolders => {
                SettingsController::apply(state, repo, action)
            }
            UiAction::OpenLogs
            | UiAction::CloseLogs
            | UiAction::ToggleLogHistory
            | UiAction::ScrollLogsOlder
            | UiAction::ScrollLogsNewer => LogsController::apply(state, repo, action),
            UiAction::Press(_)
            | UiAction::ModalRow(_)
            | UiAction::OpenKeyboard
            | UiAction::Inert => {}
        }
        UserCommand::None
    }

    fn drag_scroll(state: &mut AppState, drag: TouchDrag) {
        let Some(area) = state
            .hit_map
            .scroll_area_at(drag.start.0 as i32, drag.start.1 as i32)
        else {
            return;
        };
        if drag.started {
            state.drag_scrolled_rows = 0;
        }
        let target = -drag.total_dy / area.step.max(1);
        let rows = target - state.drag_scrolled_rows;
        state.drag_scrolled_rows = target;
        if rows != 0 {
            match area.target {
                ScrollTarget::FilesList => FilesController::scroll(state, rows),
                ScrollTarget::ShareList => SharesController::scroll(state, rows),
                ScrollTarget::LogLines => LogsController::drag_scroll(state, rows),
            }
        }
    }

    fn switch_tab(state: &mut AppState, repo: &ConfigRepository, tab: ActiveTab) {
        state.active_tab = tab;
        if tab == ActiveTab::FolderPicker {
            state.picker.mode = PickerMode::CreateNewShare;
            FolderBrowser::refresh(state, repo);
        }
    }
}
