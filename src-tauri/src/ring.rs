//! The ring window, centered on the pointer while the middle button is held:
//! first a progress circle around the pointer, then the ring itself.
//! It never takes focus and ignores the mouse: the event tap tracks the
//! pointer and tells the page which slice to highlight.

use std::time::Duration;

use serde::Serialize;
use super_click_core::{Action, Language, Point};
use tauri::{AppHandle, Emitter, LogicalPosition, Manager};

use crate::config_store;

pub const RING_WINDOW: &str = "ring";
const RING_EVENT: &str = "ring";
/// Window size in points; matches `ring.html`.
const SIZE: f64 = 320.0;

#[derive(Serialize, Clone)]
struct RingPayload {
    items: Vec<Action>,
    selected: Option<usize>,
    language: Language,
    /// Set when the ring has just opened, to replay the opening animation.
    opened: bool,
    /// Set while the progress circle shows: milliseconds until the ring opens.
    charging: Option<u64>,
}

pub fn init(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(RING_WINDOW) {
        let _ = window.set_ignore_cursor_events(true);
    }
}

fn emit(app: &AppHandle, selected: Option<usize>, opened: bool, charging: Option<Duration>) {
    let config = config_store::current();
    let payload = RingPayload {
        items: config.items.clone(),
        selected,
        language: config.language,
        opened,
        charging: charging.map(|d| d.as_millis() as u64),
    };
    let _ = app.emit_to(RING_WINDOW, RING_EVENT, payload);
}

fn show_at(app: &AppHandle, center: Point) {
    if let Some(window) = app.get_webview_window(RING_WINDOW) {
        let _ = window.set_position(LogicalPosition::new(center.x - SIZE / 2.0, center.y - SIZE / 2.0));
        let _ = window.show();
    }
}

/// Shows the progress circle; the ring is expected after `remaining`.
pub fn arm(app: &AppHandle, center: Point, remaining: Duration) {
    // Update the content before showing, so the old ring never flashes.
    emit(app, None, false, Some(remaining));
    show_at(app, center);
}

pub fn open(app: &AppHandle, center: Point) {
    emit(app, None, true, None);
    show_at(app, center);
}

pub fn select(app: &AppHandle, selected: Option<usize>) {
    emit(app, selected, false, None);
}

pub fn close(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(RING_WINDOW) {
        let _ = window.hide();
    }
}
