mod cluster_exchange;
pub mod context;
pub mod control;
mod dispatch;
mod download;
pub mod events;
mod folder_requests;
pub mod folders;
mod index_exchange;
mod initial_sync;
mod keepalive;
pub mod outcome;
mod override_changes;
pub mod params;
mod persistent;
mod revert;
mod secondary;
pub mod tuning;
pub mod upload;

use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub use control::SyncControl;
pub use events::SyncEvent;
pub use outcome::{PeerHandshakeResult, SyncSessionStatus};
pub use params::SessionParams;
pub use secondary::{
    accept_secondary_cluster_config, SecondaryInbox, SecondaryInboxRegistration,
    MAX_SECONDARIES_PER_PEER,
};
pub use tuning::SyncTuning;

use cluster_exchange::{exchange_cluster_config, ClusterExchange};
use context::SessionContext;
use dispatch::with_context;
use folders::FolderSyncState;
use initial_sync::{run_initial_sync, InitialSync};
use persistent::{run_persistent_session, PersistentLinks};
use secondary::{
    attach_inbound_secondaries, desired_secondary_count, open_secondary_bep_stream,
    SecondaryBepConn,
};

use std::net::TcpStream;

use crate::tls::client::{open_bep_tls_stream, wrap_bep_tls_stream};
use crate::tls::verifier::ObservedDeviceId;
use crate::tls::{BepTlsStream, IncomingBepStream};

const SECONDARY_OPEN_TIMEOUT: Duration = Duration::from_millis(2000);

pub fn connect_and_sync<F>(
    params: &SessionParams<'_>,
    peer_addr: SocketAddr,
    on_event: F,
) -> io::Result<PeerHandshakeResult>
where
    F: FnMut(SyncEvent),
{
    let (stream, observed_device_id) = open_bep_tls_stream(
        params.identity,
        peer_addr,
        params.expected_device_id,
        params.timeout,
    )
    .map_err(|e| with_context("TCP connect", e))?;
    run_bep_session(
        params,
        stream,
        observed_device_id,
        peer_addr,
        true,
        on_event,
    )
}

pub fn connect_and_sync_stream<F>(
    params: &SessionParams<'_>,
    tcp: TcpStream,
    peer_addr: SocketAddr,
    on_event: F,
) -> io::Result<PeerHandshakeResult>
where
    F: FnMut(SyncEvent),
{
    let (stream, observed_device_id) = wrap_bep_tls_stream(
        params.identity,
        tcp,
        params.expected_device_id,
        params.timeout,
    )
    .map_err(|e| with_context("TLS wrap", e))?;
    let mut hello = params.hello.clone();
    hello.num_connections = 1;
    let adjusted = SessionParams {
        hello: &hello,
        ..params.clone()
    };
    run_bep_session(
        &adjusted,
        stream,
        observed_device_id,
        peer_addr,
        false,
        on_event,
    )
}

pub fn accept_and_sync<F>(
    params: &SessionParams<'_>,
    incoming: IncomingBepStream,
    peer_addr: SocketAddr,
    on_event: F,
) -> io::Result<PeerHandshakeResult>
where
    F: FnMut(SyncEvent),
{
    let peer_device_id = incoming.peer_device_id();
    if let Some(expected) = params.expected_device_id {
        if !expected.matches_peer(&peer_device_id) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("Peer TLS DeviceId ({peer_device_id}) != expected DeviceId ({expected})"),
            ));
        }
    }
    let mut hello = params.hello.clone();
    if params.secondary_inbox.is_some() {
        if hello.num_connections < 3 {
            hello.num_connections = 3;
        }
    } else {
        hello.num_connections = 1;
    }
    let adjusted = SessionParams {
        hello: &hello,
        ..params.clone()
    };
    let observed: ObservedDeviceId = Arc::new(Mutex::new(Some(peer_device_id)));
    run_bep_session(
        &adjusted,
        incoming.stream,
        observed,
        peer_addr,
        false,
        on_event,
    )
}

