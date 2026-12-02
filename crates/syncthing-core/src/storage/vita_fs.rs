use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub fn with_device_root_slash(path: &Path) -> Option<PathBuf> {
    let s = path.to_str()?;
    let (device, rest) = s.split_once(':')?;
    let valid_device = !device.is_empty()
        && !device.contains('/')
        && device.chars().all(|c| c.is_ascii_alphanumeric());
    if !valid_device || rest.is_empty() || rest.starts_with('/') {
        return None;
    }
    Some(PathBuf::from(format!("{}:/{}", device, rest)))
}

pub(crate) fn accessible_root(path: PathBuf) -> PathBuf {
    if fs::read_dir(&path).is_ok() {
        return path;
    }
    match with_device_root_slash(&path) {
        Some(alt) if fs::read_dir(&alt).is_ok() => alt,
        _ => path,
    }
}

pub(crate) fn ensure_dir_exists(dir: &Path) -> io::Result<()> {
    match fs::create_dir_all(dir) {
        Ok(()) => Ok(()),
        Err(_) if fs::read_dir(dir).is_ok() => Ok(()),
        Err(e) => Err(io::Error::new(
            e.kind(),
            format!("mkdir {}: {e}", dir.display()),
        )),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DiskEntryKind {
    Dir,
    File,
    Symlink(String),
    Unreadable,
}

#[derive(Debug)]
pub(crate) struct DiskEntry {
    pub rel: String,
    pub kind: DiskEntryKind,
}

#[derive(Debug, Default)]
pub(crate) struct DiskListing {
    pub entries: Vec<DiskEntry>,
    pub download_backups: Vec<PathBuf>,
}

#[allow(dead_code)]
pub(crate) fn collect_files_recursive(
    base: &Path,
    prefix: &str,
    out: &mut DiskListing,
) -> io::Result<()> {
    collect_files_recursive_with_symlinks(base, prefix, false, out)
}

pub(crate) fn collect_files_recursive_with_symlinks(
    base: &Path,
    prefix: &str,
    sync_symlinks: bool,
    out: &mut DiskListing,
) -> io::Result<()> {
    for entry_res in fs::read_dir(base)? {
        let entry = entry_res?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if super::names::is_internal_name(&name) {
            if super::download::is_download_backup_name(&name) {
                out.download_backups.push(entry.path());
            }
            continue;
        }
        let rel = if prefix.is_empty() {
            name
        } else {
            format!("{}/{}", prefix, name)
        };
        let path = entry.path();
        if sync_symlinks {
            if let Ok(sym_meta) = fs::symlink_metadata(&path) {
                if sym_meta.file_type().is_symlink() {
                    if let Ok(target) = read_link_target(&path) {
                        out.entries.push(DiskEntry {
                            rel,
                            kind: DiskEntryKind::Symlink(target),
                        });
                    } else {
                        out.entries.push(DiskEntry {
                            rel,
                            kind: DiskEntryKind::Unreadable,
                        });
                    }
                    continue;
                }
            }
        }
        let file_type = match entry.file_type() {
            Ok(ft) if ft.is_dir() || ft.is_file() => Ok(ft),
            _ => fs::metadata(&path).map(|m| m.file_type()),
        };
        match file_type {
            Ok(ft) if ft.is_dir() => {
                out.entries.push(DiskEntry {
                    rel: rel.clone(),
                    kind: DiskEntryKind::Dir,
                });
                collect_files_recursive_with_symlinks(&path, &rel, sync_symlinks, out)?;
            }
            Ok(ft) if ft.is_file() => out.entries.push(DiskEntry {
                rel,
                kind: DiskEntryKind::File,
            }),
            Ok(_) => {}
            Err(_) => out.entries.push(DiskEntry {
                rel,
                kind: DiskEntryKind::Unreadable,
            }),
        }
    }
    Ok(())
}

#[cfg(not(target_env = "newlib"))]
fn read_link_target(path: &Path) -> io::Result<String> {
    fs::read_link(path).map(|t| t.to_string_lossy().into_owned())
}

#[cfg(target_env = "newlib")]
fn read_link_target(_path: &Path) -> io::Result<String> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "symbolic links are not supported on this platform",
    ))
}
