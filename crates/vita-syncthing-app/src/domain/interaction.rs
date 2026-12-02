use crate::domain::models::ActiveTab;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiAction {
    SwitchTab(ActiveTab),
    StartSync,
    ShowDeviceId,
    AddDevice,
    ConfirmQuit,

    Press(PadKey),
    ModalRow(usize),
    OpenKeyboard,
    Inert,

    NewShare,
    SelectShare(usize),
    ManageDevices(usize),
    DeleteShare(usize),

    PickerUp,
    PickerSelect(usize),
    PickerOpen(usize),

    ToggleTheme,
    CycleLanguage,
    ClearDeclinedFolders,
    OpenLogs,

    CloseLogs,
    ToggleLogHistory,
    ScrollLogsOlder,
    ScrollLogsNewer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusSlot {
    Header { col: usize },
    RowAction { row: usize, col: usize },
}

impl FocusSlot {
    pub fn row(&self) -> Option<usize> {
        match self {
            FocusSlot::Header { .. } => None,
            FocusSlot::RowAction { row, .. } => Some(*row),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutKey {
    Circle,
    Square,
    Triangle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadKey {
    Cross,
    Circle,
    Square,
    Triangle,
    L,
    R,
    Start,
    Select,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hotspot {
    pub rect: Rect,
    pub action: UiAction,
    pub focus: Option<FocusSlot>,
    pub shortcut: Option<ShortcutKey>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollTarget {
    FilesList,
    ShareList,
    LogLines,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollArea {
    pub rect: Rect,
    pub target: ScrollTarget,
    pub step: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HitMap {
    hotspots: Vec<Hotspot>,
    scroll_areas: Vec<ScrollArea>,
}

impl HitMap {
    pub fn clear(&mut self) {
        self.hotspots.clear();
        self.scroll_areas.clear();
    }

    pub fn add_scroll_area(&mut self, area: ScrollArea) {
        self.scroll_areas.push(area);
    }

    pub fn scroll_areas(&self) -> &[ScrollArea] {
        &self.scroll_areas
    }

    pub fn scroll_area_at(&self, x: i32, y: i32) -> Option<ScrollArea> {
        self.scroll_areas
            .iter()
            .rev()
            .find(|a| a.rect.contains(x, y))
            .copied()
    }

    pub fn add(&mut self, hotspot: Hotspot) {
        self.hotspots.push(hotspot);
    }

    pub fn hotspots(&self) -> &[Hotspot] {
        &self.hotspots
    }

    pub fn action_at(&self, x: i32, y: i32) -> Option<UiAction> {
        self.hotspots
            .iter()
            .rev()
            .find(|h| h.rect.contains(x, y))
            .map(|h| h.action)
    }

    pub fn focused_action(&self, slot: FocusSlot) -> Option<UiAction> {
        self.hotspots
            .iter()
            .find(|h| h.focus == Some(slot))
            .map(|h| h.action)
    }

    pub fn shortcut_action(
        &self,
        key: ShortcutKey,
        selected_row: Option<usize>,
    ) -> Option<UiAction> {
        let with_key = || {
            self.hotspots
                .iter()
                .filter(move |h| h.shortcut == Some(key))
        };
        let row_of = |h: &Hotspot| h.focus.and_then(|f| f.row());
        selected_row
            .and_then(|selected| with_key().find(|h| row_of(h) == Some(selected)))
            .or_else(|| with_key().find(|h| row_of(h).is_none()))
            .map(|h| h.action)
    }
}
