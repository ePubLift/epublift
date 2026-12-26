//! Putting a downloaded update in place of the running app.
//!
//! The file was already checked against the app's Ed25519 key
//! (`update::fetch_verified`); this only unpacks it and swaps the app.
//!
//! macOS, the app bundle:
//!
//! 1. unpack the zip with `ditto` into a hidden folder beside the app;
//! 2. check that it holds `ePubLift.app` with this app's identifier and the
//!    offered version;
//! 3. rename the running app aside, rename the new one into its place (the
//!    running process keeps its files open, so this is safe on macOS), and put
//!    the old one back if the second rename fails;
//! 4. after the app quits, a small shell waits for it, deletes the old bundle
//!    and opens the new one.
//!
//! Windows and Linux, the one executable file:
//!
//! 1. take the executable out of the zip (Windows) or .tar.gz (Linux), from
//!    the folder the release workflow names `ePubLift-<version>-<platform>`
//!    (inside the signed file, so it vouches for version and platform);
//! 2. write it beside the app, rename the running one aside (Windows allows
//!    renaming a running program, not deleting it) and the new one into its
//!    place, putting the old one back if that fails;
//! 3. start the new one and quit. On Linux a small shell waits for this
//!    process, deletes the old file and starts the new one; on Windows the new
//!    one waits until it can delete the old file (it can once this process has
//!    ended) before it opens its window.
//!
//! The app can do this only when it runs from a folder it may write to, and
//! on macOS not from App Translocation (a quarantined app started where it was
//! downloaded runs from a read-only copy). Otherwise the update stays a
//! download. A development build (in Cargo's `debug` or `release` folder)
//! never replaces itself.
//!
//! From the Microsoft Store the app comes as an MSIX package: Windows keeps its
//! folder read-only and the Store updates it, so there the app never looks for
//! an update at all ([`from_store`]).

use semver::Version;
use std::path::{Path, PathBuf};

/// Why the app cannot replace itself.
#[derive(Debug, Clone, PartialEq)]
pub enum Why {
    /// Not the released app (a development run).
    Unsupported,
    /// macOS runs it from a read-only copy: the user has to move it to
    /// Applications first.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Translocated,
    /// The folder the app is in is not writable by this user.
    ReadOnly,
}

#[cfg(any(target_os = "macos", test))]
const BUNDLE_ID: &str = "com.github.epublift.desktop";
const STAGE: &str = ".ePubLift-update-";
const OLD: &str = ".ePubLift-old-";

/// The executable's name in the released Windows and Linux files.
#[cfg(any(not(target_os = "macos"), test))]
const EXE: &str = if cfg!(windows) {
    "ePubLift.exe"
} else {
    "epublift-gui"
};

/// Set on the new app by a Windows update: the old file, to be deleted once
/// the old app has ended.
#[cfg(windows)]
const UPDATED_FROM: &str = "EPUBLIFT_UPDATED_FROM";

/// Whether this is the Microsoft Store's app (an MSIX package), which the Store
/// updates. SPIKE_STORE shows its screens elsewhere (measurement).
pub fn from_store() -> bool {
    static STORE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *STORE.get_or_init(|| {
        std::env::var_os("SPIKE_STORE").is_some()
            || (cfg!(windows) && std::env::current_exe().is_ok_and(|exe| is_packaged(&exe)))
    })
}

/// Whether `exe` is in the root of an MSIX package, where Windows always keeps
/// the package's manifest. The released zip holds none.
fn is_packaged(exe: &Path) -> bool {
    exe.parent()
        .is_some_and(|dir| dir.join("AppxManifest.xml").is_file())
}

/// Whether `dir` takes a new file from this user.
fn writable(dir: &Path) -> bool {
    let probe = dir.join(format!("{STAGE}probe-{}", std::process::id()));
    match std::fs::create_dir(&probe) {
        Ok(()) => {
            let _ = std::fs::remove_dir(&probe);
            true
        }
        Err(_) => false,
    }
}

/// The app bundle that contains `exe` (`…/X.app/Contents/MacOS/exe`).
#[cfg(any(target_os = "macos", test))]
fn bundle_of(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let app = contents.parent()?;
    (macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && app.extension()? == "app")
        .then(|| app.to_path_buf())
}

/// The bundle to replace, or why there is none.
#[cfg(target_os = "macos")]
pub fn target() -> Result<PathBuf, Why> {
    let exe = std::env::current_exe().map_err(|_| Why::Unsupported)?;
    let bundle = bundle_of(&exe).ok_or(Why::Unsupported)?;
    if bundle.to_string_lossy().contains("/AppTranslocation/") {
        return Err(Why::Translocated);
    }
    let parent = bundle.parent().ok_or(Why::Unsupported)?;
    if writable(parent) {
        Ok(bundle)
    } else {
        Err(Why::ReadOnly)
    }
}

