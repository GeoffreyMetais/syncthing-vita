use std::io;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use super::context::SessionContext;
use super::dispatch::{dispatch_primary_message, next_primary_message, with_context, Dispatched};
use super::download::{download_folder, DownloadOutcome};
use super::folders::FolderSyncState;
use super::index_exchange::{build_initial_local_indexes, publish_initial_indexes};
use super::secondary::{
    attach_inbound_secondaries, poll_all_secondaries, wait_for_promotion, SecondaryBepConn,
};
use crate::tls::BepTlsStream;

const DRAIN_BEFORE_PERSISTENT: Duration = Duration::from_millis(1000);
const DRAIN_SINGLE_CYCLE: Duration = Duration::from_secs(4);
const DRAIN_POLL: Duration = Duration::from_millis(120);

pub enum InitialSync {
    Completed,
    ClosedByPeer(String),
}

pub fn run_initial_sync(
    stream: &mut BepTlsStream,
    ctx: &mut SessionContext<'_>,
    folders: &mut FolderSyncState,
    secondaries: &mut Vec<SecondaryBepConn>,
    secondaries_opened_at: Instant,
    inbound_sec_rx: Option<&Receiver<BepTlsStream>>,
    persistent: bool,
) -> io::Result<InitialSync> {
    if let Some(reason) = initial_download(stream, ctx, folders)? {
        return Ok(InitialSync::ClosedByPeer(reason));
    }

    build_initial_local_indexes(stream, ctx, folders);
    wait_for_promotion(secondaries, secondaries_opened_at, ctx);
    attach_inbound_secondaries(inbound_sec_rx, secondaries);
    publish_initial_indexes(stream, ctx, folders)?;

    let drain_window = if persistent {
        DRAIN_BEFORE_PERSISTENT
    } else {
        DRAIN_SINGLE_CYCLE
    };
    let drain_start = Instant::now();
    while drain_start.elapsed() < drain_window {
        attach_inbound_secondaries(inbound_sec_rx, secondaries);
        match next_primary_message(stream, ctx, DRAIN_POLL) {
            Ok(None) => {}
            Ok(Some((msg_type, payload))) => {
                match dispatch_primary_message(stream, ctx, folders, msg_type, &payload, true)? {
                    Dispatched::Closed(reason) => return Ok(InitialSync::ClosedByPeer(reason)),
                    Dispatched::Handled | Dispatched::IndexApplied => {}
                }
            }
            Err(_) => break,
        }
        poll_all_secondaries(secondaries, ctx);
    }
    attach_inbound_secondaries(inbound_sec_rx, secondaries);

    ctx.emit_cycle_completed(1 + secondaries.len());
    Ok(InitialSync::Completed)
}

fn initial_download(
    stream: &mut BepTlsStream,
    ctx: &mut SessionContext<'_>,
    folders: &FolderSyncState,
) -> io::Result<Option<String>> {
    for (folder_id, files) in folders.remote_folders() {
        if ctx.storage.is_folder_paused(folder_id) {
            continue;
        }
        if let DownloadOutcome::ClosedByPeer(reason) =
            download_folder(stream, ctx, folder_id, files, true)
                .map_err(|e| with_context(&format!("Initial download ({folder_id})"), e))?
        {
            return Ok(Some(reason));
        }
    }
    Ok(None)
}
