use std::collections::HashSet;
use std::fs;
use std::io;

use super::ignore::IgnoreMatcher;
use super::{mtime_parts, posix_permissions};
use crate::bep::{BepFileInfo, BepIndex, FolderIndexState, FolderType};
use crate::device_id::DeviceId;
use crate::local_db::{with_folder_db, FolderDb, LocalEntry};
use crate::storage::blocks::hash_file_blocks;
use crate::storage::download::recover_interrupted_commits;
use crate::storage::vita_fs::{
    collect_files_recursive_with_symlinks, ensure_dir_exists, DiskEntryKind, DiskListing,
};
use crate::storage::FsSyncStorage;
use crate::version_vector::{short_device_id, version_bump, version_ge, version_merge};

impl FsSyncStorage {
    pub(super) fn scan_into_db(
        &self,
        folder_id: &str,
        short_id: u64,
        db: &mut FolderDb,
        on_progress: &mut dyn FnMut(),
    ) -> io::Result<()> {
        let root = self.folder_root(folder_id);
        ensure_dir_exists(&root)?;
        let ignore = IgnoreMatcher::load(&root);
        let sync_symlinks = self.sync_symlinks();
        let ignore_permissions = self.ignore_permissions();
        let mut listing = DiskListing::default();
        collect_files_recursive_with_symlinks(&root, "", sync_symlinks, &mut listing)?;
        if recover_interrupted_commits(&listing.download_backups) {
            listing = DiskListing::default();
            collect_files_recursive_with_symlinks(&root, "", sync_symlinks, &mut listing)?;
        }
        listing.entries.sort_by(|a, b| a.rel.cmp(&b.rel));

        let mut seen = HashSet::new();
        let mut unreadable: Vec<String> = Vec::new();
        for entry in listing.entries {
            on_progress();
            let name = entry.rel;
            if ignore.is_ignored(&name) {
                continue;
            }
            if entry.kind == DiskEntryKind::Unreadable {
                unreadable.push(name);
                continue;
            }
            if let DiskEntryKind::Symlink(target) = entry.kind {
                let Ok(meta) = fs::symlink_metadata(root.join(&name)) else {
                    unreadable.push(name);
                    continue;
                };
                let (mtime, mtime_ns) = mtime_parts(&meta);
                let permissions = if ignore_permissions {
                    0o777
                } else {
                    posix_permissions(&meta)
                };
                seen.insert(name.clone());
                let unchanged = db.entries.get(&name).is_some_and(|e| {
                    !e.deleted
                        && e.symlink_target.as_deref() == Some(target.as_str())
                        && (ignore_permissions || e.permissions == permissions)
                });
                if unchanged {
                    continue;
                }
                let prev_version = db
                    .entries
                    .get(&name)
                    .map(|e| e.version.clone())
                    .unwrap_or_default();
                db.put(LocalEntry {
                    name,
                    is_dir: false,
                    deleted: false,
                    size: 0,
                    permissions,
                    no_permissions: ignore_permissions,
                    modified_s: mtime,
                    modified_ns: mtime_ns,
                    modified_by: short_id,
                    disk_mtime: mtime,
                    sequence: 0,
                    version: version_bump(&prev_version, short_id),
                    blocks: Vec::new(),
                    symlink_target: Some(target),
                });
                continue;
            }
            let is_dir = entry.kind == DiskEntryKind::Dir;
            let Ok(meta) = fs::metadata(root.join(&name)) else {
                unreadable.push(name);
                continue;
            };
            let (mtime, mtime_ns) = mtime_parts(&meta);
            let size = if is_dir { 0 } else { meta.len() as i64 };
            let permissions = if ignore_permissions {
                if is_dir {
                    0o755
                } else {
                    0o644
                }
            } else {
                posix_permissions(&meta)
            };
            seen.insert(name.clone());

            let unchanged = db.entries.get(&name).is_some_and(|e| {
                !e.deleted
                    && e.symlink_target.is_none()
                    && e.is_dir == is_dir
                    && (ignore_permissions || e.permissions == permissions)
                    && (is_dir || (e.size == size && e.disk_mtime == mtime))
            });
            if unchanged {
                continue;
            }
            let prev = db.entries.get(&name).cloned();
            let prev_version = prev.as_ref().map(|e| e.version.clone()).unwrap_or_default();

            if is_dir {
                db.put(LocalEntry {
                    name,
                    is_dir: true,
                    deleted: false,
                    size: 0,
                    permissions,
                    no_permissions: ignore_permissions,
                    modified_s: mtime,
                    modified_ns: mtime_ns,
                    modified_by: short_id,
                    disk_mtime: mtime,
                    sequence: 0,
                    version: version_bump(&prev_version, short_id),
                    blocks: Vec::new(),
                    symlink_target: None,
                });
                continue;
            }

            let Ok(blocks) = hash_file_blocks(&root.join(&name), on_progress) else {
                continue;
            };
            if let Some(e) = &prev {
                let same_content = !e.deleted
                    && e.symlink_target.is_none()
                    && !e.is_dir
                    && e.size == size
                    && e.blocks.len() == blocks.len()
                    && e.blocks.iter().zip(&blocks).all(|(a, b)| a.hash == b.hash)
                    && (ignore_permissions || e.permissions == permissions);
                if same_content {
                    db.touch_disk_mtime(&name, mtime);
                    continue;
                }
            }
            db.put(LocalEntry {
                name,
                is_dir: false,
                deleted: false,
                size,
                permissions,
                no_permissions: ignore_permissions,
                modified_s: mtime,
                modified_ns: mtime_ns,
                modified_by: short_id,
                disk_mtime: mtime,
                sequence: 0,
                version: version_bump(&prev_version, short_id),
                blocks,
                symlink_target: None,
            });
        }

        let live_known = db.entries.values().any(|e| !e.deleted);
        if seen.is_empty() && live_known {
            return Ok(());
        }
        let gone: Vec<LocalEntry> = db
            .entries
            .values()
            .filter(|e| !e.deleted && !seen.contains(&e.name))
            .filter(|e| !is_under_any(&e.name, &unreadable))
            .cloned()
            .collect();
        for e in gone {
            db.put(LocalEntry {
                deleted: true,
                size: 0,
                modified_by: short_id,
                blocks: Vec::new(),
                symlink_target: None,
                version: version_bump(&e.version, short_id),
                ..e
            });
        }
        Ok(())
    }

