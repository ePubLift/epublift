//! Settings that survive a restart, as TOML in the platform's config folder:
//! macOS `~/Library/Application Support/ePubLift/settings.toml`, Linux
//! `$XDG_CONFIG_HOME/epublift/settings.toml` (or `~/.config/…`), Windows
//! `%APPDATA%\ePubLift\settings.toml`. The API key is never written here.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// 0 system, 1 light, 2 dark, 3 rose gold, 4 gold.
    pub theme: usize,
    /// 0 small, 1 normal, 2 large.
    pub size: usize,
    /// Empty: the system's language.
    pub language: String,
    /// 0 at launch, 1 daily, 2 weekly, 3 never.
    pub updates: usize,
    /// The update channel: 0 by the build (a 0.x or pre-release build follows
    /// beta), 1 stable only, 2 beta (pre-releases too).
    pub channel: usize,
    /// When updates were last checked (Unix seconds); 0 never.
    pub last_check: u64,
    /// A version the user chose to skip ("0.3.0"); empty none.
    pub skip: String,
    pub save_to: usize,
    /// The folder "This folder" writes to; empty until one is chosen.
    pub out_dir: String,
    /// New books are named by: 0 the file's name, 1 title - author,
    /// 2 author - title.
    pub name_by: usize,
    /// The ISBN at the end of a title-and-author name.
    pub name_isbn: bool,
    /// ASCII letters only in new books' names (Işık → Isik).
    pub name_ascii: bool,
    pub target: usize,
    /// Optimize's images: 0 as they are, 1 WebP, 2 JPEG XL, 3 AVIF (these two
    /// 3.4 only), 4 back to JPEG (3.3 only).
    pub images: usize,
    /// Optimize's image quality, when images are converted.
    pub quality: u8,
    /// Optimize's image compression, when images are converted: 0 balanced,
    /// 1 smallest (imagoverto's `smaller`: slow, no time limit, Stop ends it).
    pub compression: usize,
    /// Optimize's fonts: 0 as they are, 1 cut to the book's characters.
    pub fonts: usize,
    /// Optimize writes: 0 a copy (the original kept), 1 over the original.
    pub optimize_save: usize,
    /// eReader › Kobo's images: 0 as they are, 1 WebP (needs the plugin),
    /// 2 back to JPEG.
    pub kobo_images: usize,
    /// eReader › Kobo's book styles: 0 kept working inside Kobo's wrapper
    /// (kepubverto's wrapper style fixes), 1 left as kepubify leaves them.
    pub kobo_styles: usize,
    pub open_library: bool,
    pub google_books: bool,
    pub cores: usize,
    /// The library folder Validate opens with; empty until one is chosen.
    pub last_folder: String,
    /// Metadata Save: 0 keeps the original (writes a copy), 1 writes over it.
    pub meta_save: usize,
    /// Repair's Apply: 0 keeps the original (writes a copy), 1 writes over it.
    pub repair_save: usize,
    /// Index into `engine::PROFILES`: 0 base EPUB, then dict, edupub, idx, preview.
    pub profile: usize,
    /// Organize by author names folders "Austen, Jane" (else "Jane Austen").
    pub organize_sort: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            theme: 0,
            size: 1,
            language: String::new(),
            updates: 1,
            channel: 0,
            last_check: 0,
            skip: String::new(),
            save_to: 0,
            out_dir: String::new(),
            name_by: 0,
            name_isbn: false,
            name_ascii: false,
            target: 0,
            images: 0,
            quality: 80,
            compression: 0,
            fonts: 0,
            optimize_save: 0,
            kobo_images: 0,
            kobo_styles: 0,
            open_library: true,
            google_books: true,
            cores: crate::engine::default_workers(),
            profile: 0,
            meta_save: 0,
            repair_save: 0,
            last_folder: String::new(),
            organize_sort: false,
        }
    }
}

impl Prefs {
    /// How new books are named.
    pub fn naming(&self) -> crate::naming::Naming {
        crate::naming::Naming {
            by: self.name_by,
            isbn: self.name_isbn,
            ascii: self.name_ascii,
        }
    }

    /// Clamp what a hand-edited or older file may hold.
    fn sane(mut self) -> Self {
        let d = Prefs::default();
        if self.theme > 4 {
            self.theme = d.theme;
        }
        if self.size > 2 {
            self.size = d.size;
        }
        if self.updates > 3 {
            self.updates = d.updates;
        }
        if self.channel > 2 {
            self.channel = d.channel;
        }
        if self.save_to > 1 {
            self.save_to = d.save_to;
        }
        if self.name_by > 2 {
            self.name_by = d.name_by;
        }
        if self.meta_save > 1 {
            self.meta_save = d.meta_save;
        }
        if self.repair_save > 1 {
            self.repair_save = d.repair_save;
        }
        if self.optimize_save > 1 {
            self.optimize_save = d.optimize_save;
        }
        if self.kobo_images > 2 {
            self.kobo_images = d.kobo_images;
        }
        if self.kobo_styles > 1 {
            self.kobo_styles = d.kobo_styles;
        }
        if self.fonts > 1 {
            self.fonts = d.fonts;
        }
        if self.images > 4 {
            self.images = d.images;
        }
        if self.compression > 1 {
            self.compression = d.compression;
        }
        if !(1..=100).contains(&self.quality) {
            self.quality = d.quality;
        }
        if self.profile >= crate::engine::PROFILES.len() {
            self.profile = d.profile;
        }
        if self.target > 1 {
            self.target = d.target;
        }
        let max = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        if self.cores == 0 || self.cores > max {
            self.cores = d.cores;
        }
        if !self.language.is_empty() && !crate::i18n::LANGS.iter().any(|l| l.code == self.language)
        {
            self.language.clear();
        }
        self
    }

    pub fn load() -> Self {
        path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| toml::from_str::<Prefs>(&s).ok())
            .unwrap_or_default()
            .sane()
    }

    /// Write atomically (temp file, then rename). Errors are reported, not fatal.
    pub fn save(&self) -> Result<(), String> {
        let p = path().ok_or("no config folder")?;
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = p.with_extension("toml.tmp");
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &p).map_err(|e| e.to_string())
    }
}

pub fn path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("EPUBLIFT_GUI_SETTINGS") {
        return Some(PathBuf::from(p));
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    if cfg!(target_os = "macos") {
        home.map(|h| h.join("Library/Application Support/ePubLift/settings.toml"))
    } else if cfg!(windows) {
        std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("ePubLift").join("settings.toml"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| home.map(|h| h.join(".config")))
            .map(|c| c.join("epublift/settings.toml"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_clamps() {
        let p = Prefs {
            theme: 2,
            language: "tr".into(),
            ..Default::default()
        };
        let back: Prefs = toml::from_str(&toml::to_string(&p).unwrap()).unwrap();
        assert!(back == p);
        let odd: Prefs = toml::from_str("theme = 9\nlanguage = \"xx\"\ncores = 0").unwrap();
        let odd = odd.sane();
        assert_eq!(odd.theme, 0);
        assert!(odd.language.is_empty());
        assert!(odd.cores >= 1);
    }

    #[test]
    fn missing_keys_take_defaults() {
        let p: Prefs = toml::from_str("size = 2").unwrap();
        assert_eq!(p.size, 2);
        assert_eq!(p.images, 0);
    }
}
