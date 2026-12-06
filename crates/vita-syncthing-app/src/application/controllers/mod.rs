pub mod dashboard;
pub mod files;
pub mod input;
pub mod logs;
pub mod settings;
pub mod shares;

pub use dashboard::DashboardController;
pub use files::FilesController;
pub use input::{InputController, UserCommand};
pub use logs::LogsController;
pub use settings::SettingsController;
pub use shares::SharesController;