/// The executable to replace, or why there is none.
#[cfg(not(target_os = "macos"))]
pub fn target() -> Result<PathBuf, Why> {
    let exe = std::env::current_exe().map_err(|_| Why::Unsupported)?;
    exe_target(&exe)
}

/// `exe` when it is the released app in a folder this user may write to.
#[cfg(any(not(target_os = "macos"), test))]
fn exe_target(exe: &Path) -> Result<PathBuf, Why> {
    let named = exe
        .file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(EXE));
    let dir = exe.parent().ok_or(Why::Unsupported)?;
    // Cargo's own folders: a development build.
    let dev = dir
        .file_name()
        .is_some_and(|n| n == "debug" || n == "release");
    if !named || dev {
        return Err(Why::Unsupported);
    }
    if writable(dir) {
        Ok(exe.to_path_buf())
    } else {
        Err(Why::ReadOnly)
    }
}

/// The value after `<key>name</key>` in an Info.plist (XML form).
#[cfg(any(target_os = "macos", test))]
fn plist_string(plist: &str, name: &str) -> Option<String> {
    let at = plist.find(&format!("<key>{name}</key>"))?;
    let rest = &plist[at..];
    let open = rest.find("<string>")? + "<string>".len();
    let close = rest[open..].find("</string>")?;
    Some(rest[open..open + close].trim().to_string())
}

/// Whether `app` is ePubLift at `version`.
#[cfg(target_os = "macos")]
fn check_bundle(app: &Path, version: &Version) -> Result<(), String> {
    if !app.join("Contents/MacOS/epublift-gui").is_file() {
        return Err("the update holds no ePubLift app".into());
    }
    let plist = std::fs::read_to_string(app.join("Contents/Info.plist"))
        .map_err(|e| format!("the update's Info.plist: {e}"))?;
    if plist_string(&plist, "CFBundleIdentifier").as_deref() != Some(BUNDLE_ID) {
        return Err("the update is not ePubLift".into());
    }
    let v = version.to_string();
    if plist_string(&plist, "CFBundleShortVersionString").as_deref() != Some(v.as_str()) {
        return Err(format!("the update is not version {v}"));
    }
    Ok(())
}

/// Unpack `zip` (verified already) and put it in place of `bundle`. Returns
/// where the old app was moved; `relaunch` deletes it.
#[cfg(target_os = "macos")]
pub fn install(zip: &[u8], version: &Version, bundle: &Path) -> Result<PathBuf, String> {
    let parent = bundle.parent().ok_or("the app has no folder")?;
    let pid = std::process::id();
    let stage = parent.join(format!("{STAGE}{version}-{pid}"));
    let _ = std::fs::remove_dir_all(&stage);
    std::fs::create_dir(&stage).map_err(|e| e.to_string())?;
    let r = stage_and_swap(zip, version, bundle, parent, &stage, pid);
    let _ = std::fs::remove_dir_all(&stage);
    r
}

#[cfg(target_os = "macos")]
fn stage_and_swap(
    zip: &[u8],
    version: &Version,
    bundle: &Path,
    parent: &Path,
    stage: &Path,
    pid: u32,
) -> Result<PathBuf, String> {
    let file = stage.join("update.zip");
    std::fs::write(&file, zip).map_err(|e| e.to_string())?;
    let out = stage.join("x");
    let st = std::process::Command::new("/usr/bin/ditto")
        .args(["-x", "-k"])
        .arg(&file)
        .arg(&out)
        .status()
        .map_err(|e| format!("ditto: {e}"))?;
    if !st.success() {
        return Err("the update could not be unpacked".into());
    }
    let new = out.join("ePubLift.app");
    check_bundle(&new, version)?;
    let old = parent.join(format!("{OLD}{pid}.app"));
    let _ = std::fs::remove_dir_all(&old);
    std::fs::rename(bundle, &old).map_err(|e| e.to_string())?;
    if let Err(e) = std::fs::rename(&new, bundle) {
        // Put the running app back where it was.
        let _ = std::fs::rename(&old, bundle);
        return Err(e.to_string());
    }
    Ok(old)
}

