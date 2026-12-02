//! A result waiting for the user's decision (Repair's and Optimize's preview):
//! a file in the system's temporary folder, deleted when it is dropped
//! (Cancel, another book opened, the app closed), or moved into place by
//! [`TempBook::save`].

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug)]
pub struct TempBook {
    path: Option<PathBuf>,
}

static NEXT: AtomicUsize = AtomicUsize::new(0);

impl TempBook {
    /// A fresh path in the temporary folder; nothing is created yet.
    pub fn new() -> Self {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("epublift-preview-{}-{n}.epub", std::process::id()));
        TempBook { path: Some(path) }
    }

    pub fn path(&self) -> &Path {
        self.path.as_deref().expect("not saved yet")
    }

    /// Put the preview at `dest` (a new file or the book itself), whole or not
    /// at all: renamed, or, across disks, copied beside `dest` and renamed.
    pub fn save(mut self, dest: &Path) -> Result<(), String> {
        let src = self.path.take().expect("not saved yet");
        if std::fs::rename(&src, dest).is_ok() {
            return Ok(());
        }
        let name = dest
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let dir = dest.parent().map(Path::to_path_buf).unwrap_or_default();
        let beside = (1..)
            .map(|n| dir.join(format!(".{name}.epublift-{n}.tmp.epub")))
            .find(|p| !p.exists())
            .expect("a free name");
        let r = std::fs::copy(&src, &beside)
            .and_then(|_| std::fs::rename(&beside, dest))
            .map_err(|e| e.to_string());
        if r.is_err() {
            let _ = std::fs::remove_file(&beside);
        }
        let _ = std::fs::remove_file(&src);
        r
    }
}

/// Delete the previews earlier runs left behind: a quit that skips the
/// app's exit hook (Cmd+Q on macOS can) leaves them in the temporary folder.
/// A file whose process still runs (a second window) is left alone.
pub fn sweep_stale() -> usize {
    let me = std::process::id();
    let Ok(dir) = std::fs::read_dir(std::env::temp_dir()) else {
        return 0;
    };
    let mut n = 0;
    for e in dir.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Some(pid) = name
            .strip_prefix("epublift-preview-")
            .and_then(|r| r.split('-').next())
            .and_then(|p| p.parse::<u32>().ok())
        else {
            continue;
        };
        if pid != me && !alive(pid) && std::fs::remove_file(e.path()).is_ok() {
            n += 1;
        }
    }
    n
}

/// A helper process without a console window of its own: on Windows a GUI
/// app has no console, so each console program would flash one up.
pub fn no_window(c: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW
        c.creation_flags(0x0800_0000);
    }
    c
}

/// Whether process `pid` runs: `kill -0` on Unix, `tasklist` on Windows.
fn alive(pid: u32) -> bool {
    use std::process::{Command, Stdio};
    if cfg!(windows) {
        no_window(&mut Command::new("tasklist"))
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).contains(&pid.to_string()))
            .unwrap_or(true)
    } else {
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(true)
    }
}

impl Drop for TempBook {
    fn drop(&mut self) {
        if let Some(p) = &self.path {
            let _ = std::fs::remove_file(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previews_of_ended_runs_are_swept_others_kept() {
        let mine = TempBook::new();
        std::fs::write(mine.path(), b"x").unwrap();
        // A pid no process has (above the usual limits).
        let gone = std::env::temp_dir().join("epublift-preview-4194000-0.epub");
        std::fs::write(&gone, b"x").unwrap();
        sweep_stale();
        assert!(!gone.exists());
        assert!(mine.path().exists());
    }

    #[test]
    fn dropped_is_deleted_saved_is_moved() {
        let t = TempBook::new();
        let p = t.path().to_path_buf();
        std::fs::write(&p, b"x").unwrap();
        drop(t);
        assert!(!p.exists());

        let d = std::env::temp_dir().join(format!("epublift-gui-temp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let t = TempBook::new();
        let p = t.path().to_path_buf();
        std::fs::write(&p, b"book").unwrap();
        let dest = d.join("out.epub");
        t.save(&dest).unwrap();
        assert!(!p.exists());
        assert_eq!(std::fs::read(&dest).unwrap(), b"book");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
