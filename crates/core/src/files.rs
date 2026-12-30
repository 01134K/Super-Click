//! Naming and ordering of the files the file tools read and write.

use std::cmp::Ordering;

use serde::Serialize;

/// Why a file tool could not run; shown in the HUD.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "error", rename_all = "snake_case")]
pub enum ToolError {
    /// Finder is not the front app, so there is no file selection to use.
    NotFinder,
    NoSelection,
    /// macOS refused to let Super-Click ask Finder for its selection.
    FinderAccess,
    /// None of the selected files is an image or PDF.
    NoImages,
    Failed { message: String },
}

/// Compares file names the way Finder sorts them: case-insensitively, with
/// runs of digits compared as numbers ("IMG_2" before "IMG_10").
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let take = |it: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut digits = String::new();
                    while let Some(c) = it.next_if(char::is_ascii_digit) {
                        digits.push(c);
                    }
                    digits
                };
                let (x, y) = (take(&mut a), take(&mut b));
                let (xt, yt) = (x.trim_start_matches('0'), y.trim_start_matches('0'));
                let order = xt.len().cmp(&yt.len()).then_with(|| xt.cmp(yt)).then_with(|| x.len().cmp(&y.len()));
                if order != Ordering::Equal {
                    return order;
                }
            }
            (Some(x), Some(y)) => {
                let order = x.to_lowercase().cmp(y.to_lowercase());
                if order != Ordering::Equal {
                    return order;
                }
                a.next();
                b.next();
            }
        }
    }
}

/// `"Scan.pdf"`, then `"Scan 2.pdf"`, `"Scan 3.pdf"`… for `attempt` 1, 2, 3…
/// Used to find a name that does not overwrite an existing file.
pub fn numbered_name(stem: &str, extension: &str, attempt: u32) -> String {
    if attempt <= 1 {
        format!("{stem}.{extension}")
    } else {
        format!("{stem} {attempt}.{extension}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_sort_by_value() {
        let mut names = vec!["IMG_10.jpg", "img_2.jpg", "IMG_1.jpg", "IMG_02.jpg", "Cover.png"];
        names.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(names, vec!["Cover.png", "IMG_1.jpg", "img_2.jpg", "IMG_02.jpg", "IMG_10.jpg"]);
    }

    #[test]
    fn prefix_sorts_first() {
        assert_eq!(natural_cmp("Page", "Page 1"), Ordering::Less);
        assert_eq!(natural_cmp("a", "A"), Ordering::Equal);
    }

    #[test]
    fn numbered_names() {
        assert_eq!(numbered_name("Scan", "pdf", 1), "Scan.pdf");
        assert_eq!(numbered_name("Scan", "pdf", 3), "Scan 3.pdf");
    }
}
