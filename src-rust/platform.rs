//! Boundary for capabilities that differ between Windows, Linux and Android.

use anyhow::Result;
use std::path::PathBuf;

/// Implemented by a platform shell.  The core never opens a native dialog
/// directly, which makes a future Android document-picker implementation
/// possible without changing scanning or metadata code.
pub trait PlatformServices: Send + Sync {
    fn choose_library_folder(&self) -> Result<Option<PathBuf>>;
    fn app_data_dir(&self) -> Result<PathBuf>;
}

/// Windows is the only supported application shell in this change.  Native
/// dialog wiring is intentionally owned by the GPUI layer, not the core.
#[cfg(target_os = "windows")]
#[derive(Default)]
pub struct WindowsPlatformServices;

#[cfg(target_os = "windows")]
impl PlatformServices for WindowsPlatformServices {
    fn choose_library_folder(&self) -> Result<Option<PathBuf>> {
        Ok(None)
    }

    fn app_data_dir(&self) -> Result<PathBuf> {
        Ok(std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("OneeMeta"))
    }
}
