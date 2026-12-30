//! macOS platform layer: mouse and trackpad input, actions and the file tools.

#[cfg(target_os = "macos")]
pub mod actions;
#[cfg(target_os = "macos")]
mod dl;
#[cfg(target_os = "macos")]
pub mod event_tap;
#[cfg(target_os = "macos")]
pub mod files;
#[cfg(target_os = "macos")]
pub mod multitouch;
