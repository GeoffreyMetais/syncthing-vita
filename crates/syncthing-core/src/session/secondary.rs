use std::io;
use std::net::SocketAddr;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::context::SessionContext;
use super::upload::serve_block_request;
use crate::bep::{write_bep_message, BepClusterConfig, BepHello, BepMessageType};
use crate::device_id::DeviceId;
use crate::tls::client::open_bep_tls_stream;
use crate::tls::polling::try_read_bep_message;
use crate::tls::BepTlsStream;

pub const MAX_SECONDARIES_PER_PEER: usize = 2;

const SECONDARY_POLL: Duration = Duration::from_millis(35);
const PROMOTION_BUDGET: Duration = Duration::from_millis(1400);
const MIN_PROMOTION_WAIT: Duration = Duration::from_millis(250);
const PROMOTION_POLL_SLICE: Duration = Duration::from_millis(350);
const INBOUND_SECONDARY_CHECK_TIMEOUT: Duration = Duration::from_secs(2);

pub struct SecondaryBepConn {
    pub stream: BepTlsStream,
    pub promoted: bool,
}

#[derive(Debug, Default)]
pub struct SecondaryInbox {
    inboxes: Mutex<Vec<(DeviceId, Sender<BepTlsStream>)>>,
}

pub struct SecondaryInboxRegistration {
    inbox: Arc<SecondaryInbox>,
    peer_device_id: DeviceId,
}

impl Drop for SecondaryInboxRegistration {
    fn drop(&mut self) {
        self.inbox.unregister(&self.peer_device_id);
    }
}

impl SecondaryInbox {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(
        self: &Arc<Self>,
        peer_device_id: DeviceId,
    ) -> (Receiver<BepTlsStream>, SecondaryInboxRegistration) {
        let (tx, rx) = mpsc::channel();
        let mut guard = self.inboxes.lock().unwrap_or_else(|p| p.into_inner());
        guard.retain(|(id, _)| !id.matches_peer(&peer_device_id));
        guard.push((peer_device_id, tx));
        (
            rx,
            SecondaryInboxRegistration {
                inbox: Arc::clone(self),
                peer_device_id,
            },
        )
    }

    pub fn unregister(&self, peer_device_id: &DeviceId) {
        let mut guard = self.inboxes.lock().unwrap_or_else(|p| p.into_inner());
        guard.retain(|(id, _)| !id.matches_peer(peer_device_id));
    }

    pub fn has_active_session(&self, peer_device_id: &DeviceId) -> bool {
        let guard = self.inboxes.lock().unwrap_or_else(|p| p.into_inner());
        guard
            .iter()
            .any(|(id, tx)| id.matches_peer(peer_device_id) && !is_disconnected(tx))
    }

    pub fn deliver(
        &self,
        peer_device_id: &DeviceId,
        stream: BepTlsStream,
    ) -> Result<(), Box<BepTlsStream>> {
        let sender = {
            let guard = self.inboxes.lock().unwrap_or_else(|p| p.into_inner());
            guard
                .iter()
                .find(|(id, _)| id.matches_peer(peer_device_id))
                .map(|(_, tx)| tx.clone())
        };
        match sender {
            Some(tx) => tx.send(stream).map_err(|e| Box::new(e.0)),
            None => Err(Box::new(stream)),
        }
    }
}

fn is_disconnected(tx: &Sender<BepTlsStream>) -> bool {
    let _ = tx;
    false
}

pub fn accept_secondary_cluster_config(
    stream: &mut BepTlsStream,
    our_hello: &BepHello,
) -> io::Result<bool> {
    let mut hello = our_hello.clone();
    if hello.num_connections < 3 {
        hello.num_connections = 3;
    }
    let _peer_hello = hello.exchange(stream)?;
    let Some((msg_type, payload)) = try_read_bep_message(stream, INBOUND_SECONDARY_CHECK_TIMEOUT)?
    else {
        return Ok(false);
    };
    if msg_type != BepMessageType::ClusterConfig {
        return Ok(false);
    }
    let cfg = BepClusterConfig::decode(&payload)?;
    Ok(cfg.secondary)
}