fn run_bep_session<F>(
    params: &SessionParams<'_>,
    mut stream: BepTlsStream,
    observed_device_id: ObservedDeviceId,
    peer_addr: SocketAddr,
    allow_secondary: bool,
    mut on_event: F,
) -> io::Result<PeerHandshakeResult>
where
    F: FnMut(SyncEvent),
{
    let observed = || observed_device_id.lock().ok().and_then(|g| *g);
    let control = params.control.as_deref();

    let peer_hello = match params.hello.exchange(&mut stream) {
        Ok(hello) => hello,
        Err(e) => {
            return match observed() {
                Some(peer_device_id) => Ok(PeerHandshakeResult {
                    peer_addr,
                    peer_device_id,
                    peer_hello: None,
                    session_status: SyncSessionStatus::AwaitingPairing,
                }),
                None => Err(e),
            };
        }
    };

    let peer_device_id =
        observed().ok_or_else(|| io::Error::other("Peer certificate was not observed"))?;
    let mut result = PeerHandshakeResult {
        peer_addr,
        peer_device_id,
        peer_hello: Some(peer_hello.clone()),
        session_status: SyncSessionStatus::AwaitingPairing,
    };

    let (inbound_sec_rx, _sec_reg) = match params.secondary_inbox.as_ref() {
        Some(inbox) => {
            let (rx, reg) = inbox.register(peer_device_id);
            (Some(rx), Some(reg))
        }
        None => (None, None),
    };

    let mut ctx = SessionContext::new(
        params.identity,
        params.hello,
        params.storage,
        result.peer_device_id,
        &mut on_event,
    );
    if let Some(ctrl) = control {
        ctx.set_control(ctrl);
    }
    let mut folders = FolderSyncState::default();

    match exchange_cluster_config(&mut stream, &mut ctx, &mut folders, peer_addr, &peer_hello) {
        Ok(ClusterExchange::Established) => {}
        Ok(ClusterExchange::AwaitingPairing) => return Ok(result),
        Ok(ClusterExchange::ClosedByPeer(reason)) => {
            if control.is_some() && ctx.peer_connected() {
                ctx.emit(SyncEvent::SessionEnded {
                    peer_device_id: ctx.peer_device_id,
                    reason: format!("closed by peer: {reason}"),
                });
            }
            result.session_status = SyncSessionStatus::ClosedByPeer(reason);
            return Ok(result);
        }
        Err(e) => {
            if control.is_some() && ctx.peer_connected() {
                ctx.emit(SyncEvent::SessionEnded {
                    peer_device_id: ctx.peer_device_id,
                    reason: format!("cluster exchange failed: {e}"),
                });
            }
            return Err(e);
        }
    }

    let desired_secondary = if allow_secondary {
        desired_secondary_count(&peer_hello, params.hello)
    } else {
        0
    };
    let secondaries_opened_at = Instant::now();
    let mut secondaries: Vec<SecondaryBepConn> = (0..desired_secondary)
        .filter_map(|_| open_secondary_bep_stream(&ctx, peer_addr, SECONDARY_OPEN_TIMEOUT).ok())
        .collect();
    attach_inbound_secondaries(inbound_sec_rx.as_ref(), &mut secondaries);

    let initial = match run_initial_sync(
        &mut stream,
        &mut ctx,
        &mut folders,
        &mut secondaries,
        secondaries_opened_at,
        inbound_sec_rx.as_ref(),
        control.is_some(),
    ) {
        Ok(initial) => initial,
        Err(e) => {
            if control.is_some() && ctx.peer_connected() {
                ctx.emit(SyncEvent::SessionEnded {
                    peer_device_id: ctx.peer_device_id,
                    reason: format!("initial sync failed: {e}"),
                });
            }
            return Err(e);
        }
    };
    if let InitialSync::ClosedByPeer(reason) = initial {
        if control.is_some() && ctx.peer_connected() {
            ctx.emit(SyncEvent::SessionEnded {
                peer_device_id: ctx.peer_device_id,
                reason: format!("closed by peer: {reason}"),
            });
        }
        result.session_status = SyncSessionStatus::ClosedByPeer(reason);
        return Ok(result);
    }

    if let Some(ctrl) = control {
        let links = PersistentLinks {
            peer_addr,
            secondaries,
            desired_secondary,
            inbound_sec_rx,
        };
        run_persistent_session(&mut stream, &mut ctx, &mut folders, links, ctrl);
    }

    let stats = ctx.stats;
    result.session_status = SyncSessionStatus::Active {
        shared_folders: folders.shared_folders,
        files_up_to_date: stats.files_up_to_date,
        files_downloaded: stats.files_downloaded,
        bytes_downloaded: stats.bytes_downloaded,
        blocks_uploaded: stats.blocks_uploaded,
        bytes_uploaded: stats.bytes_uploaded,
    };
    Ok(result)
}
