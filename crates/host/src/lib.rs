//! What Pi GPUI and its host program share.
//!
//! The host (`pi-gpui-host`) runs on another machine, is reached over ssh and
//! keeps the pi processes of remote projects alive while the app is away. See
//! `protocol` for how the two talk and `daemon` for what the host does.

/// Changes with every change of the program (see build.rs), so a server never
/// keeps an old one under a new name.
pub const VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "-", env!("PI_GPUI_HOST_BUILD"));

pub mod base64;
pub mod protocol;
pub mod search;
pub mod sessions;

#[cfg(unix)]
pub mod daemon;
#[cfg(unix)]
pub mod files;
#[cfg(unix)]
pub mod start;
#[cfg(unix)]
pub mod status;
