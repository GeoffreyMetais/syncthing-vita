use std::fmt;
use std::io;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    InvalidDeviceId(String),
    DeviceExists(String),
    UnknownDevice(String),
    FolderExists(String),
    UnknownFolder(String),
    InvalidValue { key: String, value: String },
    UnknownKey(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDeviceId(detail) => write!(f, "invalid device ID {detail}"),
            Self::DeviceExists(id) => write!(f, "device {id} is already configured"),
            Self::UnknownDevice(id) => write!(f, "device {id} is not configured"),
            Self::FolderExists(id) => write!(f, "folder {id} already exists"),
            Self::UnknownFolder(id) => write!(f, "folder {id} does not exist"),
            Self::InvalidValue { key, value } => {
                write!(f, "invalid value `{value}` for `{key}`")
            }
            Self::UnknownKey(key) => write!(f, "unknown option `{key}`"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<ConfigError> for io::Error {
    fn from(err: ConfigError) -> Self {
        io::Error::new(io::ErrorKind::InvalidInput, err)
    }
}
