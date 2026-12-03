//! Boundary for capabilities that differ between Windows, Linux and Android.
//!
//! Domain code only talks to this trait.  The Windows shell is the only one
//! implemented today; Linux and Android shells can be added without changing
//! scanning, ComicInfo serialization, placeholders or Calibre integration.

use crate::settings;
use anyhow::Result;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlatformKind {
    Windows,
    Linux,
    Android,
}

pub trait PlatformServices: Send + Sync {
    fn kind(&self) -> PlatformKind;
    fn app_data_dir(&self) -> Result<PathBuf>;
    fn cache_dir(&self) -> Result<PathBuf>;
    fn default_calibre_dir(&self) -> Option<PathBuf>;
    fn supports_native_folder_picker(&self) -> bool;
    fn supports_archive_write(&self) -> bool;
}

pub fn current() -> &'static dyn PlatformServices {
    #[cfg(target_os = "windows")]
    {
        &WindowsPlatformServices
    }
    #[cfg(target_os = "linux")]
    {
        &LinuxPlatformServices
    }
    #[cfg(target_os = "android")]
    {
        &AndroidPlatformServices
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "android")))]
    {
        &PortablePlatformServices
    }
}

#[cfg(target_os = "windows")]
pub struct WindowsPlatformServices;

#[cfg(target_os = "windows")]
impl PlatformServices for WindowsPlatformServices {
    fn kind(&self) -> PlatformKind {
        PlatformKind::Windows
    }

    fn app_data_dir(&self) -> Result<PathBuf> {
        Ok(settings::app_data_dir())
    }

    fn cache_dir(&self) -> Result<PathBuf> {
        Ok(settings::cache_dir())
    }

    fn default_calibre_dir(&self) -> Option<PathBuf> {
        settings::executable_dir()
            .map(|dir| dir.join("vendor").join("Calibre Portable").join("Calibre"))
            .filter(|path| path.is_dir())
    }

    fn supports_native_folder_picker(&self) -> bool {
        true
    }

    fn supports_archive_write(&self) -> bool {
        true
    }
}

#[cfg(target_os = "linux")]
pub struct LinuxPlatformServices;

#[cfg(target_os = "linux")]
impl PlatformServices for LinuxPlatformServices {
    fn kind(&self) -> PlatformKind {
        PlatformKind::Linux
    }
    fn app_data_dir(&self) -> Result<PathBuf> {
        Ok(std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(std::env::temp_dir)
                    .join(".local/share")
            })
            .join("OneeMeta"))
    }
    fn cache_dir(&self) -> Result<PathBuf> {
        Ok(std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(std::env::temp_dir)
                    .join(".cache")
            })
            .join("OneeMeta"))
    }
    fn default_calibre_dir(&self) -> Option<PathBuf> {
        None
    }
    fn supports_native_folder_picker(&self) -> bool {
        true
    }
    fn supports_archive_write(&self) -> bool {
        true
    }
}

#[cfg(target_os = "android")]
pub struct AndroidPlatformServices;

#[cfg(target_os = "android")]
impl PlatformServices for AndroidPlatformServices {
    fn kind(&self) -> PlatformKind {
        PlatformKind::Android
    }
    fn app_data_dir(&self) -> Result<PathBuf> {
        Ok(PathBuf::from("/data/data/com.xiaoyao.oneemeta/files"))
    }
    fn cache_dir(&self) -> Result<PathBuf> {
        Ok(PathBuf::from("/data/data/com.xiaoyao.oneemeta/cache"))
    }
    fn default_calibre_dir(&self) -> Option<PathBuf> {
        None
    }
    fn supports_native_folder_picker(&self) -> bool {
        false
    }
    fn supports_archive_write(&self) -> bool {
        false
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "android")))]
pub struct PortablePlatformServices;

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "android")))]
impl PlatformServices for PortablePlatformServices {
    fn kind(&self) -> PlatformKind {
        PlatformKind::Linux
    }
    fn app_data_dir(&self) -> Result<PathBuf> {
        Ok(settings::app_data_dir())
    }
    fn cache_dir(&self) -> Result<PathBuf> {
        Ok(settings::cache_dir())
    }
    fn default_calibre_dir(&self) -> Option<PathBuf> {
        None
    }
    fn supports_native_folder_picker(&self) -> bool {
        false
    }
    fn supports_archive_write(&self) -> bool {
        true
    }
}
