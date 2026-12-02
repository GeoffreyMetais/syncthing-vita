use crate::application::{DashboardController, FilesController, SettingsController};
use crate::domain::{ActiveTab, AppState, NavFocus, SyncActivity, UiAction, TAB_ORDER};
use crate::infrastructure::{BTN_CROSS, BTN_DOWN, BTN_LEFT, BTN_RIGHT, BTN_UP};

const NAV_BUTTONS: u32 = BTN_UP | BTN_DOWN | BTN_LEFT | BTN_RIGHT | BTN_CROSS;

pub struct DpadNavigation;

impl DpadNavigation {
    pub fn handle(state: &mut AppState, pressed: &mut u32) -> Option<UiAction> {
        let buttons = *pressed & NAV_BUTTONS;
        *pressed &= !NAV_BUTTONS;
        if buttons == 0 {
            return None;
        }
        match state.nav.focus {
            NavFocus::Sidebar => return Self::sidebar(state, buttons),
            NavFocus::SyncCard => return Self::sync_card(state, buttons),
            NavFocus::Content => {}
        }
        let moved = match state.active_tab {
            ActiveTab::Dashboard => DashboardController::move_focus(state, buttons),
            ActiveTab::FolderPicker => FilesController::move_focus(state, buttons),
            ActiveTab::Settings => SettingsController::move_focus(state, buttons),
        };
        if moved.is_some() {
            return moved;
        }
        if buttons & BTN_CROSS != 0 && state.nav.focus == NavFocus::Content {
            return state.hit_map.focused_action(state.focus_slot());
        }
        None
    }

    fn sidebar(state: &mut AppState, buttons: u32) -> Option<UiAction> {
        if buttons & (BTN_RIGHT | BTN_CROSS) != 0 {
            state.nav.focus = NavFocus::Content;
            return None;
        }
        let pos = TAB_ORDER
            .iter()
            .position(|&t| t == state.active_tab)
            .unwrap_or(0);
        if buttons & BTN_UP != 0 && pos > 0 {
            return Some(UiAction::SwitchTab(TAB_ORDER[pos - 1]));
        }
        if buttons & BTN_DOWN != 0 {
            if pos + 1 < TAB_ORDER.len() {
                return Some(UiAction::SwitchTab(TAB_ORDER[pos + 1]));
            }
            if !matches!(
                state.sync_activity(),
                SyncActivity::Downloading | SyncActivity::Uploading
            ) {
                state.nav.focus = NavFocus::SyncCard;
            }
        }
        None
    }

    fn sync_card(state: &mut AppState, buttons: u32) -> Option<UiAction> {
        if buttons & BTN_UP != 0 {
            state.nav.focus = NavFocus::Sidebar;
            return None;
        }
        if buttons & BTN_RIGHT != 0 {
            state.nav.focus = NavFocus::Content;
            return None;
        }
        if buttons & BTN_CROSS != 0
            && !matches!(
                state.sync_activity(),
                SyncActivity::Downloading | SyncActivity::Uploading
            )
        {
            return Some(UiAction::StartSync);
        }
        None
    }

    pub(crate) fn move_in_row(state: &mut AppState, columns: usize, buttons: u32) {
        if buttons & BTN_LEFT != 0 {
            if state.nav.col == 0 {
                state.nav.focus = NavFocus::Sidebar;
            } else {
                state.nav.col -= 1;
            }
        }
        if buttons & BTN_RIGHT != 0 && state.nav.col + 1 < columns {
            state.nav.col += 1;
        }
    }
}
