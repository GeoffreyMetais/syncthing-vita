pub mod atomic;
pub mod blocks;
pub mod download;
pub mod encrypted;
pub mod names;
pub mod versioning;
pub mod vita_fs;
pub mod weak_hash;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::bep::{BepFolder, FolderType};
use crate::device_id::DeviceId;
use versioning::FileVersioning;
use vita_fs::accessible_root;

#[derive(Debug, Clone)]
pub struct FsSyncStorage {
    default_root_dir: PathBuf,
    custom_folder_paths: HashMap<String, PathBuf>,
    paused_folders: HashSet<String>,
    folder_types: HashMap<String, FolderType>,
    folder_versionings: HashMap<String, FileVersioning>,
    folder_devices: HashMap<String, Vec<DeviceId>>,
    folder_labels: HashMap<String, String>,
    local_folders: Vec<BepFolder>,
    known_devices: Vec<DeviceId>,
    introducer_peers: Vec<DeviceId>,
    sync_symlinks: bool,
    ignore_permissions: bool,
}

impl FsSyncStorage {
    pub fn new<P: Into<PathBuf>>(default_root_dir: P) -> Self {
        Self {
            default_root_dir: default_root_dir.into(),
            custom_folder_paths: HashMap::new(),
            paused_folders: HashSet::new(),
            folder_types: HashMap::new(),
            folder_versionings: HashMap::new(),
            folder_devices: HashMap::new(),
            folder_labels: HashMap::new(),
            local_folders: Vec::new(),
            known_devices: Vec::new(),
            introducer_peers: Vec::new(),
            sync_symlinks: false,
            ignore_permissions: true,
        }
    }

    pub fn add_known_device(&mut self, device: DeviceId) {
        if !self.known_devices.iter().any(|d| d.matches_peer(&device)) {
            self.known_devices.push(device);
        }
    }

    pub fn set_device_introducer(&mut self, device: DeviceId, introducer: bool) {
        self.add_known_device(device);
        if introducer {
            if !self
                .introducer_peers
                .iter()
                .any(|d| d.matches_peer(&device))
            {
                self.introducer_peers.push(device);
            }
        } else {
            self.introducer_peers.retain(|d| !d.matches_peer(&device));
        }
    }

    pub fn is_device_introducer(&self, device: &DeviceId) -> bool {
        self.introducer_peers.iter().any(|d| d.matches_peer(device))
    }

    pub fn is_known_device(&self, device: &DeviceId) -> bool {
        self.known_devices.iter().any(|d| d.matches_peer(device))
            || self
                .folder_devices
                .values()
                .any(|devs| devs.iter().any(|d| d.matches_peer(device)))
    }

    pub fn set_sync_symlinks(&mut self, enabled: bool) {
        self.sync_symlinks = enabled;
    }

    pub fn sync_symlinks(&self) -> bool {
        self.sync_symlinks
    }

    pub fn set_ignore_permissions(&mut self, ignore: bool) {
        self.ignore_permissions = ignore;
    }

    pub fn ignore_permissions(&self) -> bool {
        self.ignore_permissions
    }

    pub fn add_local_folder(&mut self, folder: BepFolder) {
        if let Some(existing) = self.local_folders.iter_mut().find(|f| f.id == folder.id) {
            *existing = folder;
        } else {
            self.local_folders.push(folder);
        }
    }

    pub fn local_folders(&self) -> &[BepFolder] {
        &self.local_folders
    }

    pub fn root_dir(&self) -> &Path {
        &self.default_root_dir
    }

    pub fn set_folder_path<P: Into<PathBuf>>(&mut self, folder_id: &str, target_path: P) {
        self.custom_folder_paths
            .insert(folder_id.to_owned(), accessible_root(target_path.into()));
    }

    pub fn folder_root(&self, folder_id: &str) -> PathBuf {
        if let Some(custom) = self.custom_folder_paths.get(folder_id) {
            return custom.clone();
        }
        let clean_folder: String = folder_id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        self.default_root_dir.join(clean_folder)
    }

    pub fn set_folder_paused(&mut self, folder_id: &str, paused: bool) {
        if paused {
            self.paused_folders.insert(folder_id.to_owned());
        } else {
            self.paused_folders.remove(folder_id);
        }
    }

