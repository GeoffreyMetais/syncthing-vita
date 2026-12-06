use crate::domain::{
    ActiveTab, AppState, FocusSlot, HitMap, Hotspot, NavFocus, PadKey, Rect, ShortcutKey, UiAction,
    UiText,
};
use crate::ui::gfx::{
    rgb, with_alpha, Align, Color, FontWeight, Gfx, Icon, PadButton, GFX_H, GFX_W,
};
use crate::ui::i18n::{self, Strings};
use crate::ui::theme::{
    UiTheme, ACTION_TOUCH_H, CONTENT_R, CONTENT_W, CONTENT_X, HINT_TOUCH_MARGIN, HINT_Y, SIDEBAR_W,
};
use crate::ui::transfer_card::draw_transfer_card;

pub fn draw_card(gfx: &mut Gfx, th: &UiTheme, x: i32, y: i32, w: i32, h: i32, focused: bool) {
    let bg = if focused { th.card_hi } else { th.card };
    gfx.rrect(x, y, w, h, th.card_radius, bg);
    if focused {
        gfx.rrect_outline(x, y, w, h, th.card_radius, 2, th.accent);
    } else {
        gfx.rrect_outline(x, y, w, h, th.card_radius, 1, th.border);
    }
}

pub fn draw_chip(
    gfx: &mut Gfx,
    th: &UiTheme,
    right_x: i32,
    cy: i32,
    text: &str,
    col: Color,
) -> i32 {
    let w = gfx.text_width(13, FontWeight::Medium, text) + 22;
    let r = th.button_radius.min(12);
    gfx.rrect(right_x - w, cy - 12, w, 24, r, with_alpha(col, 44));
    gfx.text(
        right_x - w / 2,
        cy,
        13,
        FontWeight::Medium,
        col,
        Align::Center,
        text,
    );
    w
}

pub fn action_width(gfx: &mut Gfx, btn: PadButton, label: &str) -> i32 {
    8 + Gfx::pad_button_width(btn, 22) + 8 + gfx.text_width(15, FontWeight::Medium, label) + 16
}

pub fn draw_action(
    gfx: &mut Gfx,
    th: &UiTheme,
    x: i32,
    cy: i32,
    btn: PadButton,
    label: &str,
) -> i32 {
    let gw = Gfx::pad_button_width(btn, 22);
    let tw = gfx.text_width(15, FontWeight::Medium, label);
    let w = 8 + gw + 8 + tw + 16;
    let r = th.button_radius;
    gfx.rrect(x, cy - 17, w, 34, r, th.btn);
    gfx.rrect_outline(x, cy - 17, w, 34, r, 1, th.border);
    gfx.pad_button_themed(btn, x + 8 + gw / 2 + 1, cy, 22, th.dpad_on, th.dpad_off);
    gfx.text(
        x + 8 + gw + 8,
        cy,
        15,
        FontWeight::Medium,
        th.text,
        Align::Left,
        label,
    );
    w
}

#[allow(clippy::too_many_arguments)]
pub fn draw_action_hotspot(
    gfx: &mut Gfx,
    th: &UiTheme,
    hits: &mut HitMap,
    x: i32,
    cy: i32,
    btn: PadButton,
    label: &str,
    action: UiAction,
    focus: FocusSlot,
    focused: bool,
) -> i32 {
    let w = draw_action(gfx, th, x, cy, btn, label);
    if focused {
        draw_focus_ring(gfx, th, x, cy, w);
    }
    let shortcut = shortcut_of(btn);
    hits.add(Hotspot {
        rect: Rect::new(x, cy - ACTION_TOUCH_H / 2, w, ACTION_TOUCH_H),
        action,
        focus: Some(focus),
        shortcut,
    });
    w
}

pub fn draw_focus_ring(gfx: &mut Gfx, th: &UiTheme, x: i32, cy: i32, w: i32) {
    let r = (th.button_radius + 4).min(21);
    gfx.rrect_outline(x - 4, cy - 21, w + 8, 42, r, 2, th.accent_hi);
}

