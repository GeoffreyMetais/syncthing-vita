use std::io;

use super::context::SessionContext;
use super::folders::FolderSyncState;
use super::index_exchange::publish_index;
use crate::bep::BepFileInfo;
use crate::tls::BepTlsStream;

pub(crate) enum RequestStep {
    Skipped,
    Done(usize),
    Closed(String),
}

pub(crate) enum RequestsOutcome {
    Idle,
    Done,
    ClosedByPeer(String),
}

pub(crate) fn handle_requests(
    stream: &mut BepTlsStream,
    ctx: &mut SessionContext<'_>,
    folders: &mut FolderSyncState,
    requested: &[String],
    mut step: impl FnMut(
        &mut BepTlsStream,
        &mut SessionContext<'_>,
        &str,
        &[BepFileInfo],
    ) -> io::Result<RequestStep>,
    emit: impl Fn(&mut SessionContext<'_>, &str, usize),
) -> io::Result<RequestsOutcome> {
    for folder_id in requested {
        let remote = folders.remote_files(folder_id).to_vec();
        match step(stream, ctx, folder_id, &remote)? {
            RequestStep::Skipped => continue,
            RequestStep::Closed(reason) => return Ok(RequestsOutcome::ClosedByPeer(reason)),
            RequestStep::Done(count) => {
                let own_id = ctx.own_id();
                let (index, _) = ctx.storage.local_index_snapshot(folder_id, own_id, &remote);
                publish_index(stream, ctx, folders, &index)?;
                folders.upsert_local_index(index);
                emit(ctx, folder_id, count);
            }
        }
    }
    Ok(if requested.is_empty() {
        RequestsOutcome::Idle
    } else {
        RequestsOutcome::Done
    })
}