pub fn attach_inbound_secondaries(
    rx: Option<&Receiver<BepTlsStream>>,
    secondaries: &mut Vec<SecondaryBepConn>,
) -> bool {
    let Some(rx) = rx else {
        return false;
    };
    let mut attached = false;
    while let Ok(mut sec_stream) = rx.try_recv() {
        if secondaries.len() >= MAX_SECONDARIES_PER_PEER {
            drop(sec_stream);
            continue;
        }
        if write_bep_message(
            &mut sec_stream,
            BepMessageType::ClusterConfig,
            &BepClusterConfig::encode_secondary(),
        )
        .is_ok()
        {
            secondaries.push(SecondaryBepConn {
                stream: sec_stream,
                promoted: true,
            });
            attached = true;
        }
    }
    attached
}

pub fn desired_secondary_count(peer_hello: &BepHello, our_hello: &BepHello) -> usize {
    if peer_hello.num_connections > 1 {
        (peer_hello.num_connections.max(our_hello.num_connections) - 1).clamp(0, 2) as usize
    } else {
        0
    }
}

pub fn open_secondary_bep_stream(
    ctx: &SessionContext<'_>,
    peer_addr: SocketAddr,
    timeout: Duration,
) -> io::Result<SecondaryBepConn> {
    let (mut stream, _) =
        open_bep_tls_stream(ctx.identity, peer_addr, Some(ctx.peer_device_id), timeout)?;
    let _ = ctx.hello.exchange(&mut stream)?;
    write_bep_message(
        &mut stream,
        BepMessageType::ClusterConfig,
        &BepClusterConfig::encode_secondary(),
    )?;
    Ok(SecondaryBepConn {
        stream,
        promoted: false,
    })
}

pub fn poll_secondary_stream(
    sec: &mut SecondaryBepConn,
    poll_timeout: Duration,
    stop_when_promoted: bool,
    ctx: &mut SessionContext<'_>,
) -> io::Result<()> {
    loop {
        match try_read_bep_message(&mut sec.stream, poll_timeout)? {
            None => return Ok(()),
            Some((BepMessageType::ClusterConfig, _)) => {
                sec.promoted = true;
                if stop_when_promoted {
                    return Ok(());
                }
            }
            Some((BepMessageType::Request, payload)) => {
                serve_block_request(&mut sec.stream, ctx, &payload)?;
            }
            Some((BepMessageType::Ping, _)) => {
                write_bep_message(&mut sec.stream, BepMessageType::Ping, &[])?;
            }
            Some((BepMessageType::Close, _)) => {
                return Err(io::Error::new(
                    io::ErrorKind::ConnectionAborted,
                    "Secondary connection closed by peer",
                ));
            }
            Some(_) => {}
        }
    }
}

pub fn poll_all_secondaries(secondaries: &mut Vec<SecondaryBepConn>, ctx: &mut SessionContext<'_>) {
    secondaries.retain_mut(|sec| poll_secondary_stream(sec, SECONDARY_POLL, false, ctx).is_ok());
}

pub fn wait_for_promotion(
    secondaries: &mut [SecondaryBepConn],
    opened_at: Instant,
    ctx: &mut SessionContext<'_>,
) {
    if secondaries.is_empty() {
        return;
    }
    let budget = PROMOTION_BUDGET
        .saturating_sub(opened_at.elapsed())
        .max(MIN_PROMOTION_WAIT);
    let deadline = Instant::now() + budget;
    for sec in secondaries {
        while !sec.promoted && Instant::now() < deadline {
            let slice = deadline
                .saturating_duration_since(Instant::now())
                .min(PROMOTION_POLL_SLICE);
            if poll_secondary_stream(sec, slice, true, ctx).is_err() {
                break;
            }
        }
    }
}

pub fn ping_all_secondaries(secondaries: &mut Vec<SecondaryBepConn>) {
    secondaries
        .retain_mut(|sec| write_bep_message(&mut sec.stream, BepMessageType::Ping, &[]).is_ok());
}
