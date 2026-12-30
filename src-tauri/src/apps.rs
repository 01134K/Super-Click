//! Installed apps and their icons, for the "open app" action picker.

use std::{collections::HashMap, env, fs, path::Path, sync::Mutex};

use serde::Serialize;

const ICON_SIZE: f64 = 32.0;

#[derive(Serialize)]
pub struct AppEntry {
    name: String,
    path: String,
    /// PNG `data:` URL; only filled in by [`entries`].
    icon: Option<String>,
}

fn name(path: &Path) -> String {
    path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Every app in the usual folders, by name.
pub fn list() -> Vec<AppEntry> {
    let home = env::var("HOME").unwrap_or_default();
    let dirs = [
        "/Applications".to_string(),
        "/Applications/Utilities".to_string(),
        "/System/Applications".to_string(),
        "/System/Applications/Utilities".to_string(),
        format!("{home}/Applications"),
    ];
    let mut apps: Vec<AppEntry> = dirs
        .iter()
        .filter_map(|dir| fs::read_dir(dir).ok())
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "app"))
        .map(|p| AppEntry { name: name(&p), path: p.to_string_lossy().into_owned(), icon: None })
        .collect();
    apps.sort_by_key(|a| a.name.to_lowercase());
    apps.dedup_by(|a, b| a.name == b.name);
    apps
}

/// Icons are drawn once per app and kept.
static ICONS: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);

/// The given apps with their names and icons, skipping ones that are gone.
pub fn entries(paths: &[String]) -> Vec<AppEntry> {
    paths
        .iter()
        .map(Path::new)
        .filter(|p| p.exists())
        .map(|p| {
            let key = p.to_string_lossy().into_owned();
            let icon = {
                let mut icons = ICONS.lock().unwrap_or_else(|e| e.into_inner());
                icons.get_or_insert_with(HashMap::new).entry(key.clone()).or_insert_with(|| icon_url(p)).clone()
            };
            AppEntry { name: name(p), path: key, icon }
        })
        .collect()
}

/// The Finder icon of an app as a PNG `data:` URL.
fn icon_url(path: &Path) -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        super_click_macos::files::icon_png(path, ICON_SIZE).map(|png| format!("data:image/png;base64,{}", base64(&png)))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        None
    }
}

fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= chunk.len() { ABC[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_pads() {
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
    }
}
