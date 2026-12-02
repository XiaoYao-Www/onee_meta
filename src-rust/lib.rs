//! Platform-independent domain and file-system services for Onee Meta.
//!
//! The Windows application is currently rendered with GPUI.  Keeping this
//! crate independent of GPUI lets future Linux and Android front ends reuse
//! the same scanner and ComicInfo model.

pub mod domain;
pub mod platform;
pub mod services;