    pub fn is_folder_paused(&self, folder_id: &str) -> bool {
        self.paused_folders.contains(folder_id)
    }

    pub fn set_folder_type(&mut self, folder_id: &str, folder_type: FolderType) {
        if folder_type == FolderType::SendReceive {
            self.folder_types.remove(folder_id);
        } else {
            self.folder_types.insert(folder_id.to_owned(), folder_type);
        }
    }

    pub fn folder_type(&self, folder_id: &str) -> FolderType {
        self.folder_types
            .get(folder_id)
            .copied()
            .unwrap_or_default()
    }

    pub fn is_folder_receive_only(&self, folder_id: &str) -> bool {
        self.folder_type(folder_id) == FolderType::ReceiveOnly
    }

    pub fn is_folder_receive_encrypted(&self, folder_id: &str) -> bool {
        self.folder_type(folder_id) == FolderType::ReceiveEncrypted
    }

    pub fn is_folder_send_only(&self, folder_id: &str) -> bool {
        self.folder_type(folder_id) == FolderType::SendOnly
    }

    pub fn set_folder_versioning(&mut self, folder_id: &str, versioning: FileVersioning) {
        if versioning == FileVersioning::None {
            self.folder_versionings.remove(folder_id);
        } else {
            self.folder_versionings
                .insert(folder_id.to_owned(), versioning);
        }
    }

    pub fn folder_versioning(&self, folder_id: &str) -> FileVersioning {
        self.folder_versionings
            .get(folder_id)
            .copied()
            .unwrap_or_default()
    }

    pub fn set_folder_devices(&mut self, folder_id: &str, devices: Vec<DeviceId>) {
        self.folder_devices.insert(folder_id.to_owned(), devices);
    }

    pub fn set_folder_label(&mut self, folder_id: &str, label: &str) {
        if label.is_empty() {
            self.folder_labels.remove(folder_id);
        } else {
            self.folder_labels
                .insert(folder_id.to_owned(), label.to_owned());
        }
    }

    pub fn configured_folders_for_peer(&self, peer: &DeviceId) -> Vec<BepFolder> {
        let mut folders: Vec<BepFolder> = self
            .local_folders
            .iter()
            .filter(|lf| lf.device_ids.iter().any(|id| id.matches_peer(peer)))
            .cloned()
            .collect();
        let mut extra: Vec<(&String, &Vec<DeviceId>)> = self
            .folder_devices
            .iter()
            .filter(|(folder_id, devices)| {
                devices.iter().any(|id| id.matches_peer(peer))
                    && !folders.iter().any(|f| &f.id == *folder_id)
            })
            .collect();
        extra.sort_by(|(a, _), (b, _)| a.cmp(b));
        for (folder_id, devices) in extra {
            let label = self
                .folder_labels
                .get(folder_id)
                .filter(|l| !l.is_empty())
                .cloned()
                .unwrap_or_else(|| folder_id.clone());
            folders.push(BepFolder {
                id: folder_id.clone(),
                label,
                folder_type: self.folder_type(folder_id),
                device_ids: devices.clone(),
                ..Default::default()
            });
        }
        folders
    }

    pub fn is_folder_shared_with(&self, folder_id: &str, peer: &DeviceId) -> bool {
        self.folder_devices
            .get(folder_id)
            .is_some_and(|devices| devices.iter().any(|id| id.matches_peer(peer)))
    }

    pub fn resolve_safe_path(&self, folder_id: &str, rel_path: &str) -> PathBuf {
        let mut path = self.folder_root(folder_id);
        for comp in rel_path.split(['/', '\\']) {
            if !comp.is_empty() && comp != "." && comp != ".." {
                path.push(comp);
            }
        }
        path
    }

    pub fn db_path(&self, folder_id: &str) -> PathBuf {
        let root = self.folder_root(folder_id);
        let digest = Sha256::digest(root.to_string_lossy().as_bytes());
        let clean_folder: String = folder_id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        self.default_root_dir.join(format!(
            ".syncthing_db_{}_{:02x}{:02x}{:02x}{:02x}.txt",
            clean_folder, digest[0], digest[1], digest[2], digest[3]
        ))
    }
}
