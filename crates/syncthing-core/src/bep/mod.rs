pub mod close;
pub mod cluster_config;
pub mod download_progress;
pub mod framing;
pub mod header;
pub mod hello;
pub mod index;
pub mod lz4;
pub mod request;

pub use close::BepClose;
pub use cluster_config::{
    BepClusterConfig, BepClusterDevice, BepDeviceCompression, BepFolder, FolderIndexState,
    FolderType,
};
pub use download_progress::{
    BepDownloadProgress, BepFileDownloadProgressUpdate, DownloadProgressUpdateType,
};
pub use framing::{
    read_bep_message, read_bep_message_after_first_byte, write_bep_message,
    write_bep_message_compressed,
};
pub use header::{BepCompression, BepHeader, BepMessageType};
pub use hello::BepHello;
pub use index::{BepBlockInfo, BepFileInfo, BepIndex, BepVersionCounter};
pub use lz4::{compress_bep_lz4, decompress_bep_lz4};
pub use request::{BepRequest, BepResponse};

pub const BEP_MAGIC: u32 = crate::discovery::DISCOVERY_MAGIC;

pub const BEP_DEFAULT_PORT: u16 = 22000;

pub const BEP_BLOCK_SIZE: usize = 128 * 1024;

pub const BEP_MAX_BLOCK_SIZE: usize = 16 * 1024 * 1024;

pub const BEP_BLOCK_HASH_LEN: usize = 32;

pub const BEP_DEFAULT_NUM_CONNECTIONS: i32 = 3;
