//! Updates: is there a newer desktop app, and getting it when the user asks.
//!
//! The app reads the repository's release list on GitHub (one request, no
//! book and nothing personal in it), keeps the `gui-v*` releases, and offers
//! the newest one above its own version on the user's channel: stable
//! releases only, or pre-releases too (beta). A 0.x or pre-release build
//! follows beta unless Settings says otherwise.
//!
//! A download is offered only with a signature that holds against the
//! public key built into the app (Ed25519; the private key is a release
//! secret, never in the repository). On macOS, when the app can replace
//! itself, the verified file is put in place of the app and the app starts
//! again (`install.rs`); otherwise the file goes to Downloads and is shown
//! there, and the user replaces the app.

use semver::Version;
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// The release list: newest first, every component's releases mixed.
/// The release list, newest first, read a page at a time (`&page=N` follows):
/// a page of 20 is about 0.4 MB with the notes, 100 releases are 2 MB.
pub const RELEASES_URL: &str =
    "https://api.github.com/repos/ePubLift/epublift/releases?per_page=20";
const PAGE: usize = 20;
/// Pages read at most (100 releases, the CLI's and the web's included).
const MAX_PAGES: u32 = 5;

/// The public half of the release signing key (32 bytes, hex; made
/// 2026-12-02). The private half is the repository secret GUI_SIGNING_KEY;
/// the release workflow checks every signature against this before it
/// publishes. A new key needs a release that carries it.
pub const PUBLIC_KEY_HEX: &str = "b39584ae63c064ccdcd714b3dd2549d58d13ec22a63b842ee5c23ad381a58d46";

/// The largest download taken (the macOS app is about 34 MB).
const MAX_DOWNLOAD: usize = 200 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Channel {
    Stable,
    Beta,
}

/// The channel a Settings value means (0: by this build).
pub fn channel(setting: usize) -> Channel {
    match setting {
        1 => Channel::Stable,
        2 => Channel::Beta,
        _ => {
            let v = current();
            if v.major == 0 || !v.pre.is_empty() {
                Channel::Beta
            } else {
                Channel::Stable
            }
        }
    }
}

pub fn current() -> Version {
    Version::parse(env!("CARGO_PKG_VERSION")).expect("the crate's version is semver")
}

#[derive(Debug, Clone, Deserialize)]
pub struct Release {
    pub tag_name: String,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub html_url: String,
    #[serde(default)]
    pub assets: Vec<Asset>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Asset {
    pub name: String,
    #[serde(default)]
    pub size: u64,
    pub browser_download_url: String,
}

/// A newer release for the user.
#[derive(Debug, Clone)]
pub struct Offer {
    pub version: Version,
    pub beta: bool,
    /// The release notes (the changelog's section), as GitHub has them.
    pub notes: String,
    pub page: String,
    /// This platform's file and its signature, when the release has both.
    pub file: Option<(Asset, Asset)>,
}

/// This platform's part of a release file name (`ePubLift-0.2.0-<it>.zip`).
pub fn platform() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos-universal"
    } else if cfg!(target_os = "windows") {
        if cfg!(target_arch = "aarch64") {
            "windows-arm64"
        } else {
            "windows-x64"
        }
    } else if cfg!(target_arch = "aarch64") {
        "linux-arm64"
    } else {
        "linux-x64"
    }
}

pub fn parse(json: &str) -> Result<Vec<Release>, String> {
    serde_json::from_str(json).map_err(|e| format!("the release list could not be read: {e}"))
}

/// The newest desktop release above `current` on `channel`, unless it is the
/// one the user skipped.
pub fn pick(
    releases: &[Release],
    current: &Version,
    channel: Channel,
    skipped: &str,
    platform: &str,
) -> Option<Offer> {
    let best = releases
        .iter()
        .filter(|r| !r.draft && (channel == Channel::Beta || !r.prerelease))
        .filter_map(|r| {
            let v = Version::parse(r.tag_name.strip_prefix("gui-v")?).ok()?;
            Some((v, r))
        })
        .filter(|(v, _)| v > current)
        .max_by(|a, b| a.0.cmp(&b.0))?;
    let (version, r) = best;
    if version.to_string() == skipped {
        return None;
    }
    let file = r
        .assets
        .iter()
        .find(|a| {
            a.name.contains(&format!("-{platform}."))
                && !a.name.ends_with(".sha256")
                && !a.name.ends_with(".sig")
        })
        .and_then(|f| {
            let sig = r
                .assets
                .iter()
                .find(|a| a.name == format!("{}.sig", f.name))?;
            Some((f.clone(), sig.clone()))
        });
    Some(Offer {
        version,
        beta: r.prerelease,
        notes: r.body.clone().unwrap_or_default().replace("\r\n", "\n"),
        page: r.html_url.clone(),
        file,
    })
}

