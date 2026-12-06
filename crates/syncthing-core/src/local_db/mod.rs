mod cache;
mod codec;

pub use cache::{flush_folder_db, with_folder_db, with_folder_db_deferred};

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use crate::bep::{BepBlockInfo, BepFileInfo, BepVersionCounter};
use crate::device_id::DeviceId;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocalEntry {
    pub name: String,
    pub is_dir: bool,
    pub deleted: bool,
    pub size: i64,
    pub permissions: u32,
    pub no_permissions: bool,
    pub modified_s: i64,
    pub modified_ns: i32,
    pub modified_by: u64,
    pub disk_mtime: i64,
    pub sequence: i64,
    pub version: Vec<BepVersionCounter>,
    pub blocks: Vec<BepBlockInfo>,
    pub symlink_target: Option<String>,
}

impl LocalEntry {
    pub fn to_file_info(&self) -> BepFileInfo {
        let is_symlink = self.symlink_target.is_some();
        let permissions = if self.permissions != 0 {
            self.permissions
        } else if self.is_dir {
            0o755
        } else {
            0o644
        };
        let modified_by = if self.modified_by != 0 {
            self.modified_by
        } else {
            self.version.last().map_or(0, |v| v.short_device_id)
        };
        BepFileInfo {
            name: self.name.clone(),
            is_dir: self.is_dir,
            size: if self.deleted || self.is_dir || is_symlink {
                0
            } else {
                self.size
            },
            permissions,
            modified_s: self.modified_s,
            modified_ns: self.modified_ns,
            modified_by,
            deleted: self.deleted,
            invalid: false,
            no_permissions: self.no_permissions,
            sequence: self.sequence,
            versions: self.version.clone(),
            blocks: if self.deleted || self.is_dir || is_symlink {
                Vec::new()
            } else {
                self.blocks.clone()
            },
            symlink_target: if self.deleted {
                None
            } else {
                self.symlink_target.clone()
            },
        }
    }

    pub fn content_equals(&self, rf: &BepFileInfo) -> bool {
        if self.deleted || rf.deleted {
            return self.deleted && rf.deleted;
        }
        if self.symlink_target.is_some() || rf.symlink_target.is_some() {
            return self.symlink_target == rf.symlink_target;
        }
        if self.is_dir || rf.is_dir {
            return self.is_dir && rf.is_dir;
        }
        self.size == rf.size
            && self.blocks.len() == rf.blocks.len()
            && self
                .blocks
                .iter()
                .zip(rf.blocks.iter())
                .all(|(a, b)| a.size == b.size && a.hash == b.hash)
    }
}

#[derive(Debug, Clone, Default)]
pub struct FolderDb {
    pub index_id: u64,
    pub max_sequence: i64,
    pub entries: HashMap<String, LocalEntry>,
    dirty: bool,
}

impl FolderDb {
    pub fn new(folder_id: &str, own_id: DeviceId) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let mut h = Sha256::new();
        h.update(b"vita-bep-index-id:");
        h.update(folder_id.as_bytes());
        h.update(own_id.0);
        h.update(nanos.to_le_bytes());
        let d = h.finalize();
        let index_id = u64::from_be_bytes([d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]]) | 1;
        Self {
            index_id,
            max_sequence: 0,
            entries: HashMap::new(),
            dirty: true,
        }
    }

    pub fn put(&mut self, mut entry: LocalEntry) {
        self.max_sequence += 1;
        entry.sequence = self.max_sequence;
        self.entries.insert(entry.name.clone(), entry);
        self.dirty = true;
    }

    pub fn touch_disk_mtime(&mut self, name: &str, disk_mtime: i64) {
        if let Some(e) = self.entries.get_mut(name) {
            if e.disk_mtime != disk_mtime {
                e.disk_mtime = disk_mtime;
                self.dirty = true;
            }
        }
    }

    pub fn sorted_entries(&self) -> Vec<&LocalEntry> {
        let mut v: Vec<&LocalEntry> = self.entries.values().collect();
        v.sort_by_key(|e| e.sequence);
        v
    }
}
