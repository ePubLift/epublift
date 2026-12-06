//! A book moved to the system's Trash (Recycle Bin on Windows), and put back.
//!
//! Never a lasting delete: the book can be taken out of the Trash by the
//! system, or put back by Undo. macOS asks `NSFileManager` (which says where
//! the book went, so Undo moves it back; asking Finder instead would make the
//! system ask the user to let ePubLift control Finder); Windows and Linux go
//! through the `trash` crate, whose list of trashed items Undo restores from.

use std::path::{Path, PathBuf};

/// A book in the Trash: where it came from (and on macOS, where it is now).
#[derive(Debug, Clone)]
pub struct Trashed {
    pub original: PathBuf,
    #[cfg(target_os = "macos")]
    at: PathBuf,
}

/// Move `path` to the Trash.
#[cfg(target_os = "macos")]
pub fn to_trash(path: &Path) -> Result<Trashed, String> {
    use objc2_foundation::{NSFileManager, NSString, NSURL};
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    let mut out = None;
    NSFileManager::defaultManager()
        .trashItemAtURL_resultingItemURL_error(&url, Some(&mut out))
        .map_err(|e| e.localizedDescription().to_string())?;
    let at = out
        .and_then(|u| u.path())
        .map(|p| PathBuf::from(p.to_string()))
        .ok_or_else(|| "the Trash did not say where the book went".to_string())?;
    Ok(Trashed {
        original: path.to_path_buf(),
        at,
    })
}

/// Move `path` to the Trash.
#[cfg(not(target_os = "macos"))]
pub fn to_trash(path: &Path) -> Result<Trashed, String> {
    trash::delete(path).map_err(|e| e.to_string())?;
    Ok(Trashed {
        original: path.to_path_buf(),
    })
}

/// Put a trashed book back where it was; refused when a file is there now.
pub fn put_back(t: &Trashed) -> Result<(), String> {
    if t.original.exists() {
        return Err(format!("{} exists", t.original.display()));
    }
    restore(t)
}

#[cfg(target_os = "macos")]
fn restore(t: &Trashed) -> Result<(), String> {
    std::fs::rename(&t.at, &t.original).map_err(|e| e.to_string())
}

#[cfg(not(target_os = "macos"))]
fn restore(t: &Trashed) -> Result<(), String> {
    // The newest item that came from this path.
    let item = trash::os_limited::list()
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter(|i| i.original_path() == t.original)
        .max_by_key(|i| i.time_deleted)
        .ok_or_else(|| "not in the Trash any more".to_string())?;
    trash::os_limited::restore_all([item]).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Moves a file of its own into the real Trash and back; run by hand
    // (`cargo test -p epublift-gui -- --ignored trash`).
    #[test]
    #[ignore]
    fn trash_and_put_back() {
        let dir = std::env::temp_dir().join(format!("epublift-trash-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("book.epub");
        std::fs::write(&f, b"not a book").unwrap();
        let t = to_trash(&f).unwrap();
        assert!(!f.exists());
        put_back(&t).unwrap();
        assert_eq!(std::fs::read(&f).unwrap(), b"not a book");
        // A file in its place is never written over; the trashed one is
        // then taken out of the Trash (moved back under another name, or
        // purged), so nothing is left in the user's Trash.
        let t = to_trash(&f).unwrap();
        std::fs::write(&f, b"new").unwrap();
        assert!(put_back(&t).is_err());
        assert_eq!(std::fs::read(&f).unwrap(), b"new");
        #[cfg(target_os = "macos")]
        {
            let moved = Trashed {
                original: dir.join("trashed.epub"),
                ..t
            };
            put_back(&moved).unwrap();
            assert_eq!(
                std::fs::read(dir.join("trashed.epub")).unwrap(),
                b"not a book"
            );
        }
        #[cfg(not(target_os = "macos"))]
        {
            let items: Vec<_> = trash::os_limited::list()
                .unwrap()
                .into_iter()
                .filter(|i| i.original_path() == t.original)
                .collect();
            trash::os_limited::purge_all(items).unwrap();
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
