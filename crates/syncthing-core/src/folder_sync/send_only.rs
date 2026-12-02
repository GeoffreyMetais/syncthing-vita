use std::collections::HashMap;
use std::io;

use super::ignore::IgnoreMatcher;
use crate::bep::BepFileInfo;
use crate::device_id::DeviceId;
use crate::local_db::{with_folder_db, LocalEntry};
use crate::storage::names::is_syncable_name;
use crate::storage::FsSyncStorage;
use crate::version_vector::{short_device_id, version_bump, version_ge, version_merge};

impl FsSyncStorage {
    pub fn override_remote_changes(
        &self,
        folder_id: &str,
        own_id: DeviceId,
        remote: &[BepFileInfo],
        on_progress: &mut dyn FnMut(),
    ) -> io::Result<usize> {
        let short_id = short_device_id(own_id);
        let root = self.folder_root(folder_id);
        let ignore = IgnoreMatcher::load(&root);
        let remote_by_name: HashMap<&str, &BepFileInfo> = remote
            .iter()
            .filter(|rf| !rf.invalid && !rf.versions.is_empty() && is_syncable_name(&rf.name))
            .filter(|rf| !ignore.is_ignored(&rf.name))
            .map(|rf| (rf.name.as_str(), rf))
            .collect();

        with_folder_db(&self.db_path(folder_id), folder_id, own_id, |db| {
            self.scan_into_db(folder_id, short_id, db, on_progress)?;
            let mut overridden = 0;

            let mut names: Vec<&str> = remote_by_name.keys().copied().collect();
            names.sort_unstable();
            for name in names {
                on_progress();
                let rf = remote_by_name[name];
                match db.entries.get(name).cloned() {
                    Some(local) => {
                        if version_ge(&local.version, &rf.versions) {
                            continue;
                        }
                        if local.deleted && rf.deleted {
                            db.put(LocalEntry {
                                version: version_merge(&local.version, &rf.versions),
                                ..local
                            });
                            continue;
                        }
                        let merged = version_merge(&local.version, &rf.versions);
                        let bumped = version_bump(&merged, short_id);
                        db.put(LocalEntry {
                            version: bumped,
                            ..local
                        });
                        overridden += 1;
                    }
                    None => {
                        if rf.deleted {
                            continue;
                        }
                        let bumped = version_bump(&rf.versions, short_id);
                        db.put(LocalEntry {
                            name: rf.name.clone(),
                            is_dir: rf.is_dir,
                            deleted: true,
                            size: 0,
                            permissions: 0,
                            no_permissions: self.ignore_permissions(),
                            modified_s: rf.modified_s,
                            modified_ns: rf.modified_ns,
                            modified_by: short_id,
                            disk_mtime: 0,
                            sequence: 0,
                            version: bumped,
                            blocks: Vec::new(),
                            symlink_target: None,
                        });
                        overridden += 1;
                    }
                }
            }
            Ok(overridden)
        })
    }
}
