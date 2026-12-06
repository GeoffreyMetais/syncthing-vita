use std::collections::HashMap;
use std::fs;
use std::io;

use crate::bep::{BepFileInfo, BepIndex, BepVersionCounter};
use crate::device_id::DeviceId;
use crate::local_db::{with_folder_db, LocalEntry};
use crate::storage::FsSyncStorage;
use crate::version_vector::{short_device_id, version_ge};

fn valid_remote_by_name(remote: &[BepFileInfo]) -> HashMap<&str, &BepFileInfo> {
    remote
        .iter()
        .filter(|rf| !rf.invalid)
        .map(|rf| (rf.name.as_str(), rf))
        .collect()
}

fn is_local_change(local: &[BepVersionCounter], remote: Option<&&BepFileInfo>) -> bool {
    local.is_empty() || remote.is_none_or(|rf| !version_ge(&rf.versions, local))
}

pub fn mask_local_changes(index: &BepIndex, remote: &[BepFileInfo]) -> BepIndex {
    let remote_by_name = valid_remote_by_name(remote);
    let files = index
        .files
        .iter()
        .map(|f| BepFileInfo {
            invalid: f.invalid || is_local_change(&f.versions, remote_by_name.get(f.name.as_str())),
            ..f.clone()
        })
        .collect();
    BepIndex {
        folder: index.folder.clone(),
        files,
    }
}

impl FsSyncStorage {
    pub fn revert_local_changes(
        &self,
        folder_id: &str,
        own_id: DeviceId,
        remote: &[BepFileInfo],
        on_progress: &mut dyn FnMut(),
    ) -> io::Result<usize> {
        let short_id = short_device_id(own_id);
        let remote_by_name = valid_remote_by_name(remote);
        with_folder_db(&self.db_path(folder_id), folder_id, own_id, |db| {
            self.scan_into_db(folder_id, short_id, db, on_progress)?;
            let mut changed: Vec<LocalEntry> = db
                .entries
                .values()
                .filter(|e| is_local_change(&e.version, remote_by_name.get(e.name.as_str())))
                .cloned()
                .collect();
            changed.sort_by(|a, b| b.name.cmp(&a.name));

            let mut reverted = 0;
            for entry in changed {
                on_progress();
                if remote_by_name.contains_key(entry.name.as_str()) {
                    db.put(LocalEntry {
                        version: Vec::new(),
                        ..entry
                    });
                    reverted += 1;
                    continue;
                }
                if entry.deleted {
                    continue;
                }
                let path = self.resolve_safe_path(folder_id, &entry.name);
                let is_link = fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink());
                let removed = if !is_link && entry.is_dir {
                    fs::remove_dir(&path)
                } else {
                    fs::remove_file(&path)
                };
                if removed.is_ok() || fs::symlink_metadata(&path).is_err() {
                    reverted += 1;
                }
            }
            self.scan_into_db(folder_id, short_id, db, on_progress)?;
            Ok(reverted)
        })
    }
}
