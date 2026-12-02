use super::context::SessionContext;
use crate::bep::{write_bep_message, BepMessageType};
use crate::tls::BepTlsStream;

pub fn send_keepalive_if_due(stream: &mut BepTlsStream, ctx: &mut SessionContext<'_>) {
    if ctx.keepalive_due() {
        let _ = write_bep_message(stream, BepMessageType::Ping, &[]);
    }
}
