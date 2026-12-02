use crate::domain::ThemeMode;
use crate::ui::gfx::{rgb, rgba, Color};

pub const SIDEBAR_W: i32 = 212;
pub const CONTENT_X: i32 = 236;
pub const CONTENT_R: i32 = 936;
pub const CONTENT_W: i32 = CONTENT_R - CONTENT_X;
pub const CONTENT_Y: i32 = 86;
pub const CONTENT_B: i32 = 488;
pub const HINT_Y: i32 = 500;

pub const BROWSER_TOP: i32 = 134;
pub const BROWSER_STEP: i32 = 42;

pub const SETTINGS_DEVICES_Y: i32 = CONTENT_Y + 118;
pub const SETTINGS_DEVICES_B: i32 = SETTINGS_DEVICES_Y + 52;
pub const SETTINGS_LANGUAGE_Y: i32 = SETTINGS_DEVICES_B + 8;
pub const SETTINGS_LANGUAGE_B: i32 = SETTINGS_LANGUAGE_Y + 50;
pub const SETTINGS_DECLINED_Y: i32 = SETTINGS_LANGUAGE_B + 8;
pub const SETTINGS_DECLINED_B: i32 = SETTINGS_DECLINED_Y + 56;

pub const MANAGE_DEVICES_W: i32 = 780;
pub const MANAGE_DEVICES_H: i32 = 390;

pub const CONFIRM_QUIT_W: i32 = 720;
pub const CONFIRM_QUIT_H: i32 = 236;

pub const SCAN_QR_VIEW_W: i32 = 480;
pub const SCAN_QR_VIEW_H: i32 = 270;

pub const fn scan_qr_modal_rect() -> (usize, usize, usize, usize) {
    let w = SCAN_QR_VIEW_W as usize + 56;
    let h = SCAN_QR_VIEW_H as usize + 140;
    ((960 - w) / 2, (HINT_Y as usize - h) / 2, w, h)
}

pub const fn folder_offer_modal_rect() -> (usize, usize, usize, usize) {
    let w = 620;
    let h = 260;
    ((960 - w) / 2, (HINT_Y as usize - h) / 2, w, h)
}

pub const FOLDER_OFFER_SLOT_W: usize = 160;

pub const fn folder_offer_slot_x(slot: usize) -> usize {
    let (dx, _, w, _) = folder_offer_modal_rect();
    dx + w - 28 - (3 - slot) * FOLDER_OFFER_SLOT_W - (2 - slot) * 12
}

pub const fn add_device_modal_height(keypad_visible: bool) -> i32 {
    if keypad_visible {
        424
    } else {
        256
    }
}

pub const ACTION_TOUCH_H: i32 = 40;

pub const HINT_TOUCH_MARGIN: i32 = 8;

pub const C_GOOD: Color = rgb(102, 187, 106);
pub const C_WARN: Color = rgb(255, 193, 77);
pub const C_BAD: Color = rgb(239, 83, 80);
pub const C_PROGRESS_TRACK: Color = rgb(38, 47, 56);

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct UiTheme {
    pub bg: Color,
    pub sidebar: Color,
    pub card: Color,
    pub card_hi: Color,
    pub border: Color,
    pub text: Color,
    pub dim: Color,
    pub faint: Color,
    pub accent: Color,
    pub accent_hi: Color,
    pub accent_bg: Color,
    pub on_accent: Color,
    pub divider: bool,
}

impl UiTheme {
    pub const fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Oled => Self::oled(),
        }
    }

    pub const fn dark() -> Self {
        Self {
            bg: rgb(15, 19, 23),
            sidebar: rgb(11, 14, 17),
            card: rgb(25, 31, 37),
            card_hi: rgb(31, 40, 48),
            border: rgb(40, 49, 58),
            text: rgb(232, 238, 243),
            dim: rgb(140, 152, 164),
            faint: rgb(88, 99, 110),
            accent: rgb(38, 166, 154),
            accent_hi: rgb(72, 208, 190),
            accent_bg: rgba(38, 166, 154, 46),
            on_accent: rgb(6, 24, 22),
            divider: false,
        }
    }

    pub const fn oled() -> Self {
        Self {
            bg: rgb(0, 0, 0),
            sidebar: rgb(0, 0, 0),
            card: rgb(15, 15, 16),
            card_hi: rgb(26, 27, 28),
            border: rgb(38, 40, 42),
            text: rgb(240, 242, 244),
            dim: rgb(150, 156, 162),
            faint: rgb(96, 101, 106),
            accent: rgb(38, 166, 154),
            accent_hi: rgb(72, 208, 190),
            accent_bg: rgba(38, 166, 154, 46),
            on_accent: rgb(2, 20, 18),
            divider: true,
        }
    }
}
