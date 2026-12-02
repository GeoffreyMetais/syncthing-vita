use std::io;
use std::time::Duration;

use super::context::SessionContext;
use super::folders::FolderSyncState;
use super::index_exchange::{handle_runtime_cluster_config, handle_runtime_index, RuntimeIndex};
use super::upload::serve_block_request;
use crate::bep::{write_bep_message, BepClose, BepDownloadProgress, BepMessageType};
use crate::tls::polling::try_read_bep_message;
use crate::tls::BepTlsStream;

pub enum Dispatched {
    Handled,
    IndexApplied,
    Closed(String),
}

pub fn next_primary_message(
    stream: &mut BepTlsStream,
    ctx: &mut SessionContext<'_>,
    poll_timeout: Duration,
) -> io::Result<Option<(BepMessageType, Vec<u8>)>> {
    if let Some(deferred) = ctx.take_deferred_message() {
        return Ok(Some(deferred));
    }
    try_read_bep_message(stream, poll_timeout)
}

pub fn dispatch_primary_message(
    stream: &mut BepTlsStream,
    ctx: &mut SessionContext<'_>,
    folders: &mut FolderSyncState,
    msg_type: BepMessageType,
    payload: &[u8],
    count_up_to_date: bool,
) -> io::Result<Dispatched> {
    match msg_type {
        BepMessageType::ClusterConfig => {
            handle_runtime_cluster_config(stream, ctx, folders, payload);
            Ok(Dispatched::Handled)
        }
        BepMessageType::Index | BepMessageType::IndexUpdate => {
            match handle_runtime_index(stream, ctx, folders, payload, count_up_to_date) {
                Ok(RuntimeIndex::Applied) => Ok(Dispatched::IndexApplied),
                Ok(RuntimeIndex::Ignored) => Ok(Dispatched::Handled),
                Ok(RuntimeIndex::ClosedByPeer(reason)) => Ok(Dispatched::Closed(reason)),
                Err(e) => Err(with_context("index/download error", e)),
            }
        }
        BepMessageType::Request => serve_block_request(stream, ctx, payload)
            .map(|_| Dispatched::Handled)
            .map_err(|e| with_context("request handling error", e)),
        BepMessageType::DownloadProgress => {
            let _ = BepDownloadProgress::decode(payload);
            Ok(Dispatched::Handled)
        }
        BepMessageType::Ping => write_bep_message(stream, BepMessageType::Ping, &[])
            .map(|_| Dispatched::Handled)
            .map_err(|e| with_context("ping reply failed", e)),
        BepMessageType::Close => {
            let reason = BepClose::decode(payload)
                .map(|c| c.reason)
                .unwrap_or_default();
            Ok(Dispatched::Closed(reason))
        }
        _ => Ok(Dispatched::Handled),
    }
}

pub fn with_context(stage: &str, e: io::Error) -> io::Error {
    io::Error::new(e.kind(), format!("{stage}: {e}"))
}
