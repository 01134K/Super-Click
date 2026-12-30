//! On-screen HUD in the style of the macOS volume/brightness HUD: a small
//! blurred pill at the top right of the screen the cursor is on. It confirms
//! an action, shows a file tool working and then its result or why it could
//! not run. It never takes focus and hides itself after a while.

use std::{
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

use serde::Serialize;
use super_click_core::{Action, Language, ToolError};
use tauri::{AppHandle, Emitter, LogicalPosition, Manager};

use crate::config_store;

pub const HUD_WINDOW: &str = "hud";
const HUD_EVENT: &str = "hud";
const SIZE: (f64, f64) = (320.0, 64.0);
const TOP_MARGIN: f64 = 40.0;
const RIGHT_MARGIN: f64 = 14.0;

#[derive(Serialize, Clone, Debug)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum HudContent {
    /// An action that finished at once, such as Play / Pause.
    Action { action: Action },
    /// A file tool that is still running.
    Working { action: Action, count: usize },
    /// A file tool finished; `file` is the name of what it wrote, if anything.
    Done { action: Action, count: usize, file: Option<String> },
    Error {
        action: Action,
        #[serde(flatten)]
        error: ToolError,
    },
}

impl HudContent {
    fn duration(&self) -> Duration {
        match self {
            // Replaced by the result when the tool finishes.
            HudContent::Working { .. } => Duration::from_secs(120),
            HudContent::Error { .. } => Duration::from_millis(3500),
            HudContent::Done { .. } => Duration::from_millis(2500),
            HudContent::Action { .. } => Duration::from_millis(1500),
        }
    }
}

#[derive(Serialize, Clone)]
struct HudPayload {
    #[serde(flatten)]
    content: HudContent,
    language: Language,
}

static HIDE_AT: Mutex<Option<Instant>> = Mutex::new(None);

pub fn init(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(HUD_WINDOW) {
        let _ = window.set_ignore_cursor_events(true);
    }
    let app = app.clone();
    thread::spawn(move || loop {
        thread::sleep(Duration::from_millis(100));
        let mut hide_at = HIDE_AT.lock().unwrap_or_else(|e| e.into_inner());
        if hide_at.is_some_and(|t| Instant::now() >= t) {
            *hide_at = None;
            if let Some(window) = app.get_webview_window(HUD_WINDOW) {
                let _ = window.hide();
            }
        }
    });
}

/// Moves the HUD to the top right of the screen the cursor is on.
fn place(app: &AppHandle, window: &tauri::WebviewWindow) {
    let monitor = app
        .cursor_position()
        .ok()
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten());
    if let Some(m) = monitor {
        let scale = m.scale_factor();
        let pos = m.position().to_logical::<f64>(scale);
        let size = m.size().to_logical::<f64>(scale);
        let _ = window.set_position(LogicalPosition::new(
            pos.x + size.width - SIZE.0 - RIGHT_MARGIN,
            pos.y + TOP_MARGIN,
        ));
    }
}

pub fn show(app: &AppHandle, content: HudContent) {
    let mut hide_at = HIDE_AT.lock().unwrap_or_else(|e| e.into_inner());
    let was_hidden = hide_at.is_none();
    *hide_at = Some(Instant::now() + content.duration());
    drop(hide_at);

    // Update the content before showing, so the old content never flashes.
    let payload = HudPayload { content, language: config_store::current().language };
    let _ = app.emit_to(HUD_WINDOW, HUD_EVENT, payload);
    if was_hidden {
        if let Some(window) = app.get_webview_window(HUD_WINDOW) {
            place(app, &window);
            let _ = window.show();
        }
    }
}
