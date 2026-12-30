//! User configuration, stored as JSON so every platform can share it.

use serde::{Deserialize, Serialize};

/// Mouse button numbers as macOS counts them: 0 left, 1 right, 2 middle,
/// 3 back, 4 forward. Left and right can never open the ring.
pub const MIDDLE_BUTTON: u32 = 2;
pub const MAX_BUTTON: u32 = 31;

/// Fewest and most slices the ring can have.
pub const MIN_ITEMS: usize = 2;
pub const MAX_ITEMS: usize = 8;

/// Something a slice of the ring does when chosen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    None,
    /// Combine the selected images (and PDFs) into one PDF next to them.
    ImagesToPdf,
    /// Send the selected files with AirDrop.
    AirDrop,
    /// Compress the selected files into a .zip next to them.
    Compress,
    /// Copy the full paths of the selected files.
    CopyPath,
    MediaPrevious,
    MediaPlayPause,
    MediaNext,
    System { function: SystemFunction },
    OpenApp { path: String },
    OpenUrl { url: String },
    /// Open a file or folder with its default app.
    OpenFile { path: String },
}

impl Action {
    /// Whether the action works on the files selected in Finder.
    pub fn uses_selection(&self) -> bool {
        matches!(self, Action::ImagesToPdf | Action::AirDrop | Action::Compress | Action::CopyPath)
    }
}

/// Built-in system features an action can trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SystemFunction {
    MissionControl,
    ShowDesktop,
    LockScreen,
    Spotlight,
    Screenshot,
    Mute,
}

/// Language of the menu, settings window, ring and HUD.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    En,
    Th,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub version: u32,
    pub enabled: bool,
    pub language: Language,
    /// How long the middle button must be held before the ring opens.
    /// A shorter press is passed on as a normal middle click.
    pub hold_ms: u32,
    /// Mouse button that opens the ring when held, numbered as
    /// [`MIDDLE_BUTTON`] is.
    pub mouse_button: u32,
    /// A trackpad click made with three fingers also opens the ring when
    /// held, as the middle button does.
    pub three_finger_click: bool,
    /// Releasing the trigger in the center keeps the ring open for a click;
    /// otherwise it closes, so the ring only shows while the trigger is held.
    pub stay_open: bool,
    /// One action per slice, clockwise from the top.
    pub items: Vec<Action>,
    pub launch_at_login: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            enabled: true,
            language: Language::En,
            hold_ms: 250,
            mouse_button: MIDDLE_BUTTON,
            three_finger_click: true,
            stay_open: true,
            items: vec![
                Action::ImagesToPdf,
                Action::AirDrop,
                Action::Compress,
                Action::CopyPath,
                Action::MediaPlayPause,
                Action::MediaNext,
                Action::System { function: SystemFunction::Screenshot },
                Action::MediaPrevious,
            ],
            launch_at_login: false,
        }
    }
}

impl Config {
    pub fn from_json(json: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("Config is always serializable")
    }

    /// Clamps values into usable ranges, so a hand-edited or UI-supplied
    /// config can never break the ring.
    pub fn sanitized(mut self) -> Self {
        self.hold_ms = self.hold_ms.clamp(100, 1000);
        self.mouse_button = self.mouse_button.clamp(MIDDLE_BUTTON, MAX_BUTTON);
        self.items.truncate(MAX_ITEMS);
        if self.items.len() < MIN_ITEMS {
            self.items.resize(MIN_ITEMS, Action::None);
        }
        self
    }

    /// Action of a slice, or `Action::None` if there is no such slice.
    pub fn item(&self, index: usize) -> &Action {
        self.items.get(index).unwrap_or(&Action::None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_roundtrip() {
        let mut c = Config::default();
        c.items[0] = Action::OpenApp { path: "/Applications/Safari.app".into() };
        c.items[1] = Action::OpenUrl { url: "https://example.com".into() };
        c.items[2] = Action::System { function: SystemFunction::LockScreen };
        assert_eq!(Config::from_json(&c.to_json()).unwrap(), c);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let c = Config::from_json(r#"{ "enabled": false }"#).unwrap();
        assert!(!c.enabled);
        assert_eq!(c.items, Config::default().items);
    }

    #[test]
    fn sanitize_clamps() {
        let mut c = Config { hold_ms: 5, mouse_button: 0, ..Config::default() };
        c.items = vec![Action::AirDrop];
        let c = c.sanitized();
        assert_eq!(c.hold_ms, 100);
        assert_eq!(c.mouse_button, MIDDLE_BUTTON);
        assert_eq!(c.items, vec![Action::AirDrop, Action::None]);

        let mut c = Config::default();
        c.items.extend([Action::None, Action::None]);
        assert_eq!(c.sanitized().items.len(), MAX_ITEMS);
        assert_eq!(Config::default().sanitized(), Config::default());
    }

    #[test]
    fn missing_slice_is_none() {
        assert_eq!(Config::default().item(42), &Action::None);
    }
}
