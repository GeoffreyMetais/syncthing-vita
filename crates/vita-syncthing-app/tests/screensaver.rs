use vita_syncthing_app::domain::AppState;
use vita_syncthing_app::ui::gfx::{rgb, Gfx, GFX_W};
use vita_syncthing_app::ui::screens::{render_oled_screensaver, SAVER_W};
use vita_syncthing_app::ui::theme::UiTheme;

fn progress_bar_drawn(state: &AppState) -> bool {
    let mut gfx = Gfx::new();
    render_oled_screensaver(&mut gfx, &UiTheme::for_mode(state.theme_mode), state);
    let (bx, by) = (state.saver.x as i32, state.saver.y as i32);
    let black = rgb(0, 0, 0);
    (by + 104..by + 112).any(|y| {
        (bx + 2..bx + SAVER_W as i32 - 6).any(|x| gfx.pixels[(y * GFX_W + x) as usize] != black)
    })
}

#[test]
fn test_progress_bar_only_while_transferring() {
    let mut state = AppState::new(Vec::new(), Vec::new(), "/tmp");

    assert!(!progress_bar_drawn(&state));
    state.session_connected = true;
    assert!(!progress_bar_drawn(&state));

    state.uploading = true;
    assert!(progress_bar_drawn(&state));

    state.uploading = false;
    state.sync_in_progress = true;
    state.progress_pct = Some(0);
    assert!(progress_bar_drawn(&state));
}
