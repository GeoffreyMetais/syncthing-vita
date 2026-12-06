use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

use sha2::{Digest, Sha256};

use super::FsSyncStorage;
use crate::bep::{
    BepBlockInfo, BepFileInfo, BEP_BLOCK_HASH_LEN, BEP_BLOCK_SIZE, BEP_MAX_BLOCK_SIZE,
};

impl FsSyncStorage {
    pub fn find_outdated_blocks(
        &self,
        folder_id: &str,
        remote_file: &BepFileInfo,
    ) -> io::Result<Vec<BepBlockInfo>> {
        let full_path = self.resolve_safe_path(folder_id, &remote_file.name);
        let file_size = remote_file.size;
        let invalid = |b: &&BepBlockInfo| {
            b.hash.len() != BEP_BLOCK_HASH_LEN
                || b.size < 0
                || b.size as usize > BEP_MAX_BLOCK_SIZE
                || b.offset < 0
                || b.offset
                    .checked_add(i64::from(b.size))
                    .is_none_or(|end| end > file_size)
        };
        if let Some(bad) = remote_file.blocks.iter().find(invalid) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "invalid block (offset {}, size {}, {}-byte hash) announced for {}",
                    bad.offset,
                    bad.size,
                    bad.hash.len(),
                    remote_file.name
                ),
            ));
        }
        let covered: i64 = remote_file.blocks.iter().map(|b| i64::from(b.size)).sum();
        if covered != file_size {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "{} announced with {} bytes but blocks covering {}",
                    remote_file.name, file_size, covered
                ),
            ));
        }
        if fs::metadata(&full_path).is_err() {
            return Ok(remote_file.blocks.clone());
        }

        let mut file = match File::open(&full_path) {
            Ok(f) => f,
            Err(_) => return Ok(remote_file.blocks.clone()),
        };

        let mut outdated = Vec::new();
        let mut buf = vec![0u8; BEP_BLOCK_SIZE];

        for block in &remote_file.blocks {
            let bsize = block.size.max(0) as usize;
            if bsize > buf.len() {
                buf.resize(bsize, 0);
            }

            if file
                .seek(SeekFrom::Start(block.offset.max(0) as u64))
                .is_err()
            {
                outdated.push(block.clone());
                continue;
            }

            match file.read_exact(&mut buf[..bsize]) {
                Ok(()) => {
                    let actual_hash = Sha256::digest(&buf[..bsize]);
                    if actual_hash.as_slice() != block.hash.as_slice() {
                        outdated.push(block.clone());
                    }
                }
                Err(_) => outdated.push(block.clone()),
            }
        }

        Ok(outdated)
    }

    pub fn read_block_for_peer(
        &self,
        folder_id: &str,
        rel_path: &str,
        offset: u64,
        size: usize,
    ) -> io::Result<Vec<u8>> {
        if size > BEP_MAX_BLOCK_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("requested block of {size} bytes exceeds the BEP maximum"),
            ));
        }
        let full_path = self.resolve_safe_path(folder_id, rel_path);
        let mut file = File::open(&full_path)?;
        file.seek(SeekFrom::Start(offset))?;
        let mut buf = vec![0u8; size];
        file.read_exact(&mut buf)?;
        Ok(buf)
    }
}

pub(crate) fn hash_file_blocks(
    path: &Path,
    on_progress: &mut dyn FnMut(),
) -> io::Result<Vec<BepBlockInfo>> {
    let mut file = File::open(path)?;
    let mut blocks = Vec::new();
    let mut buf = vec![0u8; BEP_BLOCK_SIZE];
    let mut offset: i64 = 0;

    loop {
        let mut read_total = 0usize;
        while read_total < BEP_BLOCK_SIZE {
            match file.read(&mut buf[read_total..]) {
                Ok(0) => break,
                Ok(n) => read_total += n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }

        if read_total == 0 {
            if offset == 0 {
                let empty_hash = Sha256::digest([]).to_vec();
                blocks.push(BepBlockInfo {
                    offset: 0,
                    size: 0,
                    hash: empty_hash,
                    weak_hash: 0,
                });
            }
            break;
        }

        let hash = Sha256::digest(&buf[..read_total]).to_vec();
        let weak = super::weak_hash::weak_hash(&buf[..read_total]);
        blocks.push(BepBlockInfo {
            offset,
            size: read_total as i32,
            hash,
            weak_hash: weak,
        });
        offset += read_total as i64;
        on_progress();
    }

    Ok(blocks)
}
