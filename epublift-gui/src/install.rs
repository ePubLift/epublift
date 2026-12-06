//! Putting a downloaded update in place of the running app (macOS).
//!
//! The file was already checked against the app's Ed25519 key
//! (`update::fetch_verified`); this only unpacks it and swaps the app bundle:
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
//! The app can do this only when it runs from a bundle in a folder it may
//! write to, and not from App Translocation (a quarantined app started where
//! it was downloaded runs from a read-only copy). Otherwise the update stays a
//! download, as on Windows and Linux for now.

use semver::Version;
use std::path::{Path, PathBuf};

/// Why the app cannot replace itself.
#[derive(Debug, Clone, PartialEq)]
pub enum Why {
    /// Not macOS, or not started from an app bundle (a development run).
    Unsupported,
    /// macOS runs it from a read-only copy: the user has to move it to
    /// Applications first.
    Translocated,
    /// The folder the app is in is not writable by this user.
    ReadOnly,
}

const BUNDLE_ID: &str = "com.github.epublift.desktop";
const STAGE: &str = ".ePubLift-update-";
const OLD: &str = ".ePubLift-old-";

/// The app bundle that contains `exe` (`…/X.app/Contents/MacOS/exe`).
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
pub fn target() -> Result<PathBuf, Why> {
    if !cfg!(target_os = "macos") {
        return Err(Why::Unsupported);
    }
    let exe = std::env::current_exe().map_err(|_| Why::Unsupported)?;
    let bundle = bundle_of(&exe).ok_or(Why::Unsupported)?;
    if bundle.to_string_lossy().contains("/AppTranslocation/") {
        return Err(Why::Translocated);
    }
    let parent = bundle.parent().ok_or(Why::Unsupported)?;
    let probe = parent.join(format!("{STAGE}probe-{}", std::process::id()));
    match std::fs::create_dir(&probe) {
        Ok(()) => {
            let _ = std::fs::remove_dir(&probe);
            Ok(bundle)
        }
        Err(_) => Err(Why::ReadOnly),
    }
}

/// The value after `<key>name</key>` in an Info.plist (XML form).
fn plist_string(plist: &str, name: &str) -> Option<String> {
    let at = plist.find(&format!("<key>{name}</key>"))?;
    let rest = &plist[at..];
    let open = rest.find("<string>")? + "<string>".len();
    let close = rest[open..].find("</string>")?;
    Some(rest[open..open + close].trim().to_string())
}

/// Whether `app` is ePubLift at `version`.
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
