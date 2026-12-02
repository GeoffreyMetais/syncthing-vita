use std::io;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;

use syncthing_core::{accept_bep_tls_stream, accept_secondary_cluster_config};

use super::connection_slots::{ConnectionSlot, ConnectionSlots};
use super::context::DaemonContext;
use super::log::log;
use super::sessions::{run_session, Link, SessionEnd};
use super::timing::{CONNECT_TIMEOUT, MAX_UNAUTHENTICATED_CONNECTIONS, STOP_CHECK_STEP};

pub fn bind(ctx: &DaemonContext, addr: SocketAddr) -> io::Result<TcpListener> {
    let listener = TcpListener::bind(addr)?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    *ctx.listen_port.lock().unwrap_or_else(|p| p.into_inner()) = Some(port);
    log(&format!("Listening on {}", listener.local_addr()?));
    Ok(listener)
}

pub fn run_listener(ctx: Arc<DaemonContext>, listener: TcpListener) {
    let slots = ConnectionSlots::new(MAX_UNAUTHENTICATED_CONNECTIONS);
    while !ctx.is_stopping() {
        match listener.accept() {
            Ok((tcp, addr)) => {
                let Some(slot) = slots.try_take() else {
                    if ctx.first_report("listener", "too-many-unauthenticated") {
                        log(&format!(
                            "Too many connections in progress: closing new ones (from {addr})"
                        ));
                    }
                    drop(tcp);
                    continue;
                };
                let ctx = Arc::clone(&ctx);
                let spawned = std::thread::Builder::new()
                    .name("incoming".to_owned())
                    .spawn(move || handle_connection(&ctx, tcp, addr, slot));
                if let Err(e) = spawned {
                    log(&format!("Cannot handle the connection from {addr}: {e}"));
                }
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                std::thread::sleep(STOP_CHECK_STEP);
            }
            Err(e) => {
                log(&format!("Accept failed: {e}"));
                std::thread::sleep(STOP_CHECK_STEP);
            }
        }
    }
}

fn handle_connection(ctx: &DaemonContext, tcp: TcpStream, addr: SocketAddr, slot: ConnectionSlot) {
    if tcp.set_nonblocking(false).is_err() {
        return;
    }
    let stream = match accept_bep_tls_stream(&ctx.identity, tcp, CONNECT_TIMEOUT) {
        Ok(stream) => stream,
        Err(e) => {
            log(&format!("TLS handshake with {addr} failed: {e}"));
            return;
        }
    };
    let device = stream.peer_device_id();
    let Some(peer) = ctx.peer(&device) else {
        ctx.report_unknown_device("tcp", device, || {
            format!(
                "Connection from unknown device {device} at {addr}. To accept it: syncthing-cli device add {device}"
            )
        });
        return;
    };
    drop(slot);
    if ctx.table().is_claimed(&device) && ctx.secondary_inbox.has_active_session(&device) {
        let mut tls_stream = stream.into_stream();
        if let Ok(true) = accept_secondary_cluster_config(&mut tls_stream, &ctx.hello) {
            let _ = ctx.secondary_inbox.deliver(&device, tls_stream);
        }
        return;
    }
    match run_session(
        ctx,
        peer,
        Link::Incoming {
            stream: Box::new(stream),
            addr,
        },
    ) {
        SessionEnd::Ran | SessionEnd::AlreadyConnected => {}
        SessionEnd::NotAccepted(reason) => {
            log(&format!(
                "{} ({addr}) did not accept us: {reason}",
                peer.name
            ));
        }
        SessionEnd::ClosedByPeer(reason) => {
            log(&format!(
                "{} ({addr}) closed the session: {reason}",
                peer.name
            ));
        }
        SessionEnd::Failed(e) => log(&format!("Session with {} ({addr}) failed: {e}", peer.name)),
    }
}
