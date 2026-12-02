use crate::domain::models::{PickerItem, PickerMode, BROWSER_ROWS};
use crate::domain::scroll_window;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderPicker {
    pub mode: PickerMode,
    pub current_dir: String,
    pub items: Vec<PickerItem>,
    pub selected_idx: usize,
    pub top_idx: usize,
}

impl FolderPicker {
    pub fn new(browse_root: &str) -> Self {
        Self {
            mode: PickerMode::CreateNewShare,
            current_dir: browse_root.to_owned(),
            items: Vec::new(),
            selected_idx: 0,
            top_idx: 0,
        }
    }

    pub fn scroll_rows(&mut self, rows: i32) {
        let len = self.items.len();
        scroll_window::scroll_by(
            &mut self.top_idx,
            BROWSER_ROWS,
            len,
            &mut self.selected_idx,
            rows,
        );
        self.clamp_scroll();
    }

    pub fn clamp_scroll(&mut self) {
        let len = self.items.len();
        scroll_window::clamp_window(&mut self.top_idx, BROWSER_ROWS, len, &mut self.selected_idx);
    }
}
