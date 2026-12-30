//! Platform-independent logic for Super-Click.
//!
//! Nothing in this crate talks to the OS, so it can be shared by the macOS,
//! Windows and Linux front-ends and unit-tested anywhere.

pub mod config;
pub mod files;
pub mod ring;
pub mod trigger;

pub use files::ToolError;
pub use config::{Action, Config, Language, SystemFunction, MAX_BUTTON, MAX_ITEMS, MIDDLE_BUTTON, MIN_ITEMS};
pub use trigger::{Button, Effect, Input, Point, Trigger};
