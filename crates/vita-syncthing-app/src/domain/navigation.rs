use crate::domain::models::ActiveTab;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavFocus {
    Sidebar,
    SyncCard,
    Content,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavState {
    pub focus: NavFocus,
    pub col: usize,
    pub header: bool,
    pub row: usize,
}

impl NavState {
    pub fn new(tab: ActiveTab) -> Self {
        Self {
            focus: NavFocus::Sidebar,
            col: default_col(tab),
            header: starts_on_header(tab),
            row: 0,
        }
    }
}

pub const TAB_ORDER: [ActiveTab; 3] = [
    ActiveTab::Dashboard,
    ActiveTab::FolderPicker,
    ActiveTab::Settings,
];

pub const fn action_count(tab: ActiveTab) -> usize {
    match tab {
        ActiveTab::Dashboard => 2,
        ActiveTab::FolderPicker => 0,
        ActiveTab::Settings => 1,
    }
}

pub const fn settings_row_action_count(row: usize) -> usize {
    match row {
        SETTINGS_ROW_DEVICES => 2,
        _ => 1,
    }
}

pub const SETTINGS_ROW_DISPLAY: usize = 0;
pub const SETTINGS_ROW_DEVICES: usize = 1;
pub const SETTINGS_ROW_LANGUAGE: usize = 2;
pub const SETTINGS_ROW_DECLINED: usize = 3;
pub const SETTINGS_ROW_LOG: usize = 4;
pub const SETTINGS_ROWS: usize = 5;

pub const DASHBOARD_HEADER_ACTIONS: usize = 2;

pub const fn default_col(_tab: ActiveTab) -> usize {
    0
}

pub const fn starts_on_header(tab: ActiveTab) -> bool {
    matches!(tab, ActiveTab::Dashboard)
}
