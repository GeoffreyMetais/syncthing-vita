use std::collections::{HashMap, HashSet};

use crate::bep::{BepFileInfo, BepFolder, BepIndex, BepMessageType};

pub const INDEX_BATCH_FILES: usize = 1000;

#[derive(Debug, Default)]
pub struct RemoteFiles {
    files: Vec<BepFileInfo>,
    positions: HashMap<String, usize>,
}

impl RemoteFiles {
    fn merge(&mut self, incoming: &[BepFileInfo]) {
        for file in incoming {
            match self.positions.get(&file.name) {
                Some(&pos) => self.files[pos] = file.clone(),
                None => {
                    self.positions.insert(file.name.clone(), self.files.len());
                    self.files.push(file.clone());
                }
            }
        }
    }

    pub fn files(&self) -> &[BepFileInfo] {
        &self.files
    }
}

#[derive(Debug, Default)]
pub struct FolderSyncState {
    pub shared_folders: Vec<BepFolder>,
    pub peer_folder_ids: Vec<String>,
    remote_files_by_folder: HashMap<String, RemoteFiles>,
    pub local_indexes: Vec<BepIndex>,
    published_seq: HashMap<String, i64>,
    published_invalid: HashMap<String, HashSet<String>>,
}

impl FolderSyncState {
    pub fn merge_remote_index(&mut self, folder: &str, incoming: &[BepFileInfo]) {
        self.remote_files_by_folder
            .entry(folder.to_owned())
            .or_default()
            .merge(incoming);
    }

    pub fn remote_files(&self, folder: &str) -> &[BepFileInfo] {
        self.remote_files_by_folder
            .get(folder)
            .map(|r| r.files())
            .unwrap_or(&[])
    }

    pub fn remote_folders(&self) -> impl Iterator<Item = (&str, &[BepFileInfo])> {
        self.remote_files_by_folder
            .iter()
            .map(|(id, remote)| (id.as_str(), remote.files()))
    }

    pub fn is_shared_folder(&self, folder: &str) -> bool {
        self.shared_folders.iter().any(|f| f.id == folder)
    }

    pub fn is_peer_folder(&self, folder: &str) -> bool {
        self.peer_folder_ids.iter().any(|id| id == folder)
    }

    pub fn upsert_local_index(&mut self, index: BepIndex) {
        if let Some(slot) = self
            .local_indexes
            .iter_mut()
            .find(|li| li.folder == index.folder)
        {
            *slot = index;
        } else {
            self.local_indexes.push(index);
        }
    }

    pub fn local_index(&self, folder: &str) -> Option<&BepIndex> {
        self.local_indexes.iter().find(|idx| idx.folder == folder)
    }

    pub fn take_unpublished(&mut self, index: &BepIndex) -> Vec<(BepMessageType, BepIndex)> {
        let already_sent = self.published_seq.get(&index.folder).copied();
        let sent_invalid = self
            .published_invalid
            .entry(index.folder.clone())
            .or_default();
        let pending: Vec<&BepFileInfo> = index
            .files
            .iter()
            .filter(|f| {
                already_sent.is_none_or(|seq| f.sequence > seq)
                    || f.invalid != sent_invalid.contains(&f.name)
            })
            .collect();
        for f in &pending {
            if f.invalid {
                sent_invalid.insert(f.name.clone());
            } else {
                sent_invalid.remove(&f.name);
            }
        }
        let newest = index
            .files
            .iter()
            .map(|f| f.sequence)
            .max()
            .unwrap_or(0)
            .max(already_sent.unwrap_or(0));
        self.published_seq.insert(index.folder.clone(), newest);

        let batch = |files: &[&BepFileInfo]| BepIndex {
            folder: index.folder.clone(),
            files: files.iter().map(|f| (*f).clone()).collect(),
        };
        let mut messages = Vec::new();
        if already_sent.is_none() && pending.is_empty() {
            messages.push((BepMessageType::Index, batch(&[])));
        }
        for chunk in pending.chunks(INDEX_BATCH_FILES) {
            let msg_type = if already_sent.is_none() && messages.is_empty() {
                BepMessageType::Index
            } else {
                BepMessageType::IndexUpdate
            };
            messages.push((msg_type, batch(chunk)));
        }
        messages
    }
}

pub fn published_file_count(index: &BepIndex) -> usize {
    index
        .files
        .iter()
        .filter(|f| !f.is_dir && !f.is_symlink() && !f.deleted)
        .count()
}