/// Whether the check is due: 0 at every start, 1 daily, 2 weekly, 3 never.
pub fn due(setting: usize, last: u64, now: u64) -> bool {
    match setting {
        0 => true,
        1 => now.saturating_sub(last) >= 24 * 3600,
        2 => now.saturating_sub(last) >= 7 * 24 * 3600,
        _ => false,
    }
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

/// Whether `sig` (64 bytes, raw or hex) is the key's signature on `data`.
pub fn verify(data: &[u8], sig: &[u8], key_hex: &str) -> bool {
    let Some(key) = unhex(key_hex).and_then(|k| <[u8; 32]>::try_from(k).ok()) else {
        return false;
    };
    let Ok(key) = ed25519_dalek::VerifyingKey::from_bytes(&key) else {
        return false;
    };
    let raw = if sig.len() == 64 {
        sig.to_vec()
    } else {
        match std::str::from_utf8(sig).ok().and_then(unhex) {
            Some(b) => b,
            None => return false,
        }
    };
    let Ok(sig) = ed25519_dalek::Signature::from_slice(&raw) else {
        return false;
    };
    key.verify_strict(data, &sig).is_ok()
}

/// Read pages from the newest until one holds a desktop release that answers:
/// one on `channel`, or one not newer than `current` (everything after it is
/// older). The CLI and the web release more often, so the newest desktop
/// release may be a few pages down; it is never more than `MAX_PAGES`.
fn collect(
    mut page: impl FnMut(u32) -> Result<Vec<Release>, String>,
    current: &Version,
    channel: Channel,
) -> Result<Vec<Release>, String> {
    let mut all = Vec::new();
    for n in 1..=MAX_PAGES {
        let got = page(n)?;
        let short = got.len() < PAGE;
        let found = got.iter().any(|r| {
            let Some(v) = r
                .tag_name
                .strip_prefix("gui-v")
                .and_then(|t| Version::parse(t).ok())
            else {
                return false;
            };
            !r.draft && ((channel == Channel::Beta || !r.prerelease) || v <= *current)
        });
        all.extend(got);
        if found || short {
            break;
        }
    }
    Ok(all)
}

/// Read the release list as far as `current` on `channel` needs
/// (SPIKE_UPDATE_JSON=<file> reads a file instead).
pub fn fetch_releases(current: &Version, channel: Channel) -> Result<Vec<Release>, String> {
    if let Some(f) = std::env::var_os("SPIKE_UPDATE_JSON") {
        let s = std::fs::read_to_string(f).map_err(|e| e.to_string())?;
        return parse(&s);
    }
    use epublift::enrich::Http;
    let http = epublift::http::RustlsHttp::new().map_err(|e| format!("{e:#}"))?;
    collect(
        |n| {
            parse(
                &http
                    .get(&format!("{RELEASES_URL}&page={n}"))
                    .map_err(|e| format!("{e:#}"))?,
            )
        },
        current,
        channel,
    )
}

/// Check now: the offer, or None when this is the newest.
pub fn check(setting: usize, skipped: &str) -> Result<Option<Offer>, String> {
    let releases = fetch_releases(&current(), channel(setting))?;
    Ok(pick(
        &releases,
        &current(),
        channel(setting),
        skipped,
        platform(),
    ))
}

/// Save `data` as `name` in `dir`, numbered when the name is taken.
pub fn save_new(dir: &Path, name: &str, data: &[u8]) -> Result<PathBuf, String> {
    // The ending stays whole: `x-2.zip`, `x-2.tar.gz` (versions have dots).
    let cut = if name.ends_with(".tar.gz") {
        Some(name.len() - ".tar.gz".len())
    } else {
        name.rfind('.')
    };
    let (stem, ext) = match cut {
        Some(i) => (&name[..i], &name[i..]),
        None => (name, ""),
    };
    let dest = (1..)
        .map(|n| {
            dir.join(if n == 1 {
                name.to_string()
            } else {
                format!("{stem}-{n}{ext}")
            })
        })
        .find(|p| !p.exists())
        .expect("a free name");
    std::fs::write(&dest, data).map_err(|e| e.to_string())?;
    Ok(dest)
}

/// The user's Downloads folder (the home folder when there is none).
pub fn downloads_dir() -> PathBuf {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let d = home.join("Downloads");
    if d.is_dir() { d } else { home }
}

/// Why a download gave nothing.
#[derive(Debug, Clone, PartialEq)]
pub enum DlError {
    /// No signed file for this computer (or no key in this build).
    NoFile,
    /// The signature does not hold: the file was not saved.
    BadSignature,
    /// The network or the disk (as the system says it).
    Other(String),
}

/// Whether this build can offer the offer's file at all.
pub fn downloadable(offer: &Offer) -> bool {
    offer.file.is_some() && !key().is_empty()
}

/// Download the offer's file and signature, check the signature, and only
/// then write the file to `dir`. A file that does not verify is never
/// written.
pub fn download(offer: &Offer, dir: &Path, key_hex: &str) -> Result<PathBuf, DlError> {
    let (data, name) = fetch_verified(offer, key_hex)?;
    save_new(dir, &name, &data).map_err(DlError::Other)
}

/// Download the offer's file and signature and return the file (and its name)
/// only when the signature holds.
pub fn fetch_verified(offer: &Offer, key_hex: &str) -> Result<(Vec<u8>, String), DlError> {
    let Some((file, sig)) = &offer.file else {
        return Err(DlError::NoFile);
    };
    if key_hex.is_empty() {
        return Err(DlError::NoFile);
    }
    if file.size > MAX_DOWNLOAD as u64 {
        return Err(DlError::Other(format!(
            "{} bytes is more than this app takes",
            file.size
        )));
    }
    let http = epublift::http::RustlsHttp::new().map_err(|e| DlError::Other(format!("{e:#}")))?;
    let s = fetch(&http, &sig.browser_download_url, 4096)?;
    let data = fetch(&http, &file.browser_download_url, MAX_DOWNLOAD)?;
    if !verify(&data, &s, key_hex) {
        return Err(DlError::BadSignature);
    }
    Ok((data, file.name.clone()))
}

/// One HTTPS GET (a debug build also reads `file://`, for tests).
fn fetch(http: &epublift::http::RustlsHttp, url: &str, max: usize) -> Result<Vec<u8>, DlError> {
    #[cfg(debug_assertions)]
    if let Some(p) = url.strip_prefix("file://") {
        return std::fs::read(p).map_err(|e| DlError::Other(e.to_string()));
    }
    http.get_bytes_max(url, max)
        .map_err(|e| DlError::Other(format!("{e:#}")))
}

/// Verify, then save (what `download` does after fetching), for the tests.
#[cfg(test)]
fn finish(
    data: &[u8],
    sig: &[u8],
    name: &str,
    dir: &Path,
    key_hex: &str,
) -> Result<PathBuf, DlError> {
    if !verify(data, sig, key_hex) {
        return Err(DlError::BadSignature);
    }
    save_new(dir, name, data).map_err(DlError::Other)
}

/// The key to check downloads with: the built-in one (a debug build reads
/// SPIKE_UPDATE_KEY for tests; a release build never does).
pub fn key() -> String {
    #[cfg(debug_assertions)]
    if let Ok(k) = std::env::var("SPIKE_UPDATE_KEY") {
        return k;
    }
    PUBLIC_KEY_HEX.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::Signer;

    fn rel(tag: &str, pre: bool, assets: &[&str]) -> Release {
        Release {
            tag_name: tag.into(),
            prerelease: pre,
            draft: false,
            body: Some(format!("notes for {tag}")),
            html_url: format!("https://example.invalid/{tag}"),
            assets: assets
                .iter()
                .map(|n| Asset {
                    name: n.to_string(),
                    size: 1,
                    browser_download_url: format!("https://example.invalid/{n}"),
                })
                .collect(),
        }
    }

    fn list() -> Vec<Release> {
        vec![
            rel("cli-v9.0.0", false, &[]),
            rel(
                "gui-v0.3.0",
                true,
                &[
                    "ePubLift-0.3.0-macos-universal.zip",
                    "ePubLift-0.3.0-macos-universal.zip.sig",
                    "ePubLift-0.3.0-macos-universal.zip.sha256",
                    "ePubLift-0.3.0-windows-x64.zip",
                ],
            ),
            rel("gui-v0.2.0", false, &["ePubLift-0.2.0-macos-universal.zip"]),
            rel("gui-v0.1.0", true, &[]),
            rel("web-v2.0.0", false, &[]),
        ]
    }

    #[test]
    fn the_channel_decides_and_other_components_are_ignored() {
        let cur = Version::parse("0.1.0").unwrap();
        let beta = pick(&list(), &cur, Channel::Beta, "", "macos-universal").unwrap();
        assert_eq!(beta.version.to_string(), "0.3.0");
        assert!(beta.beta);
        let (f, s) = beta.file.unwrap();
        assert_eq!(f.name, "ePubLift-0.3.0-macos-universal.zip");
        assert_eq!(s.name, "ePubLift-0.3.0-macos-universal.zip.sig");
        let stable = pick(&list(), &cur, Channel::Stable, "", "macos-universal").unwrap();
        assert_eq!(stable.version.to_string(), "0.2.0");
        // No signature beside it: offered, but with no file to download.
        assert!(stable.file.is_none());
        // Windows has a file in 0.3.0 but no signature for it.
        assert!(
            pick(&list(), &cur, Channel::Beta, "", "windows-x64")
                .unwrap()
                .file
                .is_none()
        );
    }

    #[test]
    fn never_older_never_the_same_never_the_skipped() {
        let at = Version::parse("0.3.0").unwrap();
        assert!(pick(&list(), &at, Channel::Beta, "", "macos-universal").is_none());
        // Back on stable from a newer beta: nothing until stable passes it.
        assert!(pick(&list(), &at, Channel::Stable, "", "macos-universal").is_none());
        let old = Version::parse("0.1.0").unwrap();
        assert!(pick(&list(), &old, Channel::Beta, "0.3.0", "macos-universal").is_none());
    }

    #[test]
    fn a_0x_build_follows_beta_unless_told() {
        assert_eq!(channel(1), Channel::Stable);
        assert_eq!(channel(2), Channel::Beta);
        assert_eq!(channel(0), Channel::Beta, "this crate is 0.x");
    }

    #[test]
    fn checks_fall_due_as_set() {
        let day = 24 * 3600;
        assert!(due(0, 100, 101));
        assert!(!due(1, 100, 100 + day - 1) && due(1, 100, 100 + day));
        assert!(!due(2, 0, 6 * day) && due(2, 0, 7 * day));
        assert!(!due(3, 0, u64::MAX));
    }

    #[test]
    fn only_a_signed_file_is_saved() {
        let sk = ed25519_dalek::SigningKey::from_bytes(&[7u8; 32]);
        let key: String = sk
            .verifying_key()
            .to_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let data = b"the app".to_vec();
        let sig = sk.sign(&data).to_bytes();
        let sig_hex: String = sig.iter().map(|b| format!("{b:02x}\n")).collect();
        assert!(verify(&data, &sig, &key));
        assert!(
            verify(&data, sig_hex.as_bytes(), &key),
            "hex with whitespace"
        );
        assert!(!verify(b"another app", &sig, &key));
        assert!(!verify(&data, &sig, ""), "no key: nothing verifies");

        let d = std::env::temp_dir().join(format!("epublift-gui-upd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let name = "ePubLift-0.3.0-macos-universal.zip";
        assert_eq!(
            finish(b"tampered", &sig, name, &d, &key),
            Err(DlError::BadSignature)
        );
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0, "nothing written");
        let p = finish(&data, &sig, name, &d, &key).unwrap();
        assert_eq!(p, d.join(name));
        let p2 = finish(&data, &sig, name, &d, &key).unwrap();
        assert_eq!(p2, d.join("ePubLift-0.3.0-macos-universal-2.zip"));
        let t = finish(&data, &sig, "a-0.3.0.tar.gz", &d, &key).unwrap();
        let t2 = finish(&data, &sig, "a-0.3.0.tar.gz", &d, &key).unwrap();
        assert_eq!(
            (t, t2),
            (d.join("a-0.3.0.tar.gz"), d.join("a-0.3.0-2.tar.gz"))
        );
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// The real list on GitHub, through our own HTTPS client (network;
    /// `cargo test -p epublift-gui -- --ignored live`).
    #[test]
    #[ignore]
    fn live_release_list() {
        let r = fetch_releases(&Version::parse("0.0.1").unwrap(), Channel::Stable).unwrap();
        assert!(r.iter().any(|r| r.tag_name == "gui-v0.1.0" && r.prerelease));
        let old = Version::parse("0.0.1").unwrap();
        let o = pick(&r, &old, Channel::Beta, "", "macos-universal").unwrap();
        assert!(o.version >= Version::parse("0.1.0").unwrap());
        assert!(
            pick(&r, &old, Channel::Stable, "", "macos-universal").is_none(),
            "no stable gui yet"
        );
    }

    #[test]
    fn the_built_in_key_is_a_key() {
        let k = unhex(PUBLIC_KEY_HEX).unwrap();
        let k = <[u8; 32]>::try_from(k).unwrap();
        assert!(ed25519_dalek::VerifyingKey::from_bytes(&k).is_ok());
    }

    #[test]
    fn github_json_reads() {
        let json = r#"[{"tag_name":"gui-v0.2.0","prerelease":true,"draft":false,
            "body":"Line\r\nTwo","html_url":"https://github.com/x","assets":[
            {"name":"a.zip","size":3,"browser_download_url":"https://github.com/a.zip"}]},
            {"tag_name":"cli-v6.1.0","assets":[]}]"#;
        let r = parse(json).unwrap();
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].assets[0].size, 3);
        assert!(parse("not json").is_err());
    }

    #[test]
    fn pages_stop_at_the_first_desktop_release_that_answers() {
        let filler = |n: usize, tag: &str| -> Vec<Release> {
            (0..n)
                .map(|i| rel(&format!("{tag}{i}"), false, &[]))
                .collect()
        };
        // Page 1: only CLI/web; page 2: the newest desktop pre-release.
        let pages = [
            filler(PAGE, "cli-v1.0."),
            {
                let mut p = filler(PAGE - 1, "web-v1.0.");
                p.push(rel("gui-v0.3.0", true, &[]));
                p
            },
            filler(PAGE, "cli-v0.9."),
        ];
        let read = std::cell::Cell::new(0);
        let page = |n: u32| {
            read.set(n);
            Ok(pages.get(n as usize - 1).cloned().unwrap_or_default())
        };
        let cur = Version::parse("0.2.0").unwrap();
        let all = collect(page, &cur, Channel::Beta).unwrap();
        assert_eq!((read.get(), all.len()), (2, 2 * PAGE));
        assert_eq!(
            pick(&all, &cur, Channel::Beta, "", "x")
                .unwrap()
                .version
                .to_string(),
            "0.3.0"
        );
        // Stable has no answer on page 2 (a pre-release, newer than 0.2.0):
        // it reads on until a short page ends the list.
        let all = collect(page, &cur, Channel::Stable).unwrap();
        assert_eq!(read.get(), 4);
        assert!(pick(&all, &cur, Channel::Stable, "", "x").is_none());
        // Its own version or an older one ends the search on Stable too.
        let cur = Version::parse("0.3.0").unwrap();
        collect(page, &cur, Channel::Stable).unwrap();
        assert_eq!(read.get(), 2);
        // Never more than MAX_PAGES full pages.
        let full = |n: u32| {
            read.set(n);
            Ok(filler(PAGE, "cli-v2.0."))
        };
        collect(full, &cur, Channel::Beta).unwrap();
        assert_eq!(read.get(), MAX_PAGES);
    }
}
