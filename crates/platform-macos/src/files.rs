//! The file tools: reading Finder's selection, combining images into a PDF,
//! compressing, AirDrop, plus the standard Open panel and Finder icons for
//! the settings window.

use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use objc2::{rc::Retained, AllocAnyThread, MainThreadMarker};
use objc2_app_kit::{
    NSApplication, NSBitmapImageFileType, NSBitmapImageRep, NSImage, NSModalResponseOK, NSOpenPanel, NSSharingService,
    NSSharingServiceNameSendViaAirDrop, NSWorkspace,
};
use objc2_foundation::{NSArray, NSDictionary, NSPoint, NSRect, NSSize, NSString, NSURL};
use objc2_pdf_kit::{PDFDocument, PDFPage};
use super_click_core::{
    files::{natural_cmp, numbered_name},
    ToolError,
};

const FINDER: &str = "com.apple.finder";

/// Asks Finder for its selected files and folders. Only while Finder is the
/// front app, so the ring never acts on a selection the user cannot see.
/// The first call shows macOS' "control Finder" prompt.
pub fn finder_selection() -> Result<Vec<PathBuf>, ToolError> {
    let front = NSWorkspace::sharedWorkspace()
        .frontmostApplication()
        .and_then(|app| app.bundleIdentifier())
        .map(|id| id.to_string());
    if front.as_deref() != Some(FINDER) {
        return Err(ToolError::NotFinder);
    }
    const SCRIPT: &str = r#"set out to ""
tell application id "com.apple.finder"
  repeat with f in (get selection)
    set out to out & POSIX path of (f as alias) & linefeed
  end repeat
end tell
return out"#;
    let output = Command::new("/usr/bin/osascript")
        .args(["-e", SCRIPT])
        .output()
        .map_err(|e| failed(e.to_string()))?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
        // errAEEventNotPermitted: the Automation permission was denied.
        return Err(if message.contains("-1743") { ToolError::FinderAccess } else { failed(message) });
    }
    let paths: Vec<PathBuf> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect();
    if paths.is_empty() {
        Err(ToolError::NoSelection)
    } else {
        Ok(paths)
    }
}

fn failed(message: impl Into<String>) -> ToolError {
    ToolError::Failed { message: message.into() }
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn url(path: &Path) -> Retained<NSURL> {
    NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()))
}

/// First free `stem.extension`, `stem 2.extension`… in `dir`.
fn unused_path(dir: &Path, stem: &str, extension: &str) -> PathBuf {
    (1..)
        .map(|n| dir.join(numbered_name(stem, extension, n)))
        .find(|p| !p.exists())
        .expect("some numbered name is free")
}

/// Combines the images and PDFs among `paths`, in Finder's name order, into
/// one PDF next to the first of them, named after it. Other files are skipped.
pub fn images_to_pdf(paths: &[PathBuf]) -> Result<PathBuf, ToolError> {
    let mut paths: Vec<&PathBuf> = paths.iter().filter(|p| p.is_file()).collect();
    paths.sort_by(|a, b| natural_cmp(&file_name(a), &file_name(b)));

    objc2::rc::autoreleasepool(|_| unsafe {
        let doc = PDFDocument::init(PDFDocument::alloc());
        let mut first = None;
        for path in paths {
            let before = doc.pageCount();
            let is_pdf = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
            if is_pdf {
                if let Some(source) = PDFDocument::initWithURL(PDFDocument::alloc(), &url(path)) {
                    // Pages move to their new document, so always take the first.
                    for _ in 0..source.pageCount() {
                        if let Some(page) = source.pageAtIndex(0) {
                            source.removePageAtIndex(0);
                            doc.insertPage_atIndex(&page, doc.pageCount());
                        }
                    }
                }
            } else if let Some(image) = NSImage::initWithContentsOfURL(NSImage::alloc(), &url(path)) {
                if let Some(page) = PDFPage::initWithImage(PDFPage::alloc(), &image) {
                    doc.insertPage_atIndex(&page, doc.pageCount());
                }
            }
            if doc.pageCount() > before && first.is_none() {
                first = Some(path);
            }
        }
        let first = first.ok_or(ToolError::NoImages)?;
        let stem = first.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let out = unused_path(first.parent().unwrap_or(Path::new("/")), &stem, "pdf");
        if doc.writeToURL(&url(&out)) {
            Ok(out)
        } else {
            Err(failed(format!("could not write {}", out.display())))
        }
    })
}

