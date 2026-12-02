#![allow(dead_code)]

pub fn temp_test_dir(suffix: &str) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = format!("/tmp/vita-syncthing-test-{}-{}", suffix, nanos);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

use vita_syncthing_app::application::{InputController, UserCommand};
use vita_syncthing_app::domain::{AppState, Rect, UiAction};
use vita_syncthing_app::infrastructure::{ConfigRepository, InputFrame, TouchDrag};
use vita_syncthing_app::ui::gfx::Gfx;
use vita_syncthing_app::ui::renderer::draw_frame;

thread_local! {
    static CANVAS: std::cell::RefCell<Gfx> = std::cell::RefCell::new(Gfx::new());
}

pub fn draw(state: &mut AppState) {
    CANVAS.with(|canvas| draw_frame(&mut canvas.borrow_mut(), state));
}

pub fn feed(state: &mut AppState, repo: &ConfigRepository, input: InputFrame) -> UserCommand {
    draw(state);
    InputController::handle_input(state, repo, input)
}

pub fn press(state: &mut AppState, repo: &ConfigRepository, buttons: u32) -> UserCommand {
    feed(
        state,
        repo,
        InputFrame {
            pressed: buttons,
            any_activity: true,
            ..Default::default()
        },
    )
}

pub fn tap(state: &mut AppState, repo: &ConfigRepository, x: usize, y: usize) -> UserCommand {
    feed(
        state,
        repo,
        InputFrame {
            touch_tap: Some((x, y)),
            any_activity: true,
            ..Default::default()
        },
    )
}

pub fn rects_of(state: &mut AppState, action: UiAction) -> Vec<Rect> {
    draw(state);
    state
        .hit_map
        .hotspots()
        .iter()
        .filter(|h| h.action == action)
        .map(|h| h.rect)
        .collect()
}

pub fn rect_of(state: &mut AppState, action: UiAction) -> Rect {
    *rects_of(state, action)
        .first()
        .unwrap_or_else(|| panic!("{action:?} is not on screen"))
}

pub fn tap_rect(state: &mut AppState, repo: &ConfigRepository, rect: Rect) -> UserCommand {
    tap(
        state,
        repo,
        (rect.x + rect.w / 2) as usize,
        (rect.y + rect.h / 2) as usize,
    )
}

pub fn tap_action(state: &mut AppState, repo: &ConfigRepository, action: UiAction) -> UserCommand {
    let rect = *rects_of(state, action)
        .last()
        .unwrap_or_else(|| panic!("{action:?} is not on screen"));
    tap_rect(state, repo, rect)
}

pub fn drag_over(
    state: &mut AppState,
    repo: &ConfigRepository,
    target: vita_syncthing_app::domain::ScrollTarget,
    dy: i32,
    steps: i32,
) {
    draw(state);
    let area = *state
        .hit_map
        .scroll_areas()
        .iter()
        .find(|a| a.target == target)
        .unwrap_or_else(|| panic!("no {target:?} scroll area on screen"));
    let start = (
        (area.rect.x + area.rect.w / 2) as usize,
        (area.rect.y + area.rect.h / 2) as usize,
    );
    for i in 1..=steps.max(1) {
        let total_dy = dy * i / steps.max(1);
        let pos = (start.0, (start.1 as i32 + total_dy).clamp(0, 543) as usize);
        feed(
            state,
            repo,
            InputFrame {
                touch_drag: Some(TouchDrag {
                    start,
                    total_dy,
                    started: i == 1,
                }),
                touch_pos: Some(pos),
                any_activity: true,
                ..Default::default()
            },
        );
    }
}
