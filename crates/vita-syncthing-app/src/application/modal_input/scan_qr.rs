use crate::application::{QrScanFlow, UserCommand};
use crate::domain::AppState;
use crate::infrastructure::{InputFrame, BTN_CIRCLE};

pub fn handle(
    state: &mut AppState,
    input: InputFrame,
    return_share_idx: Option<usize>,
) -> UserCommand {
    let back = (input.pressed & BTN_CIRCLE) != 0;
    if back {
        QrScanFlow::close(state, return_share_idx);
    }
    UserCommand::None
}
