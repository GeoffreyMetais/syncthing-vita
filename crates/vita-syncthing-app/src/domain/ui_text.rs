use syncthing_core::DeviceIdParseError;

use crate::domain::models::Language;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiText {
    Raw(String),

    ReadyTapSyncCard,
    ReadyManualPairing,
    NoPeerLinked,
    SelectDeviceToConnect,
    NoFoldersSynced,
    NoRemoteFolders,
    StartingSync,
    ScanningLan,
    ConnectingTo {
        name: String,
        addr: String,
    },
    WaitingForLan,
    ExchangingIndex,
    FileUpToDate {
        file: String,
    },
    Downloading {
        file: String,
        pct: u32,
    },
    IndexPublished {
        files: usize,
    },
    Uploading {
        file: String,
    },
    SyncFinished,
    Connections {
        count: usize,
    },
    SyncSummary {
        connections: usize,
        up_to_date: usize,
        downloaded: usize,
        downloaded_kb: u64,
        uploaded: usize,
        uploaded_bytes: u64,
    },
    FoundLanPeers {
        count: usize,
    },
    NoPeerAddDevice,
    DiscoveryError {
        error: String,
    },

    SyncingWithPeers,
    ThemeDark,
    ThemeOled,
    ThemeSyncthingDark,
    ThemeSyncthingLight,
    LanguageChanged(Language),
    DeviceLinked {
        device: String,
        share: String,
    },
    DeviceUnlinked {
        device: String,
        share: String,
    },
    AddedShortId {
        prefix: String,
    },
    AddedDevice {
        name: String,
        short: String,
    },
    OwnDeviceId,
    InvalidDeviceId(DeviceIdParseError),
    QrNotDeviceId,
    FolderProtected,
    ShareDeleted {
        label: String,
    },
    LinkDeviceToShare {
        label: String,
    },
    ShareCreated {
        label: String,
    },
    ShareNotCreated {
        label: String,
    },
    SavedIn {
        path: String,
    },
    ShareActive {
        id: String,
    },
    SharePaused {
        id: String,
    },
    ShareReadOnly {
        id: String,
    },
    ShareReadWrite {
        id: String,
    },
    ShareSendOnly {
        id: String,
    },
    RevertRequested {
        id: String,
    },
    LocalChangesReverted {
        id: String,
        count: usize,
    },
    RemoteChangesOverridden {
        id: String,
        count: usize,
    },
    OfferAccepted {
        label: String,
        id: String,
    },
    ChooseWhereToStore {
        label: String,
    },
    OfferDeclined {
        label: String,
        id: String,
    },
    DeviceOfferAccepted {
        short: String,
    },
    DeviceOfferDeclined {
        short: String,
    },
    NoDeclinedFolders,
    DeclinedCleared {
        count: usize,
    },

    NoDevicesLinked,
    SharedWith {
        devices: String,
    },

    PickerTemplate {
        label: String,
        path: String,
    },
    PickerKeepCurrent {
        path: String,
    },
    PickerSaveData {
        path: String,
    },
    PickerPictures {
        path: String,
    },
    PickerMusic {
        path: String,
    },
    PickerRetroArch {
        path: String,
    },
    PickerDefaultFolder {
        path: String,
    },
    PickerBrowsedFolder {
        path: String,
    },
}

impl UiText {
    pub fn raw(s: impl Into<String>) -> Self {
        Self::Raw(s.into())
    }
}
