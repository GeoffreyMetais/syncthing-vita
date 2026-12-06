use std::io;

use super::context::SessionContext;
use super::control::SyncControl;
use super::events::SyncEvent;
use super::folder_requests::{handle_requests, RequestStep, RequestsOutcome};
use super::folders::FolderSyncState;
use super::keepalive::send_keepalive_if_due;
use crate::tls::BepTlsStream;

pub fn handle_override_requests(
    stream: &mut BepTlsStream,
    ctx: &mut SessionContext<'_>,
    folders: &mut FolderSyncState,
    control: &SyncControl,
) -> io::Result<bool> {
    let storage = ctx.storage;
    let requested = control.take_override_requests(|folder_id| {
        folders.is_shared_folder(folder_id)
            && storage.is_folder_send_only(folder_id)
            && !storage.is_folder_paused(folder_id)
    });
    let outcome = handle_requests(
        stream,
        ctx,
        folders,
        &requested,
        |stream, ctx, folder_id, remote| {
            let own_id = ctx.own_id();
            match storage.override_remote_changes(folder_id, own_id, remote, &mut || {
                send_keepalive_if_due(stream, ctx)
            }) {
                Ok(overridden) => Ok(RequestStep::Done(overridden)),
                Err(e) => {
                    ctx.emit(SyncEvent::FolderUnavailable {
                        folder: folder_id.to_owned(),
                        error: e.to_string(),
                    });
                    Ok(RequestStep::Skipped)
                }
            }
        },
        |ctx, folder_id, overridden| {
            ctx.emit(SyncEvent::RemoteChangesOverridden {
                folder: folder_id.to_owned(),
                overridden,
            });
        },
    )?;
    Ok(!matches!(outcome, RequestsOutcome::Idle))
}