/// Compresses `paths` into a .zip next to the first one, like Finder's
/// Compress: "Name.zip" for one item, "Archive.zip" for several.
pub fn compress(paths: &[PathBuf]) -> Result<PathBuf, ToolError> {
    let first = paths.first().ok_or(ToolError::NoSelection)?;
    let dir = first.parent().unwrap_or(Path::new("/"));
    let status = if let [only] = paths {
        let out = unused_path(dir, &file_name(only), "zip");
        let status = Command::new("/usr/bin/ditto")
            .args(["-c", "-k", "--sequesterRsrc", "--keepParent"])
            .arg(only)
            .arg(&out)
            .status();
        status.map(|s| (s, out))
    } else {
        let out = unused_path(dir, "Archive", "zip");
        // Items in the same folder are stored by name, others by full path.
        let names = paths.iter().map(|p| match p.strip_prefix(dir) {
            Ok(rel) => rel.to_path_buf(),
            Err(_) => p.clone(),
        });
        let status = Command::new("/usr/bin/zip")
            .current_dir(dir)
            .args(["-r", "-y", "-q"])
            .arg(&out)
            .arg("--")
            .args(names)
            .status();
        status.map(|s| (s, out))
    };
    match status {
        Ok((s, out)) if s.success() => Ok(out),
        Ok((s, _)) => Err(failed(format!("compress exited with {s}"))),
        Err(e) => Err(failed(e.to_string())),
    }
}

/// Puts the paths on the clipboard, one per line.
pub fn copy_paths(paths: &[PathBuf]) -> Result<(), ToolError> {
    let text = paths.iter().map(|p| p.to_string_lossy()).collect::<Vec<_>>().join("\n");
    let mut child = Command::new("/usr/bin/pbcopy")
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| failed(e.to_string()))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(text.as_bytes()).map_err(|e| failed(e.to_string()))?;
    }
    child.wait().map_err(|e| failed(e.to_string()))?;
    Ok(())
}

/// Opens the AirDrop window for `paths`. Must run on the main thread.
pub fn airdrop(paths: &[PathBuf]) -> Result<(), ToolError> {
    let mtm = MainThreadMarker::new().ok_or_else(|| failed("not on the main thread"))?;
    let service = NSSharingService::sharingServiceNamed(unsafe { NSSharingServiceNameSendViaAirDrop })
        .ok_or_else(|| failed("AirDrop is not available"))?;
    let urls: Vec<Retained<NSURL>> = paths.iter().map(|p| url(p)).collect();
    let items = unsafe { Retained::cast_unchecked::<NSArray>(NSArray::from_retained_slice(&urls)) };
    unsafe {
        if !service.canPerformWithItems(Some(&items)) {
            return Err(failed("AirDrop can't send these items"));
        }
        // A menu bar app has to come forward for the AirDrop window to show.
        #[allow(deprecated)]
        NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
        service.performWithItems(&items);
    }
    Ok(())
}

/// Selects `path` in a Finder window.
pub fn reveal(path: &Path) {
    if let Err(e) = Command::new("/usr/bin/open").arg("-R").arg(path).spawn() {
        eprintln!("open -R {}: {e}", path.display());
    }
}

/// The Finder icon of a file or app as PNG data, `size` points square
/// (drawn at 2× for Retina).
pub fn icon_png(path: &Path, size: f64) -> Option<Vec<u8>> {
    let image = NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(&path.to_string_lossy()));
    let mut rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(size * 2.0, size * 2.0));
    let cg = unsafe { image.CGImageForProposedRect_context_hints(&mut rect, None, None) }?;
    let rep = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &cg);
    let data = unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }?;
    Some(data.to_vec())
}

/// Asks for one file or folder. Must run on the main thread (returns `None`
/// otherwise) and blocks until the panel closes.
pub fn choose_file_or_folder() -> Option<String> {
    let mtm = MainThreadMarker::new()?;
    let panel = NSOpenPanel::openPanel(mtm);
    panel.setCanChooseFiles(true);
    panel.setCanChooseDirectories(true);
    panel.setAllowsMultipleSelection(false);
    if panel.runModal() != NSModalResponseOK {
        return None;
    }
    Some(panel.URL()?.path()?.to_string())
}
