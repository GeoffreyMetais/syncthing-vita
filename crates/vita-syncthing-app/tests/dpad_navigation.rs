mod common;

use common::{press, temp_test_dir};
use vita_syncthing_app::application::{ShareService, UserCommand};
use vita_syncthing_app::domain::{ActiveTab, AppState, ModalDialog, NavFocus};
use vita_syncthing_app::infrastructure::{
    ConfigRepository, BTN_CROSS, BTN_DOWN, BTN_LEFT, BTN_RIGHT, BTN_UP,
};

fn setup(name: &str) -> (String, ConfigRepository, AppState) {
    let dir = temp_test_dir(name);
    let repo = ConfigRepository::new(&dir);
    let state = AppState::new(Vec::new(), Vec::new(), &dir);
    (dir, repo, state)
}

#[test]
fn test_dashboard_buttons_then_sidebar_tabs() {
    let (dir, repo, mut state) = setup("dpad-dashboard");

    assert_eq!(state.nav.focus, NavFocus::Sidebar);
    press(&mut state, &repo, BTN_RIGHT);
    assert_eq!(state.nav.focus, NavFocus::Content);

    press(&mut state, &repo, BTN_RIGHT);
    assert_eq!(press(&mut state, &repo, BTN_CROSS), UserCommand::None);
    assert_eq!(state.modal, ModalDialog::CreateShare { selected_idx: 0 });
    state.modal = ModalDialog::None;
    press(&mut state, &repo, BTN_LEFT);
    press(&mut state, &repo, BTN_CROSS);
    assert_eq!(state.modal, ModalDialog::ShowDeviceId);
    state.modal = ModalDialog::None;

    press(&mut state, &repo, BTN_LEFT);
    assert_eq!(state.nav.focus, NavFocus::Sidebar);
    press(&mut state, &repo, BTN_DOWN);
    assert_eq!(state.active_tab, ActiveTab::FolderPicker);
    press(&mut state, &repo, BTN_DOWN);
    assert_eq!(state.active_tab, ActiveTab::Settings);
    press(&mut state, &repo, BTN_DOWN);
    assert_eq!(state.nav.focus, NavFocus::SyncCard);
    press(&mut state, &repo, BTN_UP);
    assert_eq!(state.nav.focus, NavFocus::Sidebar);
    assert_eq!(state.active_tab, ActiveTab::Settings);
    press(&mut state, &repo, BTN_UP);
    assert_eq!(state.active_tab, ActiveTab::FolderPicker);

    press(&mut state, &repo, BTN_RIGHT);
    assert_eq!(state.nav.focus, NavFocus::Content);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_overview_share_rows_buttons_and_device_card() {
    let (dir, repo, mut state) = setup("dpad-shares");
    ShareService::create_share(&mut state, &repo, "a", "A", &format!("{}/a", dir));
    ShareService::create_share(&mut state, &repo, "b", "B", &format!("{}/b", dir));
    state.selected_share_idx = 0;
    state.active_tab = ActiveTab::Dashboard;
    state.reset_nav_for_tab();
    state.nav.focus = NavFocus::Content;
    assert!(state.is_header_focused(ActiveTab::Dashboard));

    press(&mut state, &repo, BTN_DOWN);
    assert_eq!(state.selected_share_idx, 0);
    assert!(!state.is_header_focused(ActiveTab::Dashboard));
    press(&mut state, &repo, BTN_DOWN);
    assert_eq!(state.selected_share_idx, 1);
    press(&mut state, &repo, BTN_RIGHT);
    assert_eq!(state.focused_action(ActiveTab::Dashboard), Some(1));
    press(&mut state, &repo, BTN_CROSS);
    assert_eq!(
        state.modal,
        ModalDialog::ConfirmDeleteShare { share_idx: 1 }
    );
    state.modal = ModalDialog::None;

    press(&mut state, &repo, BTN_RIGHT);
    press(&mut state, &repo, BTN_RIGHT);
    assert_eq!(state.focused_action(ActiveTab::Dashboard), Some(1));

    press(&mut state, &repo, BTN_UP);
    press(&mut state, &repo, BTN_UP);
    assert!(state.is_header_focused(ActiveTab::Dashboard));
    press(&mut state, &repo, BTN_CROSS);
    assert_eq!(state.modal, ModalDialog::CreateShare { selected_idx: 0 });
    state.modal = ModalDialog::None;

    press(&mut state, &repo, BTN_LEFT);
    press(&mut state, &repo, BTN_LEFT);
    assert_eq!(state.nav.focus, NavFocus::Sidebar);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_files_rows_open_and_up_button() {
    let (dir, repo, mut state) = setup("dpad-files");
    std::fs::create_dir_all(format!("{}/saves/sub", dir)).unwrap();

    press(&mut state, &repo, BTN_LEFT);
    press(&mut state, &repo, BTN_DOWN);
    press(&mut state, &repo, BTN_CROSS);
    assert_eq!(state.active_tab, ActiveTab::FolderPicker);
    assert_eq!(state.nav.focus, NavFocus::Content);

    press(&mut state, &repo, BTN_DOWN);
    press(&mut state, &repo, BTN_RIGHT);
    assert_eq!(state.picker.current_dir, format!("{}/saves", dir));

    press(&mut state, &repo, BTN_UP);
    assert!(state.is_header_focused(ActiveTab::FolderPicker));
    press(&mut state, &repo, BTN_CROSS);
    assert_eq!(state.picker.current_dir, dir);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_sidebar_up_and_down_stop_at_the_first_and_last_tab() {
    let (dir, repo, mut state) = setup("dpad-sidebar-edges");
    assert_eq!(state.nav.focus, NavFocus::Sidebar);
    press(&mut state, &repo, BTN_UP);
    assert_eq!(state.active_tab, ActiveTab::Dashboard);
    press(&mut state, &repo, BTN_DOWN);
    press(&mut state, &repo, BTN_DOWN);
    assert_eq!(state.active_tab, ActiveTab::Settings);
    press(&mut state, &repo, BTN_DOWN);
    assert_eq!(state.active_tab, ActiveTab::Settings);
    assert_eq!(state.nav.focus, NavFocus::SyncCard);
    press(&mut state, &repo, BTN_DOWN);
    assert_eq!(state.nav.focus, NavFocus::SyncCard);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_dpad_reaches_sync_card_and_skips_it_while_syncing() {
    let (dir, repo, mut state) = setup("dpad-sync-card");
    press(&mut state, &repo, BTN_DOWN);
    press(&mut state, &repo, BTN_DOWN);
    press(&mut state, &repo, BTN_DOWN);
    assert_eq!(state.nav.focus, NavFocus::SyncCard);

    assert_eq!(press(&mut state, &repo, BTN_CROSS), UserCommand::StartSync);
    press(&mut state, &repo, BTN_RIGHT);
    assert_eq!(state.nav.focus, NavFocus::Content);

    press(&mut state, &repo, BTN_LEFT);
    assert_eq!(state.nav.focus, NavFocus::Sidebar);
    state.sync_in_progress = true;
    press(&mut state, &repo, BTN_DOWN);
    assert_eq!(state.nav.focus, NavFocus::Sidebar);

    state.nav.focus = NavFocus::SyncCard;
    assert_eq!(press(&mut state, &repo, BTN_CROSS), UserCommand::None);
    state.sync_in_progress = false;
    state.uploading = true;
    assert_eq!(press(&mut state, &repo, BTN_CROSS), UserCommand::None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_cross_on_the_sidebar_enters_the_page_without_activating_anything() {
    let (dir, repo, mut state) = setup("dpad-sidebar-cross");
    assert_eq!(press(&mut state, &repo, BTN_CROSS), UserCommand::None);
    assert_eq!(state.nav.focus, NavFocus::Content);
    assert_eq!(state.active_tab, ActiveTab::Dashboard);
    assert_eq!(state.modal, ModalDialog::None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_cross_on_a_page_without_focused_element_does_nothing() {
    let (dir, repo, mut state) = setup("dpad-cross-none");
    state.active_tab = ActiveTab::FolderPicker;
    state.reset_nav_for_tab();
    state.nav.focus = NavFocus::Content;
    state.nav.header = false;
    press(&mut state, &repo, BTN_CROSS);
    assert_eq!(state.active_tab, ActiveTab::FolderPicker);
    assert_eq!(state.nav.focus, NavFocus::Content);
    let _ = std::fs::remove_dir_all(&dir);
}
