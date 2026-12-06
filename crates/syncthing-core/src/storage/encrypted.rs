use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use hmac::{Hmac, KeyInit as _, Mac};
use sha2::{Digest, Sha256};
use std::io;

use crate::bep::FolderType;

type HmacSha256 = Hmac<Sha256>;

pub const FOLDER_KEY_LEN: usize = 32;
pub const BLOCK_NONCE_LEN: usize = 24;
pub const BLOCK_TAG_LEN: usize = 16;

const HKDF_INFO_KEY: &[u8] = b"syncthing-vita-folder-encryption-key-v1";
const HKDF_INFO_NAME: &[u8] = b"syncthing-vita-filename-key-v1";

pub const fn suppresses_local_outbound_changes(folder_type: FolderType) -> bool {
    matches!(
        folder_type,
        FolderType::ReceiveOnly | FolderType::ReceiveEncrypted
    )
}

pub fn derive_folder_key(folder_id: &str, password: &str) -> [u8; FOLDER_KEY_LEN] {
    let mut salt_hasher = Sha256::new();
    salt_hasher.update(b"syncthing");
    salt_hasher.update(folder_id.as_bytes());
    let salt = salt_hasher.finalize();

    let prk = hkdf_extract(&salt, password.as_bytes());
    hkdf_expand_32(&prk, HKDF_INFO_KEY)
}

pub fn derive_metadata_key(folder_key: &[u8; FOLDER_KEY_LEN]) -> [u8; FOLDER_KEY_LEN] {
    let prk = hkdf_extract(folder_key, HKDF_INFO_NAME);
    hkdf_expand_32(&prk, HKDF_INFO_NAME)
}

pub fn encrypt_block(
    folder_key: &[u8; FOLDER_KEY_LEN],
    nonce: &[u8; BLOCK_NONCE_LEN],
    plaintext: &[u8],
) -> io::Result<Vec<u8>> {
    let cipher = XChaCha20Poly1305::new(folder_key.into());
    let xnonce = XNonce::from_slice(nonce);
    let ciphertext = cipher
        .encrypt(xnonce, plaintext)
        .map_err(|_| io::Error::other("XChaCha20-Poly1305 encryption failed"))?;
    let mut out = Vec::with_capacity(BLOCK_NONCE_LEN + ciphertext.len());
    out.extend_from_slice(nonce);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

pub fn decrypt_block(folder_key: &[u8; FOLDER_KEY_LEN], sealed: &[u8]) -> io::Result<Vec<u8>> {
    if sealed.len() < BLOCK_NONCE_LEN + BLOCK_TAG_LEN {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "encrypted block too short for nonce and authentication tag",
        ));
    }
    let (nonce_bytes, payload) = sealed.split_at(BLOCK_NONCE_LEN);
    let cipher = XChaCha20Poly1305::new(folder_key.into());
    let xnonce = XNonce::from_slice(nonce_bytes);
    cipher
        .decrypt(xnonce, payload)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "block authentication failed"))
}

pub fn encrypted_rel_path(folder_key: &[u8; FOLDER_KEY_LEN], rel_path: &str) -> String {
    let meta_key = derive_metadata_key(folder_key);
    let mut mac = HmacSha256::new_from_slice(&meta_key).expect("HMAC accepts any key length");
    mac.update(rel_path.as_bytes());
    let tag = mac.finalize().into_bytes();
    let mut hex = String::with_capacity(tag.len() * 2);
    for b in tag {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02X}");
    }
    format!("{}.syncthing-enc/{}/{}", &hex[0..1], &hex[1..3], &hex[3..])
}

fn hkdf_extract(salt: &[u8], ikm: &[u8]) -> [u8; 32] {
    let mut mac = HmacSha256::new_from_slice(salt).expect("HMAC accepts any key length");
    mac.update(ikm);
    let out = mac.finalize().into_bytes();
    let mut prk = [0u8; 32];
    prk.copy_from_slice(&out);
    prk
}

fn hkdf_expand_32(prk: &[u8; 32], info: &[u8]) -> [u8; 32] {
    let mut mac = HmacSha256::new_from_slice(prk).expect("HMAC accepts any key length");
    mac.update(info);
    mac.update(&[1u8]);
    let out = mac.finalize().into_bytes();
    let mut okm = [0u8; 32];
    okm.copy_from_slice(&out);
    okm
}
