use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(name = "syncthing-cli", version, about)]
pub struct Cli {
    #[arg(long, global = true, value_name = "DIR")]
    pub home: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Id,
    #[command(subcommand)]
    Device(DeviceCommand),
    #[command(subcommand)]
    Folder(FolderCommand),
    #[command(subcommand)]
    Config(ConfigCommand),
    Discover(DiscoverArgs),
    Run(RunArgs),
    Lookup {
        id: String,
    },
    Relays,
}

#[derive(Debug, Subcommand)]
pub enum DeviceCommand {
    Add {
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long = "address", value_name = "ADDR")]
        addresses: Vec<String>,
    },
    List,
    Remove {
        id: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum FolderTypeArg {
    SendReceive,
    SendOnly,
    ReceiveOnly,
}

#[derive(Debug, Subcommand)]
pub enum FolderCommand {
    Add {
        id: String,
        path: PathBuf,
        #[arg(long)]
        label: Option<String>,
        #[arg(long = "device", value_name = "DEVICE_ID")]
        devices: Vec<String>,
        #[arg(long = "type", value_enum, value_name = "TYPE")]
        folder_type: Option<FolderTypeArg>,
        #[arg(long)]
        receive_only: bool,
    },
    List,
    Remove {
        id: String,
    },
    Share {
        folder: String,
        device: String,
    },
    Unshare {
        folder: String,
        device: String,
    },
    Pause {
        folder: String,
    },
    Resume {
        folder: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum ConfigCommand {
    Show,
    Set { key: String, value: String },
}

#[derive(Debug, Args)]
pub struct DiscoverArgs {
    #[arg(long, default_value_t = 10)]
    pub seconds: u64,
}

#[derive(Debug, Args)]
pub struct RunArgs {
    #[arg(long, value_name = "ADDR")]
    pub listen: Option<String>,
    #[arg(long)]
    pub no_local_discovery: bool,
    #[arg(long)]
    pub no_global_discovery: bool,
    #[arg(long)]
    pub no_relays: bool,
    #[arg(long, value_name = "SECONDS")]
    pub exit_after: Option<u64>,
    #[arg(long)]
    pub exit_when_synced: bool,
}
