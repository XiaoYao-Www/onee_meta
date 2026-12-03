//! Platform-independent domain and file-system services for Onee Meta.
//!
//! The Windows application is currently rendered with GPUI.  Keeping this
//! crate independent of GPUI lets future Linux and Android front ends reuse
//! the same scanner, ComicInfo model, placeholder engine, settings and Calibre
//! integration.

pub mod calibre;
pub mod domain;
pub mod fields;
pub mod placeholder;
pub mod platform;
pub mod services;
pub mod settings;
pub mod translations;

pub const APP_VERSION: &str = "2.0.0";
pub const APP_NAME: &str = "Onee Meta";