    fn merge_equal_remote_versions(db: &mut FolderDb, remote: &[BepFileInfo]) {
        for rf in remote {
            if rf.invalid || rf.versions.is_empty() {
                continue;
            }
            if let Some(e) = db.entries.get(&rf.name).cloned() {
                if !version_ge(&e.version, &rf.versions) && e.content_equals(rf) {
                    db.put(LocalEntry {
                        version: version_merge(&e.version, &rf.versions),
                        ..e
                    });
                }
            }
        }
    }

    fn index_from_db(folder_id: &str, db: &FolderDb) -> (BepIndex, FolderIndexState) {
        let files = db
            .sorted_entries()
            .iter()
            .map(|e| e.to_file_info())
            .collect();
        (
            BepIndex {
                folder: folder_id.to_owned(),
                files,
            },
            FolderIndexState {
                index_id: db.index_id,
                max_sequence: db.max_sequence,
                paused: false,
                folder_type: FolderType::SendReceive,
            },
        )
    }

    pub fn folder_index_state(&self, folder_id: &str, own_id: DeviceId) -> FolderIndexState {
        let folder_type = self.folder_type(folder_id);
        if self.is_folder_paused(folder_id) {
            return FolderIndexState {
                index_id: 0,
                max_sequence: 0,
                paused: true,
                folder_type,
            };
        }
        with_folder_db(&self.db_path(folder_id), folder_id, own_id, |db| {
            FolderIndexState {
                index_id: db.index_id,
                max_sequence: db.max_sequence,
                paused: false,
                folder_type,
            }
        })
    }

    pub fn build_local_index(
        &self,
        folder_id: &str,
        own_id: DeviceId,
        remote_files: &[BepFileInfo],
    ) -> io::Result<(BepIndex, FolderIndexState)> {
        self.build_local_index_with_progress(folder_id, own_id, remote_files, &mut || {})
    }

    pub fn build_local_index_with_progress(
        &self,
        folder_id: &str,
        own_id: DeviceId,
        remote_files: &[BepFileInfo],
        on_progress: &mut dyn FnMut(),
    ) -> io::Result<(BepIndex, FolderIndexState)> {
        let short_id = short_device_id(own_id);
        with_folder_db(&self.db_path(folder_id), folder_id, own_id, |db| {
            self.scan_into_db(folder_id, short_id, db, on_progress)?;
            Self::merge_equal_remote_versions(db, remote_files);
            Ok(Self::index_from_db(folder_id, db))
        })
    }

    pub fn local_index_snapshot(
        &self,
        folder_id: &str,
        own_id: DeviceId,
        remote_files: &[BepFileInfo],
    ) -> (BepIndex, FolderIndexState) {
        with_folder_db(&self.db_path(folder_id), folder_id, own_id, |db| {
            Self::merge_equal_remote_versions(db, remote_files);
            Self::index_from_db(folder_id, db)
        })
    }
}

fn is_under_any(name: &str, parents: &[String]) -> bool {
    parents.iter().any(|p| {
        name == p
            || name
                .strip_prefix(p.as_str())
                .is_some_and(|rest| rest.starts_with('/'))
    })
}