/// Once this process has quit: delete `old` and open `bundle`.
#[cfg(target_os = "macos")]
pub fn relaunch(bundle: &Path, old: &Path) -> std::io::Result<()> {
    use std::process::{Command, Stdio};
    Command::new("/bin/sh")
        .arg("-c")
        .arg(
            r#"while /bin/kill -0 "$0" 2>/dev/null; do /bin/sleep 0.2; done
/bin/rm -rf "$1"
/usr/bin/open "$2""#,
        )
        .arg(std::process::id().to_string())
        .arg(old)
        .arg(bundle)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
}

/// At start: remove what an interrupted update left beside the app.
#[cfg(target_os = "macos")]
pub fn cleanup() {
    let Ok(bundle) = target() else { return };
    let Some(parent) = bundle.parent() else {
        return;
    };
    let Ok(dir) = std::fs::read_dir(parent) else {
        return;
    };
    for e in dir.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with(STAGE) || (name.starts_with(OLD) && name.ends_with(".app")) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// Unpack `data` (verified already) and put its executable in place of
/// `exe`. Returns where the old one was moved; `relaunch` deletes it.
#[cfg(not(target_os = "macos"))]
pub fn install(data: &[u8], version: &Version, exe: &Path) -> Result<PathBuf, String> {
    let inner = format!("ePubLift-{version}-{}/{EXE}", crate::update::platform());
    #[cfg(windows)]
    let new = from_zip(data, &inner)?;
    #[cfg(not(windows))]
    let new = from_tar_gz(data, &inner)?;
    swap(exe, &new, std::process::id())
}

/// The file at `inner` in a zip.
#[cfg(any(windows, test))]
fn from_zip(data: &[u8], inner: &str) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(data))
        .map_err(|_| "the update could not be unpacked".to_string())?;
    let mut f = z
        .by_name(inner)
        .map_err(|_| format!("the update holds no {inner}"))?;
    let mut out = Vec::with_capacity(f.size() as usize);
    f.read_to_end(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

/// The file at `inner` in a .tar.gz.
#[cfg(any(target_os = "linux", test))]
fn from_tar_gz(data: &[u8], inner: &str) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let gz = flate2::read::GzDecoder::new(data);
    let mut tar = tar::Archive::new(gz);
    let bad = |_| "the update could not be unpacked".to_string();
    for entry in tar.entries().map_err(bad)? {
        let mut e = entry.map_err(bad)?;
        let path = e.path().map_err(bad)?.to_string_lossy().into_owned();
        if path.trim_start_matches("./") == inner && e.header().entry_type().is_file() {
            let mut out = Vec::new();
            e.read_to_end(&mut out).map_err(|e| e.to_string())?;
            return Ok(out);
        }
    }
    Err(format!("the update holds no {inner}"))
}

/// Write `new` beside `exe` and swap the two: `exe` is the new program
/// afterwards, and the old one is at the returned path.
#[cfg(any(not(target_os = "macos"), test))]
fn swap(exe: &Path, new: &[u8], pid: u32) -> Result<PathBuf, String> {
    if new.is_empty() {
        return Err("the update's program is empty".into());
    }
    let dir = exe.parent().ok_or("the app has no folder")?;
    let ext = exe
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let stage = dir.join(format!("{STAGE}{pid}{ext}"));
    let old = dir.join(format!("{OLD}{pid}{ext}"));
    let _ = std::fs::remove_file(&stage);
    std::fs::write(&stage, new).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Err(e) = std::fs::set_permissions(&stage, std::fs::Permissions::from_mode(0o755)) {
            let _ = std::fs::remove_file(&stage);
            return Err(e.to_string());
        }
    }
    let _ = std::fs::remove_file(&old);
    if let Err(e) = std::fs::rename(exe, &old) {
        let _ = std::fs::remove_file(&stage);
        return Err(e.to_string());
    }
    if let Err(e) = std::fs::rename(&stage, exe) {
        // Put the running program back where it was.
        let _ = std::fs::rename(&old, exe);
        let _ = std::fs::remove_file(&stage);
        return Err(e.to_string());
    }
    Ok(old)
}

/// Once this process has quit: delete `old` and start `exe`.
#[cfg(all(unix, not(target_os = "macos")))]
pub fn relaunch(exe: &Path, old: &Path) -> std::io::Result<()> {
    use std::process::{Command, Stdio};
    Command::new("/bin/sh")
        .arg("-c")
        .arg(
            r#"while kill -0 "$0" 2>/dev/null; do sleep 0.2; done
rm -f "$1"
exec "$2""#,
        )
        .arg(std::process::id().to_string())
        .arg(old)
        .arg(exe)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
}

