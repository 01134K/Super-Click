//! Runs the actions that need no file selection: media keys, system
//! features and opening apps, files and links.

use std::{ffi::c_void, process::Command, sync::OnceLock};

use core_foundation::{base::TCFType, string::CFString};
use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSEventType};
use objc2_core_graphics::{CGEvent, CGEventFlags, CGEventTapLocation};
use objc2_foundation::NSPoint;
use super_click_core::{Action, SystemFunction};

use crate::dl::Library;

// NX_KEYTYPE_* from IOKit/hidsystem/ev_keymap.h.
const NX_KEYTYPE_MUTE: isize = 7;
const NX_KEYTYPE_PLAY: isize = 16;
const NX_KEYTYPE_NEXT: isize = 17;
const NX_KEYTYPE_PREVIOUS: isize = 18;
/// `NSSystemDefined` subtype used for media and other aux control keys.
const AUX_CONTROL_BUTTONS: i16 = 8;

/// Runs `action`. The file tools are run by the app, which first reads the
/// Finder selection; they are ignored here.
pub fn perform(action: &Action) {
    match action {
        Action::None
        | Action::ImagesToPdf
        | Action::AirDrop
        | Action::Compress
        | Action::CopyPath => {}
        Action::MediaPrevious => media_key(NX_KEYTYPE_PREVIOUS),
        Action::MediaPlayPause => {
            if !remote_command(MR_TOGGLE_PLAY_PAUSE) {
                media_key(NX_KEYTYPE_PLAY)
            }
        }
        Action::MediaNext => media_key(NX_KEYTYPE_NEXT),
        Action::OpenApp { path } | Action::OpenFile { path } => {
            // Only absolute paths, so a value can never be read as an option.
            if path.starts_with('/') {
                open(&[path])
            }
        }
        Action::OpenUrl { url } => {
            if let Some(url) = normalize_url(url) {
                open(&[&url])
            }
        }
        Action::System { function } => system(*function),
    }
}

fn system(function: SystemFunction) {
    match function {
        SystemFunction::MissionControl => open(&["-a", "Mission Control"]),
        SystemFunction::ShowDesktop => dock_notification("com.apple.showdesktop.awake"),
        SystemFunction::LockScreen => lock_screen(),
        SystemFunction::Spotlight => key(KEY_SPACE, CGEventFlags::MaskCommand),
        SystemFunction::Screenshot => open(&["-a", "Screenshot"]),
        SystemFunction::Mute => media_key(NX_KEYTYPE_MUTE),
    }
}

/// Adds `https://` to a bare address like "example.com"; `None` if empty.
fn normalize_url(url: &str) -> Option<String> {
    let url = url.trim();
    if url.is_empty() {
        return None;
    }
    let has_scheme = url
        .split_once(':')
        .is_some_and(|(scheme, _)| !scheme.is_empty() && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c)));
    Some(if has_scheme { url.to_string() } else { format!("https://{url}") })
}

fn open(args: &[&str]) {
    if let Err(e) = Command::new("/usr/bin/open").args(args).spawn() {
        eprintln!("open {args:?}: {e}");
    }
}

// Virtual key codes (kVK_*).
const KEY_Q: u16 = 12;
const KEY_SPACE: u16 = 49;

/// Presses and releases a key with exactly `flags` held. Needs Accessibility.
fn key(code: u16, flags: CGEventFlags) {
    for down in [true, false] {
        if let Some(event) = CGEvent::new_keyboard_event(None, code, down) {
            CGEvent::set_flags(Some(&event), flags);
            CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
        }
    }
}

type DockNotificationFn = unsafe extern "C" fn(*const c_void, *const c_void);
type LockScreenFn = unsafe extern "C" fn() -> i32;

/// Triggers a Dock feature (Show Desktop…) the way the corresponding hot
/// corner does.
fn dock_notification(name: &str) {
    static SEND: OnceLock<Option<DockNotificationFn>> = OnceLock::new();
    let send = SEND.get_or_init(|| {
        let lib = Library::open(c"/System/Library/Frameworks/ApplicationServices.framework/ApplicationServices").ok()?;
        unsafe { lib.symbol(c"CoreDockSendNotification").ok() }
    });
    if let Some(send) = send {
        let name = CFString::new(name);
        unsafe { send(name.as_concrete_TypeRef().cast(), std::ptr::null()) };
    }
}

/// Locks the screen like ⌃⌘Q, falling back to that shortcut.
fn lock_screen() {
    static LOCK: OnceLock<Option<LockScreenFn>> = OnceLock::new();
    let lock = LOCK.get_or_init(|| {
        let lib = Library::open(c"/System/Library/PrivateFrameworks/login.framework/Versions/Current/login").ok()?;
        unsafe { lib.symbol(c"SACLockScreenImmediate").ok() }
    });
    match lock {
        Some(lock) => unsafe {
            lock();
        },
        None => key(KEY_Q, CGEventFlags::MaskCommand | CGEventFlags::MaskControl),
    }
}

// MRCommand from MediaRemote.framework.
const MR_TOGGLE_PLAY_PAUSE: u32 = 2;

type SendCommandFn = unsafe extern "C" fn(u32, *const c_void) -> bool;

/// Sends a command straight to the Now Playing app through the private
/// MediaRemote framework, the path Control Center uses. Returns false if
/// MediaRemote is unavailable or refused the command.
fn remote_command(command: u32) -> bool {
    static SEND: OnceLock<Option<SendCommandFn>> = OnceLock::new();
    let send = SEND.get_or_init(|| {
        let lib = Library::open(c"/System/Library/PrivateFrameworks/MediaRemote.framework/MediaRemote").ok()?;
        unsafe { lib.symbol(c"MRMediaRemoteSendCommand").ok() }
    });
    send.is_some_and(|send| unsafe { send(command, std::ptr::null()) })
}

/// Posts a media key press and release, the same events the F7–F9 keys send.
/// Needs the Accessibility permission.
fn media_key(key: isize) {
    for down in [true, false] {
        let state: isize = if down { 0xa } else { 0xb };
        let flags = NSEventModifierFlags(if down { 0xa00 } else { 0xb00 });
        let event = NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
            NSEventType::SystemDefined,
            NSPoint::new(0.0, 0.0),
            flags,
            0.0,
            0,
            None,
            AUX_CONTROL_BUTTONS,
            (key << 16) | (state << 8),
            -1,
        );
        if let Some(cg) = event.and_then(|e| e.CGEvent()) {
            CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&cg));
        }
    }
}