pub fn draw_row_tick(gfx: &mut Gfx, th: &UiTheme, cx: i32, cy: i32, on: bool) {
    if on {
        gfx.circle(cx as f32, cy as f32, 10.0, th.accent);
        gfx.icon(Icon::Check, cx as f32, cy as f32, 16.0, th.on_accent);
    } else {
        gfx.ring(cx as f32, cy as f32, 9.0, 1.8, th.faint);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_progress(
    gfx: &mut Gfx,
    th: &UiTheme,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    pct: u32,
    col: Color,
) {
    gfx.rrect(x, y, w, h, h / 2, th.track);
    let p = pct.min(100);
    if p == 0 {
        return;
    }
    let fw = ((w as u32) * p / 100) as i32;
    gfx.rrect(x, y, fw.max(h), h, h / 2, col);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_indeterminate_progress(
    gfx: &mut Gfx,
    th: &UiTheme,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    tick: u32,
    col: Color,
) {
    gfx.rrect(x, y, w, h, h / 2, th.track);
    let seg_w = (w / 3).max(h * 2).min(w);
    let travel = (w - seg_w).max(0);
    let phase = (tick % 120) as i32;
    let pos = if phase < 60 { phase } else { 120 - phase };
    let offset = (travel * pos) / 60;
    gfx.rrect(x + offset, y, seg_w, h, h / 2, col);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_scrollbar(
    gfx: &mut Gfx,
    th: &UiTheme,
    x: i32,
    y: i32,
    h: i32,
    top: usize,
    rows: usize,
    count: usize,
) {
    if count <= rows || rows == 0 {
        return;
    }
    gfx.rrect(x, y, 4, h, 2, th.track);
    let thumb_h = ((h as usize) * rows / count).max(16) as i32;
    let thumb_y = y + ((h - thumb_h) as usize * top / (count - rows)) as i32;
    gfx.rrect(x, thumb_y, 4, thumb_h, 2, th.faint);
}

pub fn draw_page_title(gfx: &mut Gfx, th: &UiTheme, title: &str, right: Option<&str>) {
    gfx.text_fit(
        CONTENT_X,
        46,
        CONTENT_W - 200,
        26,
        FontWeight::Bold,
        th.text,
        Align::Left,
        title,
    );
    if let Some(r) = right {
        if !r.is_empty() {
            gfx.text_fit(
                CONTENT_R,
                48,
                240,
                14,
                FontWeight::Regular,
                th.dim,
                Align::Right,
                r,
            );
        }
    }
}

pub fn draw_chrome(gfx: &mut Gfx, th: &UiTheme, state: &AppState, hits: &mut HitMap) {
    let s = i18n::strings(state.language);
    let tabs = [
        (s.tab_overview, Icon::Vita, ActiveTab::Dashboard),
        (s.tab_files, Icon::Receive, ActiveTab::FolderPicker),
        (s.tab_settings, Icon::Settings, ActiveTab::Settings),
    ];

    gfx.clear(th.bg);
    gfx.rect(0, 0, SIDEBAR_W, HINT_Y, th.sidebar);
    gfx.rect(0, HINT_Y, GFX_W, GFX_H - HINT_Y, th.sidebar);
    if th.divider {
        gfx.rect(SIDEBAR_W - 1, 0, 1, HINT_Y, th.border);
        gfx.rect(0, HINT_Y, GFX_W, 1, th.border);
    }

    gfx.rrect(20, 22, 40, 40, th.card_radius.min(12), th.accent);
    gfx.icon(Icon::Logo, 40.0, 42.0, 34.0, rgb(255, 255, 255));
    gfx.text(
        70,
        42,
        21,
        FontWeight::Bold,
        th.text,
        Align::Left,
        s.app_title,
    );

    let tab_r = th.button_radius.clamp(6, 12);
    for (i, &(name, icon, tab)) in tabs.iter().enumerate() {
        let y = 90 + (i as i32) * 50;
        let on = state.active_tab == tab;
        hits.add(Hotspot {
            rect: Rect::new(0, y - 3, SIDEBAR_W, 50),
            action: UiAction::SwitchTab(tab),
            focus: None,
            shortcut: None,
        });
        if on {
            gfx.rrect(12, y, SIDEBAR_W - 24, 44, tab_r, th.accent_bg);
            let (width, col) = if state.nav.focus == NavFocus::Sidebar {
                (2, th.accent_hi)
            } else {
                (1, th.accent)
            };
            gfx.rrect_outline(12, y, SIDEBAR_W - 24, 44, tab_r, width, col);
        }
        let fg = if on { th.accent_hi } else { th.dim };
        gfx.icon(icon, 38.0, (y + 22) as f32, 24.0, fg);
        gfx.text(62, y + 22, 17, FontWeight::Medium, fg, Align::Left, name);
    }

    draw_transfer_card(gfx, th, s, state, hits);

    let base = HINT_Y - 18;
    let wifi_ok = state.status_line != UiText::ScanningLan;
    gfx.icon(
        Icon::Wifi,
        30.0,
        (base - 4) as f32,
        18.0,
        if wifi_ok { th.good } else { th.warn },
    );
    let net_txt = if wifi_ok {
        s.protocol_tls
    } else {
        s.protocol_discovery
    };
    gfx.text_fit(
        48,
        base,
        SIDEBAR_W - 60,
        14,
        FontWeight::Regular,
        th.dim,
        Align::Left,
        net_txt,
    );
    gfx.text(
        20,
        base - 28,
        12,
        FontWeight::Regular,
        th.faint,
        Align::Left,
        s.app_version_label,
    );
}

#[derive(Debug, Clone, Copy)]
pub struct Hint<'a> {
    pub button: PadButton,
    pub second: Option<PadButton>,
    pub label: &'a str,
    pub action: Option<UiAction>,
}

impl<'a> Hint<'a> {
    pub const fn info(button: PadButton, second: Option<PadButton>, label: &'a str) -> Self {
        Self {
            button,
            second,
            label,
            action: None,
        }
    }

    pub const fn action(button: PadButton, label: &'a str, action: UiAction) -> Self {
        Self {
            button,
            second: None,
            label,
            action: Some(action),
        }
    }
}

fn shortcut_of(button: PadButton) -> Option<ShortcutKey> {
    match button {
        PadButton::Circle => Some(ShortcutKey::Circle),
        PadButton::Square => Some(ShortcutKey::Square),
        PadButton::Triangle => Some(ShortcutKey::Triangle),
        _ => None,
    }
}

fn hint_width(gfx: &mut Gfx, hint: &Hint, size: i32) -> i32 {
    let second = hint
        .second
        .map_or(0, |b| Gfx::pad_button_width(b, size) + 4);
    Gfx::pad_button_width(hint.button, size)
        + 4
        + second
        + 5
        + gfx.text_width(15, FontWeight::Medium, hint.label)
}

pub fn draw_hint_bar(gfx: &mut Gfx, th: &UiTheme, hits: &mut HitMap, items: &[Hint]) {
    gfx.rect(0, HINT_Y, GFX_W, GFX_H - HINT_Y, th.sidebar);
    if th.divider {
        gfx.rect(0, HINT_Y, GFX_W, 1, th.border);
    }
    let cy = HINT_Y + 22;
    let size = 24;
    let mut x = 22;
    for hint in items {
        let start_x = x;
        if start_x + hint_width(gfx, hint, size) > GFX_W - HINT_TOUCH_MARGIN {
            break;
        }
        let w1 = Gfx::pad_button_width(hint.button, size);
        gfx.pad_button_themed(hint.button, x + w1 / 2, cy, size, th.dpad_on, th.dpad_off);
        x += w1 + 4;
        if let Some(sec) = hint.second {
            let w2 = Gfx::pad_button_width(sec, size);
            gfx.pad_button_themed(sec, x + w2 / 2, cy, size, th.dpad_on, th.dpad_off);
            x += w2 + 4;
        }
        x += 5;
        x += gfx.text(
            x,
            cy,
            15,
            FontWeight::Medium,
            th.hint_text,
            Align::Left,
            hint.label,
        );
        if let Some(action) = hint.action {
            hits.add(Hotspot {
                rect: Rect::new(
                    start_x - HINT_TOUCH_MARGIN,
                    HINT_Y,
                    x - start_x + 2 * HINT_TOUCH_MARGIN,
                    GFX_H - HINT_Y,
                ),
                action,
                focus: None,
                shortcut: shortcut_of(hint.button),
            });
        }
        x += 22;
    }
}

fn pad_key_of(button: PadButton) -> Option<PadKey> {
    match button {
        PadButton::Cross => Some(PadKey::Cross),
        PadButton::Circle => Some(PadKey::Circle),
        PadButton::Square => Some(PadKey::Square),
        PadButton::Triangle => Some(PadKey::Triangle),
        PadButton::L => Some(PadKey::L),
        PadButton::R => Some(PadKey::R),
        PadButton::Start => Some(PadKey::Start),
        PadButton::Select => Some(PadKey::Select),
        PadButton::Dpad | PadButton::DpadLr | PadButton::DpadUd => None,
    }
}

pub fn declare_touch(hits: &mut HitMap, x: i32, y: i32, w: i32, h: i32, action: UiAction) {
    hits.add(Hotspot {
        rect: Rect::new(x, y, w, h),
        action,
        focus: None,
        shortcut: None,
    });
}

pub fn declare_modal(
    hits: &mut HitMap,
    (x, y, w, h): (i32, i32, i32, i32),
    outside: Option<PadKey>,
    inside: Option<PadKey>,
) {
    let action = |key: Option<PadKey>| key.map_or(UiAction::Inert, UiAction::Press);
    declare_touch(hits, 0, 0, GFX_W, GFX_H, action(outside));
    declare_touch(hits, x, y, w, h, action(inside));
}

pub const MODAL_PAD_X: i32 = 28;

pub const MODAL_HEADER_TEXT_DX: i32 = 52;

#[allow(clippy::too_many_arguments)]
pub fn draw_modal_card(
    gfx: &mut Gfx,
    th: &UiTheme,
    hits: &mut HitMap,
    w: i32,
    h: i32,
    dim: u8,
    close_key: Option<PadKey>,
    extra_key: Option<PadKey>,
) -> (i32, i32) {
    let dx = (GFX_W - w) / 2;
    let dy = (HINT_Y - h) / 2;
    let r = th.modal_radius;
    gfx.dim(dim);
    gfx.shadow(dx, dy, w, h, r);
    gfx.rrect(dx, dy, w, h, r, th.card);
    declare_modal(hits, (dx, dy, w, h), close_key, extra_key);
    gfx.rrect_outline(dx, dy, w, h, r, 1, th.border);
    (dx, dy)
}

pub struct ModalHeader<'a> {
    pub icon: Icon,
    pub icon_size: f32,
    pub icon_colour: Color,
    pub icon_disc: Color,
    pub title: &'a str,
    pub subtitle: Option<(&'a str, Color)>,
    pub compact: bool,
}

impl<'a> ModalHeader<'a> {
    pub fn new(
        icon: Icon,
        icon_size: f32,
        icon_colour: Color,
        icon_disc: Color,
        title: &'a str,
    ) -> Self {
        Self {
            icon,
            icon_size,
            icon_colour,
            icon_disc,
            title,
            subtitle: None,
            compact: false,
        }
    }

    pub fn subtitle(mut self, text: &'a str, colour: Color) -> Self {
        self.subtitle = Some((text, colour));
        self
    }

    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }
}

pub fn draw_modal_header(
    gfx: &mut Gfx,
    th: &UiTheme,
    dx: i32,
    dy: i32,
    text_max_w: i32,
    header: &ModalHeader<'_>,
) -> i32 {
    let (disc_dy, title_dy, title_size, sub_dy, sub_size) = if header.compact {
        (38, 29, 20, 51, 13)
    } else {
        (40, 31, 21, 54, 14)
    };
    let lx = dx + MODAL_PAD_X;
    gfx.circle(
        (lx + 20) as f32,
        (dy + disc_dy) as f32,
        20.0,
        header.icon_disc,
    );
    gfx.icon(
        header.icon,
        (lx + 20) as f32,
        (dy + disc_dy) as f32,
        header.icon_size,
        header.icon_colour,
    );
    gfx.text_fit(
        lx + MODAL_HEADER_TEXT_DX,
        dy + title_dy,
        text_max_w,
        title_size,
        FontWeight::Bold,
        th.text,
        Align::Left,
        header.title,
    );
    if let Some((text, colour)) = header.subtitle {
        gfx.text_fit(
            lx + MODAL_HEADER_TEXT_DX,
            dy + sub_dy,
            text_max_w,
            sub_size,
            FontWeight::Regular,
            colour,
            Align::Left,
            text,
        );
    }
    lx
}

pub fn draw_modal_separator(gfx: &mut Gfx, th: &UiTheme, dx: i32, dy: i32, w: i32, sep_dy: i32) {
    gfx.line(
        (dx + 24) as f32,
        (dy + sep_dy) as f32,
        (dx + w - 24) as f32,
        (dy + sep_dy) as f32,
        1.0,
        th.border,
    );
}

pub fn draw_press_button(
    gfx: &mut Gfx,
    th: &UiTheme,
    hits: &mut HitMap,
    x: i32,
    cy: i32,
    btn: PadButton,
    label: &str,
) -> i32 {
    let w = draw_action(gfx, th, x, cy, btn, label);
    if let Some(key) = pad_key_of(btn) {
        declare_touch(
            hits,
            x,
            cy - ACTION_TOUCH_H / 2,
            w,
            ACTION_TOUCH_H,
            UiAction::Press(key),
        );
    }
    w
}

pub fn draw_press_hints(
    gfx: &mut Gfx,
    th: &UiTheme,
    hits: &mut HitMap,
    items: &[(PadButton, Option<PadButton>, &str)],
) {
    let hints: Vec<Hint> = items
        .iter()
        .map(|&(button, second, label)| Hint {
            button,
            second,
            label,
            action: match second {
                None => pad_key_of(button).map(UiAction::Press),
                Some(_) => None,
            },
        })
        .collect();
    draw_hint_bar(gfx, th, hits, &hints);
}

pub fn draw_toast(gfx: &mut Gfx, th: &UiTheme, s: &Strings, toast_msg: Option<&(UiText, u32)>) {
    if let Some((msg, _)) = toast_msg {
        let msg = s.text(msg);
        let msg = msg.as_ref();
        let size = 16;
        let maxw = 700;
        let tw = gfx.text_width(size, FontWeight::Medium, msg).min(maxw);
        let w = tw + 48;
        let h = 42;
        let r = th.button_radius.min(21);
        let x = (GFX_W - w) / 2;
        let y = HINT_Y - 18 - h;
        gfx.shadow(x, y, w, h, r);
        gfx.rrect(x, y, w, h, r, th.toast);
        gfx.rrect_outline(x, y, w, h, r, 1, th.border);
        gfx.text_fit(
            GFX_W / 2,
            y + h / 2,
            maxw,
            size,
            FontWeight::Medium,
            th.text,
            Align::Center,
            msg,
        );
    }
}