/// Start `exe` now; it waits for this process to end (`after_update`).
#[cfg(windows)]
pub fn relaunch(exe: &Path, old: &Path) -> std::io::Result<()> {
    use std::process::{Command, Stdio};
    Command::new(exe)
        .env(UPDATED_FROM, old)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
}

/// At the very start of a Windows app started by an update: wait (up to 15
/// seconds) until the old app has ended, which is when its file can be
/// deleted, so the two never run at once.
#[cfg(windows)]
pub fn after_update() {
    let Some(old) = std::env::var_os(UPDATED_FROM) else {
        return;
    };
    let old = PathBuf::from(old);
    let name_ok = old
        .file_name()
        .is_some_and(|n| n.to_string_lossy().starts_with(OLD));
    if !name_ok {
        return;
    }
    for _ in 0..75 {
        match std::fs::remove_file(&old) {
            Ok(()) => return,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(200)),
        }
    }
}

/// At start: remove what an interrupted update left beside the app.
#[cfg(not(target_os = "macos"))]
pub fn cleanup() {
    let Ok(exe) = target() else { return };
    let Some(dir) = exe.parent() else { return };
    clean_dir(dir);
}

/// Delete the staged and old programs an update left in `dir`.
#[cfg(any(not(target_os = "macos"), test))]
fn clean_dir(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if (name.starts_with(STAGE) || name.starts_with(OLD))
            && e.file_type().is_ok_and(|t| t.is_file())
        {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("epl-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A zip as the release workflow's 7z makes it.
    fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        use std::io::Write;
        let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, data) in files {
            w.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            w.write_all(data).unwrap();
        }
        w.finish().unwrap().into_inner()
    }

    /// A .tar.gz as the release workflow's `tar -czf` makes it, a folder
    /// entry first.
    fn tar_gz_of(dir: &str, files: &[(&str, &[u8])]) -> Vec<u8> {
        let gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        let mut b = tar::Builder::new(gz);
        let mut h = tar::Header::new_gnu();
        h.set_entry_type(tar::EntryType::Directory);
        h.set_size(0);
        h.set_mode(0o755);
        h.set_cksum();
        b.append_data(&mut h, format!("{dir}/"), std::io::empty())
            .unwrap();
        for (name, data) in files {
            let mut h = tar::Header::new_gnu();
            h.set_size(data.len() as u64);
            h.set_mode(0o755);
            h.set_cksum();
            b.append_data(&mut h, name, *data).unwrap();
        }
        b.into_inner().unwrap().finish().unwrap()
    }

    #[test]
    fn the_program_is_taken_from_its_versioned_folder() {
        let inner = "ePubLift-0.6.0-windows-x64/ePubLift.exe";
        let z = zip_of(&[
            ("ePubLift-0.6.0-windows-x64/LICENSE", b"AGPL"),
            (inner, b"new program"),
        ]);
        assert_eq!(from_zip(&z, inner).unwrap(), b"new program");
        // Another version or platform is not taken.
        assert!(from_zip(&z, "ePubLift-0.6.1-windows-x64/ePubLift.exe").is_err());
        assert!(from_zip(b"not a zip", inner).is_err());

        let inner = "ePubLift-0.6.0-linux-x64/epublift-gui";
        let t = tar_gz_of(
            "ePubLift-0.6.0-linux-x64",
            &[
                (inner, b"new program"),
                ("ePubLift-0.6.0-linux-x64/LICENSE", b"AGPL"),
            ],
        );
        assert_eq!(from_tar_gz(&t, inner).unwrap(), b"new program");
        assert!(from_tar_gz(&t, "ePubLift-0.6.0-linux-arm64/epublift-gui").is_err());
        assert!(from_tar_gz(b"not gzip", inner).is_err());
    }

    #[test]
    fn a_program_is_swapped_and_the_leftovers_cleaned() {
        let dir = scratch("swap");
        let exe = dir.join(EXE);
        std::fs::write(&exe, "old program").unwrap();
        std::fs::write(dir.join("LICENSE"), "AGPL").unwrap();

        // Nothing to put in place: refused, the program untouched.
        assert!(swap(&exe, b"", 7).is_err());
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "old program");

        let old = swap(&exe, b"new program", 7).unwrap();
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "new program");
        assert_eq!(std::fs::read_to_string(&old).unwrap(), "old program");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&exe).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o755);
        }
        // Only the old program is left beside it, and cleanup takes it.
        std::fs::write(dir.join(format!("{STAGE}9")), "half written").unwrap();
        clean_dir(&dir);
        let mut left: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        let mut want = vec!["LICENSE".to_string(), EXE.to_string()];
        want.sort();
        assert_eq!(left, want);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn only_the_released_program_replaces_itself() {
        let dir = scratch("target").join("ePubLift-0.6.0-linux-x64");
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join(EXE);
        assert_eq!(exe_target(&exe), Ok(exe.clone()));
        // A development build, or another program.
        let dev = scratch("dev").join("release");
        std::fs::create_dir_all(&dev).unwrap();
        assert_eq!(exe_target(&dev.join(EXE)), Err(Why::Unsupported));
        assert_eq!(exe_target(&dir.join("other")), Err(Why::Unsupported));
        // A folder this user cannot write to.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
            let r = exe_target(&exe);
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
            assert_eq!(r, Err(Why::ReadOnly));
        }
        std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
        std::fs::remove_dir_all(dev.parent().unwrap()).unwrap();
    }

    #[test]
    fn the_bundle_is_three_folders_up() {
        assert_eq!(
            bundle_of(Path::new(
                "/Applications/ePubLift.app/Contents/MacOS/epublift-gui"
            )),
            Some(PathBuf::from("/Applications/ePubLift.app"))
        );
        assert_eq!(bundle_of(Path::new("/x/target/release/epublift-gui")), None);
    }

    #[test]
    fn plist_values_read() {
        let p = "<dict>\n  <key>CFBundleIdentifier</key><string>com.github.epublift.desktop</string>\n  <key>CFBundleShortVersionString</key>\n  <string>0.2.4</string>\n</dict>";
        assert_eq!(
            plist_string(p, "CFBundleIdentifier").as_deref(),
            Some(BUNDLE_ID)
        );
        assert_eq!(
            plist_string(p, "CFBundleShortVersionString").as_deref(),
            Some("0.2.4")
        );
        assert_eq!(plist_string(p, "CFBundleName"), None);
    }

    /// A real swap in a temporary folder, with a zip made by `ditto` as the
    /// release workflow makes it.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_bundle_is_swapped_and_a_wrong_one_refused() {
        let root = std::env::temp_dir().join(format!("epl-install-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let make = |dir: &Path, version: &str, id: &str| {
            let app = dir.join("ePubLift.app");
            std::fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
            std::fs::write(app.join("Contents/MacOS/epublift-gui"), version).unwrap();
            std::fs::write(
                app.join("Contents/Info.plist"),
                format!("<dict><key>CFBundleIdentifier</key><string>{id}</string><key>CFBundleShortVersionString</key><string>{version}</string></dict>"),
            )
            .unwrap();
            let zip = dir.join("u.zip");
            assert!(
                std::process::Command::new("/usr/bin/ditto")
                    .args(["-c", "-k", "--keepParent"])
                    .arg(&app)
                    .arg(&zip)
                    .status()
                    .unwrap()
                    .success()
            );
            std::fs::read(&zip).unwrap()
        };
        let installed = root.join("Applications");
        std::fs::create_dir_all(&installed).unwrap();
        let src = root.join("src");
        std::fs::create_dir_all(&src).unwrap();
        make(&installed, "0.2.3", BUNDLE_ID);
        std::fs::remove_file(installed.join("u.zip")).unwrap();
        let bundle = installed.join("ePubLift.app");
        let v = Version::parse("0.2.4").unwrap();

        // Another app, or another version: refused, the old app untouched.
        let other = make(&src, "0.2.4", "org.example.other");
        assert!(install(&other, &v, &bundle).is_err());
        let older = make(&src, "0.2.2", BUNDLE_ID);
        assert!(install(&older, &v, &bundle).is_err());
        assert_eq!(
            std::fs::read_to_string(bundle.join("Contents/MacOS/epublift-gui")).unwrap(),
            "0.2.3"
        );

        let good = make(&src, "0.2.4", BUNDLE_ID);
        let old = install(&good, &v, &bundle).unwrap();
        assert_eq!(
            std::fs::read_to_string(bundle.join("Contents/MacOS/epublift-gui")).unwrap(),
            "0.2.4"
        );
        assert_eq!(
            std::fs::read_to_string(old.join("Contents/MacOS/epublift-gui")).unwrap(),
            "0.2.3"
        );
        // Nothing staged is left behind.
        let left: Vec<_> = std::fs::read_dir(&installed)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with(STAGE))
            .collect();
        assert!(left.is_empty(), "{left:?}");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_package_is_told_by_the_manifest_beside_the_program() {
        let d = std::env::temp_dir().join(format!("epl-msix-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let exe = d.join("ePubLift.exe");
        assert!(!is_packaged(&exe));
        std::fs::write(d.join("AppxManifest.xml"), b"<Package/>").unwrap();
        assert!(is_packaged(&exe));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
