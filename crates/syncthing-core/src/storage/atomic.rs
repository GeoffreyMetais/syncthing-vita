use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

pub fn write_file_synced(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let _ = fs::remove_file(path);
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    let _ = file.sync_all();
    Ok(())
}

pub fn replace_file(tmp: &Path, dest: &Path, backup: &Path) -> io::Result<()> {
    let Err(direct_err) = fs::rename(tmp, dest) else {
        return Ok(());
    };
    let _ = fs::remove_file(backup);
    if fs::rename(dest, backup).is_err() {
        return Err(direct_err);
    }
    match fs::rename(tmp, dest) {
        Ok(()) => {
            let _ = fs::remove_file(backup);
            Ok(())
        }
        Err(e) => {
            let _ = fs::rename(backup, dest);
            Err(e)
        }
    }
}

pub fn recover_replaced_file(dest: &Path, backup: &Path) -> bool {
    if File::open(dest).is_ok() {
        let _ = fs::remove_file(backup);
        return false;
    }
    fs::rename(backup, dest).is_ok()
}
