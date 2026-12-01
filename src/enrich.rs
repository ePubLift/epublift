//! Metadata enrichment: fill a book's missing OPF metadata from an online
//! catalogue, keyed by ISBN. Open Library and Google Books are supported (see
//! [`fetch_isbn`]). Any future provider plugs into the same [`Http`] abstraction;
//! Amazon was evaluated and dropped (no usable API — scraping only). See
//! `docs/metadata.md`.
//!
//! **Language-aware (the core rule):** metadata is written only in the book's own
//! language (`dc:language`). We match by ISBN-13 exactly so the edition record
//! yields right-language title/author/publisher, and we **skip** fields whose
//! language doesn't match the book (e.g. English subjects/description on a Turkish
//! book) unless `--allow-foreign-meta`. No translation is ever performed.
//!
//! This module is network-agnostic: callers supply an [`Http`] implementation, so
//! the parsing + language policy is unit-tested with fixtures (no sockets). See
//! `docs/metadata.md`.

use anyhow::{Context, Result};
use serde_json::Value;

use crate::meta::{Metadata, MetadataUpdate};

/// Minimal HTTP GET abstraction so the provider logic is testable without a real
/// client (and so the TLS/HTTP backend can be chosen independently).
pub trait Http {
    /// Fetch `url`, returning the response body as text.
    fn get(&self, url: &str) -> Result<String>;

    /// Fetch a cover image: `https` only, every hop (redirects included) on a
    /// [`cover_host_allowed`] host, at most [`crate::cover::MAX_COVER_BYTES`].
    fn get_cover(&self, url: &str) -> Result<Vec<u8>> {
        anyhow::bail!("this client cannot download cover images ({url})")
    }
}

/// The hosts a catalogue's cover URL may lead to. The URL comes from the
/// catalogue's JSON, so it is not ours to trust: without this list a lookup
/// could make the server fetch any address. Open Library's covers redirect to
/// the Internet Archive (`archive.org`, then an `ia*.us.archive.org` node).
pub fn cover_host_allowed(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    host == "covers.openlibrary.org" || host == "archive.org" || host.ends_with(".archive.org")
}

/// Download and check the cover at `url` (a [`Fetched::cover_url`]).
pub fn fetch_cover(url: &str, http: &dyn Http) -> Result<crate::cover::CoverImage> {
    let bytes = http
        .get_cover(url)
        .context("could not download the cover")?;
    crate::cover::CoverImage::from_bytes(bytes)
}

/// A provider-neutral, normalized lookup result. Edition-level fields (title,
/// subtitle, authors, publisher) carry the edition's language; work-level fields
/// (subjects, description) are language-agnostic (usually English).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Fetched {
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub authors: Vec<String>,
    pub publisher: Option<String>,
    pub date: Option<String>,
    pub subjects: Vec<String>,
    pub description: Option<String>,
    pub isbn13: Option<String>,
    /// Cover image URL, if any (not written yet — phase 2).
    pub cover_url: Option<String>,
    /// The edition's language as BCP-47 (mapped from Open Library's 3-letter
    /// code), used to enforce the language policy.
    pub edition_language: Option<String>,
}

/// Options controlling how a lookup is merged into the book.
#[derive(Debug, Default, Clone)]
pub struct EnrichOptions {
    /// Force the book's language (BCP-47) when the OPF has no `dc:language`.
    pub lang_override: Option<String>,
    /// Replace fields that already have a value (default: only fill gaps).
    pub overwrite: bool,
    /// Keep fields whose language doesn't match the book's (default: skip them).
    pub allow_foreign_meta: bool,
    /// Fetch and write the description (often publisher-authored; opt-in).
    pub include_description: bool,
    /// Write the catalogue's subjects (opt-in: Open Library merges the subject
    /// headings of many libraries, in their languages, with no language tag).
    pub include_subjects: bool,
}

/// Why a field was not written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    /// The book already has a value (and `--overwrite` wasn't given).
    AlreadySet,
    /// The field's language doesn't match the book's.
    LanguageMismatch,
    /// The description was found but `--include-description` wasn't given.
    DescriptionOmitted,
    /// A subtitle was found, but the book is EPUB 2, which has no subtitle field.
    NoSubtitleInEpub2,
    /// Subjects were found but `--include-subjects` wasn't given.
    SubjectsOmitted,
}

/// A field that will be written, with its (stable) key and display value.
#[derive(Debug, Clone)]
pub struct Applied {
    pub field: &'static str,
    pub value: String,
}

/// A field that was not written, with its key and the reason.
#[derive(Debug, Clone)]
pub struct Skipped {
    pub field: &'static str,
    pub reason: SkipReason,
}

/// An advisory that front-ends localize (the field keys/reasons stay structured
/// so the UI can translate them — see the web `applyEnrich`).
#[derive(Debug, Clone)]
pub enum Warning {
    /// The matched edition's language differs from the book's.
    EditionLanguageMismatch { edition: String, book: String },
}

/// What an enrichment will do, for preview (`--dry-run`) and reporting. Field
/// names/reasons are kept as stable keys so callers can render them in any
/// language; [`EnrichPlan::to_text`] is the English CLI rendering.
#[derive(Debug, Default)]
pub struct EnrichPlan {
    pub update: MetadataUpdate,
    pub applied: Vec<Applied>,
    pub skipped: Vec<Skipped>,
    pub warnings: Vec<Warning>,
    /// The language the policy resolved for the book.
    pub book_lang: String,
}

impl EnrichPlan {
    /// A human-readable English summary for the CLI.
    pub fn to_text(&self) -> String {
        let mut o = String::new();
        for w in &self.warnings {
            let Warning::EditionLanguageMismatch { edition, book } = w;
            o.push_str(&format!(
                "[!] The matched edition's language '{edition}' differs from the book's '{book}'; \
                 edition fields skipped (use --allow-foreign-meta).\n"
            ));
        }
        if self.applied.is_empty() {
            o.push_str("[=] Nothing to add — the book's metadata is already complete.\n");
        } else {
            o.push_str("[+] Will set:\n");
            for a in &self.applied {
                if a.value.is_empty() {
                    o.push_str(&format!("      {}\n", a.field));
                } else {
                    o.push_str(&format!("      {} = {}\n", a.field, a.value));
                }
            }
        }
        if !self.skipped.is_empty() {
            o.push_str("[-] Skipped:\n");
            for s in &self.skipped {
                let reason = match s.reason {
                    SkipReason::AlreadySet => "already set",
                    SkipReason::LanguageMismatch => "language mismatch",
                    SkipReason::DescriptionOmitted => "omitted; use --include-description",
                    SkipReason::NoSubtitleInEpub2 => "EPUB 2 has no subtitle field",
                    SkipReason::SubjectsOmitted => "omitted; use --include-subjects",
                };
                o.push_str(&format!("      {} ({reason})\n", s.field));
            }
        }
        o
    }
}

// ---------------------------------------------------------------------------
// Open Library provider
// ---------------------------------------------------------------------------

/// The Open Library provider.
pub struct OpenLibrary;

impl OpenLibrary {
    /// Look up `isbn`. Uses the flattened `jscmd=data` view for names/subjects,
    /// the edition record for the language (critical for the policy) + work link,
    /// and the work record for the description (only when `want_description`).
    pub fn fetch(&self, isbn: &str, http: &dyn Http, want_description: bool) -> Result<Fetched> {
        let isbn = normalize_isbn(isbn);

        let data = http
            .get(&format!(
                "https://openlibrary.org/api/books?bibkeys=ISBN:{isbn}&jscmd=data&format=json"
            ))
            .context("Open Library request failed")?;
        let mut f = parse_jscmd_data(&data)
            .with_context(|| format!("ISBN {isbn} not found in Open Library"))?;

        // Edition record: language + work link.
        if let Ok(ed) = http.get(&format!("https://openlibrary.org/isbn/{isbn}.json")) {
            let (lang, work_key) = parse_edition(&ed);
            f.edition_language = lang;
            if want_description
                && let Some(wk) = work_key
                && let Ok(w) = http.get(&format!("https://openlibrary.org{wk}.json"))
            {
                apply_work(&mut f, &w);
            }
        }

        f.isbn13.get_or_insert(isbn);
        Ok(f)
    }
}

// ---------------------------------------------------------------------------
// Google Books provider
// ---------------------------------------------------------------------------

/// The Google Books provider. A single request returns everything we need —
/// title, authors, publisher, date, categories, the ISBNs, and (critically for
/// the language policy) the edition `language` — so there is no follow-up call.
pub struct GoogleBooks;

impl GoogleBooks {
    /// Look up `isbn` via `volumes?q=isbn:<isbn>`.
    ///
    /// Anonymous Google Books requests share a small daily quota (HTTP 429 when
    /// exhausted). Set `GOOGLE_BOOKS_API_KEY` to use your own key and raise it.
    pub fn fetch(&self, isbn: &str, http: &dyn Http, want_description: bool) -> Result<Fetched> {
        self.fetch_keyed(isbn, http, want_description, None)
    }

    /// [`GoogleBooks::fetch`] with an API key from the caller (a desktop
    /// setting); without one, `GOOGLE_BOOKS_API_KEY` as before.
    pub fn fetch_keyed(
        &self,
        isbn: &str,
        http: &dyn Http,
        want_description: bool,
        key: Option<&str>,
    ) -> Result<Fetched> {
        let isbn = normalize_isbn(isbn);
        let mut url = format!("https://www.googleapis.com/books/v1/volumes?q=isbn:{isbn}");
        let key = key
            .map(str::to_string)
            .filter(|k| !k.trim().is_empty())
            .or_else(|| std::env::var("GOOGLE_BOOKS_API_KEY").ok());
        if let Some(key) = key.filter(|k| !k.trim().is_empty()) {
            url.push_str("&key=");
            url.push_str(key.trim());
        }
        let body = http.get(&url).context("Google Books request failed")?;
        let mut f = parse_google(&body, want_description)
            .with_context(|| format!("ISBN {isbn} not found in Google Books"))?;
        f.isbn13.get_or_insert(isbn);
        Ok(f)
    }
}

fn parse_google(json: &str, want_description: bool) -> Result<Fetched> {
    let v: Value = serde_json::from_str(json).context("invalid JSON from Google Books")?;
    let vi = v
        .get("items")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(|item| item.get("volumeInfo"))
        .context("book not found")?;

    let isbn13 = vi
        .get("industryIdentifiers")
        .and_then(Value::as_array)
        .and_then(|ids| {
            ids.iter().find_map(|id| {
                (id.get("type").and_then(Value::as_str) == Some("ISBN_13"))
                    .then(|| id.get("identifier").and_then(Value::as_str))
                    .flatten()
                    .map(str::to_string)
            })
        });

    Ok(Fetched {
        title: get_str(vi, "title"),
        subtitle: get_str(vi, "subtitle"),
        authors: str_array(vi, "authors"),
        publisher: get_str(vi, "publisher"),
        date: get_str(vi, "publishedDate"),
        subjects: str_array(vi, "categories"),
        // Only surface the description when the caller asked for it, matching the
        // Open Library provider (so the "description omitted" hint stays correct).
        description: want_description
            .then(|| get_str(vi, "description"))
            .flatten(),
        isbn13,
        cover_url: vi
            .get("imageLinks")
            .and_then(|l| l.get("thumbnail").or_else(|| l.get("smallThumbnail")))
            .and_then(Value::as_str)
            .map(str::to_string),
        // Google Books gives the edition language as a BCP-47 primary subtag
        // (e.g. "en", "tr") — exactly what the language policy needs, no mapping.
        edition_language: get_str(vi, "language"),
    })
}

/// Look up `isbn` with the named provider. `openlibrary` (default) and `google`
/// are supported; both return a normalized [`Fetched`] for [`plan_enrich`].
pub fn fetch_isbn(
    provider: &str,
    isbn: &str,
    http: &dyn Http,
    want_description: bool,
) -> Result<Fetched> {
    fetch_isbn_keyed(provider, isbn, http, want_description, None)
}

/// [`fetch_isbn`] with a Google Books API key from the caller.
pub fn fetch_isbn_keyed(
    provider: &str,
    isbn: &str,
    http: &dyn Http,
    want_description: bool,
    google_key: Option<&str>,
) -> Result<Fetched> {
    let mut f = match provider {
        "openlibrary" | "ol" => OpenLibrary.fetch(isbn, http, want_description)?,
        "google" | "googlebooks" | "google-books" => {
            GoogleBooks.fetch_keyed(isbn, http, want_description, google_key)?
        }
        other => anyhow::bail!("unknown provider '{other}'. Supported: openlibrary, google."),
    };
    // Catalogue text is sometimes still HTML-escaped (`Computers &amp; the
    // internet`); written as is, the book would show the entity.
    for s in [
        &mut f.title,
        &mut f.subtitle,
        &mut f.publisher,
        &mut f.description,
    ]
    .into_iter()
    .flatten()
    {
        *s = decode_entities(s);
    }
    for a in &mut f.authors {
        *a = decode_entities(a);
    }
    f.subjects = clean_subjects(&f.subjects);
    // `dc:date` takes a W3C date: Open Library's "October 1, 1988" becomes
    // 1988-10-01; a date we cannot read is left out rather than written.
    f.date = f.date.as_deref().and_then(w3c_date);
    Ok(f)
}

/// A catalogue's publication date as a W3C date (`YYYY`, `YYYY-MM` or
/// `YYYY-MM-DD`): ISO forms pass through, English month names ("October 1,
/// 1988", "1 Oct 1988", "Mar 2003") and a bare year ("c1988", "[1988]") are
/// read; anything else is `None`.
pub fn w3c_date(s: &str) -> Option<String> {
    let s = s.trim();
    // ISO, possibly with a time: keep the date part when it is well-formed.
    let head = s.split(['T', ' ']).next().unwrap_or("");
    let iso: Vec<&str> = head.split('-').collect();
    let digits = |p: &str, n: usize| p.len() == n && p.bytes().all(|b| b.is_ascii_digit());
    match iso.as_slice() {
        [y] if digits(y, 4) && s.len() == 4 => return Some(y.to_string()),
        [y, m] if digits(y, 4) && digits(m, 2) && (1..=12).contains(&m.parse::<u32>().ok()?) => {
            return Some(format!("{y}-{m}"));
        }
        [y, m, d]
            if digits(y, 4)
                && digits(m, 2)
                && digits(d, 2)
                && (1..=12).contains(&m.parse::<u32>().ok()?)
                && (1..=31).contains(&d.parse::<u32>().ok()?) =>
        {
            return Some(format!("{y}-{m}-{d}"));
        }
        _ => {}
    }
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let words: Vec<String> = s
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let year = words.iter().find_map(|w| {
        let w = w.trim_start_matches('c');
        (w.len() == 4 && w.bytes().all(|b| b.is_ascii_digit()))
            .then(|| w.parse::<u32>().ok())
            .flatten()
            .filter(|y| (1000..=2999).contains(y))
    })?;
    let month = words.iter().find_map(|w| {
        (w.len() >= 3 && w.chars().all(|c| c.is_ascii_alphabetic()))
            .then(|| MONTHS.iter().position(|m| w.starts_with(m)))
            .flatten()
            .map(|i| i as u32 + 1)
    });
    let day = words.iter().find_map(|w| {
        (w.len() <= 2 && w.bytes().all(|b| b.is_ascii_digit()))
            .then(|| w.parse::<u32>().ok())
            .flatten()
            .filter(|d| (1..=31).contains(d))
    });
    Some(match (month, day) {
        (Some(m), Some(d)) => format!("{year:04}-{m:02}-{d:02}"),
        (Some(m), None) => format!("{year:04}-{m:02}"),
        _ => format!("{year:04}"),
    })
}

/// Decode the HTML character references a catalogue leaves in its text:
/// `&amp; &lt; &gt; &quot; &apos; &#39;` and numeric ones.
fn decode_entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let decoded = rest.find(';').filter(|&e| e <= 10).and_then(|e| {
            let c = match &rest[1..e] {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                n if n.starts_with("#x") || n.starts_with("#X") => u32::from_str_radix(&n[2..], 16)
                    .ok()
                    .and_then(char::from_u32),
                n if n.starts_with('#') => n[1..].parse().ok().and_then(char::from_u32),
                _ => None,
            }?;
            Some((c, e + 1))
        });
        match decoded {
            Some((c, len)) => {
                out.push(c);
                rest = &rest[len..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// A catalogue's subject list, cleaned: entities decoded, Unicode composed
/// (NFC), spaces collapsed, and duplicates dropped — compared without case,
/// accents and spaces, because the same heading arrives broken as often as
/// not (`Einfu hrung` next to `Einführung`); of two the one with fewer spaces
/// is kept, in the first one's place.
pub fn clean_subjects(raw: &[String]) -> Vec<String> {
    use unicode_normalization::UnicodeNormalization;
    use unicode_normalization::char::is_combining_mark;
    let fold = |s: &str| -> String {
        s.nfd()
            .filter(|c| !is_combining_mark(*c) && !c.is_whitespace())
            .flat_map(char::to_lowercase)
            .collect()
    };
    let mut out: Vec<String> = Vec::new();
    let mut keys: Vec<String> = Vec::new();
    for s in raw {
        let s: String = decode_entities(s).nfc().collect();
        let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
        if s.is_empty() {
            continue;
        }
        let key = fold(&s);
        match keys.iter().position(|k| *k == key) {
            Some(i) => {
                let spaces = |x: &str| x.chars().filter(|c| *c == ' ').count();
                if spaces(&s) < spaces(&out[i]) {
                    out[i] = s;
                }
            }
            None => {
                keys.push(key);
                out.push(s);
            }
        }
    }
    out
}

/// Strip hyphens/spaces from an ISBN.
fn normalize_isbn(isbn: &str) -> String {
    isbn.chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect()
}

fn get_str(v: &Value, key: &str) -> Option<String> {
    v.get(key)?
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Collect the `name` field of each object in array `key`.
fn names(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|o| o.get("name").and_then(Value::as_str))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Collect a JSON array of plain strings at `key` (trimmed, non-empty).
fn str_array(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn parse_jscmd_data(json: &str) -> Result<Fetched> {
    let v: Value = serde_json::from_str(json).context("invalid JSON from Open Library")?;
    // Response is keyed by the bibkey (e.g. "ISBN:978…"); take the first entry.
    let obj = v
        .as_object()
        .and_then(|m| m.values().next())
        .context("book not found")?;

    Ok(Fetched {
        title: get_str(obj, "title"),
        subtitle: get_str(obj, "subtitle"),
        authors: names(obj, "authors"),
        publisher: names(obj, "publishers").into_iter().next(),
        date: get_str(obj, "publish_date"),
        subjects: names(obj, "subjects"),
        isbn13: obj
            .get("identifiers")
            .and_then(|i| i.get("isbn_13"))
            .and_then(Value::as_array)
            .and_then(|a| a.first())
            .and_then(Value::as_str)
            .map(str::to_string),
        cover_url: obj
            .get("cover")
            .and_then(|c| c.get("large").or_else(|| c.get("medium")))
            .and_then(Value::as_str)
            .map(str::to_string),
        ..Fetched::default()
    })
}

/// Returns `(edition_language_bcp47, work_key)` from an edition record.
fn parse_edition(json: &str) -> (Option<String>, Option<String>) {
    let Ok(v) = serde_json::from_str::<Value>(json) else {
        return (None, None);
    };
    let lang = v
        .get("languages")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(|o| o.get("key"))
        .and_then(Value::as_str)
        .map(|k| map_lang(k.trim_start_matches("/languages/")));
    let work = v
        .get("works")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(|o| o.get("key"))
        .and_then(Value::as_str)
        .map(str::to_string);
    (lang, work)
}

/// Fold a work record's description/subjects into the result (without clobbering
/// what the edition view already provided).
fn apply_work(f: &mut Fetched, json: &str) {
    let Ok(v) = serde_json::from_str::<Value>(json) else {
        return;
    };
    if f.description.is_none() {
        // `description` is either a string or `{ "type": …, "value": … }`.
        f.description = v.get("description").and_then(|d| {
            d.as_str()
                .or_else(|| d.get("value").and_then(Value::as_str))
                .map(str::to_string)
        });
    }
    if f.subjects.is_empty()
        && let Some(arr) = v.get("subjects").and_then(Value::as_array)
    {
        f.subjects = arr
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
    }
}

/// Map an Open Library / ISO 639-2/3 language code to a BCP-47 primary subtag.
fn map_lang(code: &str) -> String {
    match code.to_ascii_lowercase().as_str() {
        "eng" => "en",
        "tur" => "tr",
        "kor" => "ko",
        "ger" | "deu" => "de",
        "fre" | "fra" => "fr",
        "spa" => "es",
        "ita" => "it",
        "rus" => "ru",
        "ara" => "ar",
        "jpn" => "ja",
        "chi" | "zho" => "zh",
        "por" => "pt",
        "dut" | "nld" => "nl",
        "gre" | "ell" => "el",
        "heb" => "he",
        "hin" => "hi",
        "fas" | "per" => "fa",
        "pol" => "pl",
        "swe" => "sv",
        "ukr" => "uk",
        other => other,
    }
    .to_string()
}

/// The BCP-47 primary subtag, lowercased (e.g. `"tr-TR"` → `"tr"`).
fn primary_subtag(s: &str) -> String {
    s.split(['-', '_'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
}

// ---------------------------------------------------------------------------
// Language-aware merge
// ---------------------------------------------------------------------------

enum Decide {
    Set,
    Present,
    Lang,
}

fn decide(present: bool, overwrite: bool, lang_ok: bool) -> Decide {
    if present && !overwrite {
        Decide::Present
    } else if !lang_ok {
        Decide::Lang
    } else {
        Decide::Set
    }
}

/// Build the gap-filling, language-aware plan to merge `fetched` into `existing`.
///
/// Resolves the book's language (from `--assume-language` or `dc:language`), then for each
/// field decides Set / skip-present / skip-language. Edition-level fields obey the
/// matched edition language; work-level fields (subjects, description) are treated
/// as foreign unless the book is English or `--allow-foreign-meta` is set.
pub fn plan_enrich(
    existing: &Metadata,
    fetched: &Fetched,
    opts: &EnrichOptions,
) -> Result<EnrichPlan> {
    let book_lang = opts
        .lang_override
        .clone()
        .or_else(|| existing.languages.first().cloned())
        .context(
            "book has no dc:language; pass --assume-language <BCP-47> (e.g. --assume-language tr)",
        )?;
    let book_primary = primary_subtag(&book_lang);

    let mut plan = EnrichPlan {
        book_lang: book_lang.clone(),
        ..EnrichPlan::default()
    };

    // Edition-level language gate.
    let edition_ok = match &fetched.edition_language {
        Some(el) if !primary_subtag(el).eq_ignore_ascii_case(&book_primary) => {
            plan.warnings.push(Warning::EditionLanguageMismatch {
                edition: el.clone(),
                book: book_lang.clone(),
            });
            opts.allow_foreign_meta
        }
        _ => true, // matches, or unknown → best effort
    };
    // Work-level fields (subjects/description) are usually English.
    let work_ok = book_primary == "en" || opts.allow_foreign_meta;

    // Decide Set / skip-present / skip-language per field, then act inline (a
    // macro keeps the borrow of `plan` simple — no nested closures).
    macro_rules! consider {
        ($field:expr, $value:expr, $present:expr, $lang_ok:expr, $set:block) => {
            match decide($present, opts.overwrite, $lang_ok) {
                Decide::Set => {
                    $set
                    plan.applied.push(Applied { field: $field, value: $value });
                }
                Decide::Present => plan.skipped.push(Skipped {
                    field: $field,
                    reason: SkipReason::AlreadySet,
                }),
                Decide::Lang => plan.skipped.push(Skipped {
                    field: $field,
                    reason: SkipReason::LanguageMismatch,
                }),
            }
        };
    }

    // Title (edition-level).
    let has_main = existing
        .titles
        .iter()
        .any(|t| t.title_type.as_deref() != Some("subtitle"));
    if let Some(t) = &fetched.title {
        consider!("title", t.clone(), has_main, edition_ok, {
            plan.update.title = Some(t.clone());
        });
    }
    // Subtitle (edition-level).
    let has_sub = existing
        .titles
        .iter()
        .any(|t| t.title_type.as_deref() == Some("subtitle"));
    let epub3 = existing
        .epub_version
        .as_deref()
        .is_some_and(|v| v.trim_start().starts_with('3'));
    if let Some(s) = &fetched.subtitle {
        if epub3 {
            consider!("subtitle", s.clone(), has_sub, edition_ok, {
                plan.update.subtitle = Some(s.clone());
            });
        } else {
            plan.skipped.push(Skipped {
                field: "subtitle",
                reason: SkipReason::NoSubtitleInEpub2,
            });
        }
    }
    // Authors (edition-level).
    if !fetched.authors.is_empty() {
        consider!(
            "authors",
            fetched.authors.join(", "),
            !existing.creators.is_empty(),
            edition_ok,
            {
                plan.update.authors = Some(fetched.authors.clone());
            }
        );
    }
    // Publisher (edition-level).
    if let Some(p) = &fetched.publisher {
        consider!(
            "publisher",
            p.clone(),
            existing.publisher.is_some(),
            edition_ok,
            {
                plan.update.publisher = Some(p.clone());
            }
        );
    }
    // Date (language-neutral).
    if let Some(d) = &fetched.date {
        consider!("date", d.clone(), existing.date.is_some(), true, {
            plan.update.date = Some(d.clone());
        });
    }
    // ISBN (language-neutral) → dc:source.
    let has_isbn = existing
        .source
        .as_deref()
        .is_some_and(|s| s.contains("isbn"))
        || existing.identifiers.iter().any(|i| {
            i.scheme
                .as_deref()
                .is_some_and(|s| s.eq_ignore_ascii_case("isbn"))
                || i.value.to_ascii_lowercase().contains("isbn")
        });
    if let Some(isbn) = &fetched.isbn13 {
        consider!("isbn", isbn.clone(), has_isbn, true, {
            plan.update.isbn = Some(isbn.clone());
        });
    }
    // Subjects (work-level).
    if !fetched.subjects.is_empty() && !opts.include_subjects {
        plan.skipped.push(Skipped {
            field: "subjects",
            reason: SkipReason::SubjectsOmitted,
        });
    } else if !fetched.subjects.is_empty() {
        consider!(
            "subjects",
            fetched.subjects.join(", "),
            !existing.subjects.is_empty(),
            work_ok,
            {
                plan.update.subjects = Some(fetched.subjects.clone());
            }
        );
    }
    // Description (work-level, opt-in).
    if let Some(d) = &fetched.description {
        if opts.include_description {
            consider!(
                "description",
                String::new(),
                existing.description.is_some(),
                work_ok,
                {
                    plan.update.description = Some(d.clone());
                }
            );
        } else {
            plan.skipped.push(Skipped {
                field: "description",
                reason: SkipReason::DescriptionOmitted,
            });
        }
    }

    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meta::{Identifier, Title};
    use std::collections::HashMap;

    struct Mock(HashMap<String, String>);
    impl Http for Mock {
        fn get(&self, url: &str) -> Result<String> {
            self.0
                .get(url)
                .cloned()
                .with_context(|| format!("no fixture for {url}"))
        }
    }

    fn turkish_book() -> Metadata {
        Metadata {
            languages: vec!["tr".to_string()],
            titles: vec![Title {
                value: "Eski Başlık".to_string(),
                title_type: None,
            }],
            ..Metadata::default()
        }
    }

    #[test]
    fn fills_matching_language_skips_foreign_subjects() {
        let fetched = Fetched {
            title: Some("Senin Kovan Ne Kadar Dolu".to_string()),
            authors: vec!["Tom Rath".to_string()],
            publisher: Some("Optimist".to_string()),
            date: Some("2018".to_string()),
            subjects: vec!["Self-actualization".to_string()], // English work-level
            isbn13: Some("9786051113111".to_string()),
            edition_language: Some("tr".to_string()),
            ..Fetched::default()
        };
        let opts = EnrichOptions {
            include_subjects: true,
            ..EnrichOptions::default()
        };
        let plan = plan_enrich(&turkish_book(), &fetched, &opts).unwrap();

        // Title already present → skipped; authors/publisher/date/isbn filled.
        assert!(plan.update.authors.is_some());
        assert_eq!(plan.update.publisher.as_deref(), Some("Optimist"));
        assert_eq!(plan.update.isbn.as_deref(), Some("9786051113111"));
        assert!(plan.skipped.iter().any(|s| s.field == "title"));
        // English subjects skipped on a Turkish book.
        assert!(plan.update.subjects.is_none());
        assert!(
            plan.skipped
                .iter()
                .any(|s| s.field == "subjects" && s.reason == SkipReason::LanguageMismatch)
        );
    }

    #[test]
    fn subjects_are_written_only_when_asked() {
        let fetched = Fetched {
            subjects: vec!["Computer science".to_string()],
            edition_language: Some("en".to_string()),
            ..Fetched::default()
        };
        let book = Metadata {
            languages: vec!["en".to_string()],
            ..Metadata::default()
        };
        let plan = plan_enrich(&book, &fetched, &EnrichOptions::default()).unwrap();
        assert!(plan.update.subjects.is_none());
        assert!(
            plan.skipped
                .iter()
                .any(|s| s.reason == SkipReason::SubjectsOmitted)
        );
        let opts = EnrichOptions {
            include_subjects: true,
            ..EnrichOptions::default()
        };
        let plan = plan_enrich(&book, &fetched, &opts).unwrap();
        assert!(plan.update.subjects.is_some());
    }

    #[test]
    fn subjects_are_cleaned_as_open_library_sends_them() {
        // ISBN 9780137909100, as Open Library returned it on 2026-10-08.
        let raw: Vec<String> = [
            "Computer programming",
            "Coding theory",
            "Datenverarbeitung",
            "Computers",
            "Hardware",
            "Coderingstheorie",
            "Programmatuurtechniek",
            "Einfu hrung",
            "Einführung",
            "Machine theory",
            "Computers &amp; the internet",
            "Computer science",
            "computers",
            "Einfu\u{308}hrung",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let clean = clean_subjects(&raw);
        assert!(clean.contains(&"Computers & the internet".to_string()));
        assert_eq!(
            clean
                .iter()
                .filter(|s| s.contains("hrung"))
                .collect::<Vec<_>>(),
            ["Einführung"]
        );
        assert_eq!(
            clean
                .iter()
                .filter(|s| s.eq_ignore_ascii_case("computers"))
                .count(),
            1
        );
        // The heading that was broken keeps its place in the list.
        assert_eq!(clean.iter().position(|s| s == "Einführung"), Some(7));
        assert_eq!(
            decode_entities("A &#38; B &#x26; C &bogus; D &"),
            "A & B & C &bogus; D &"
        );
    }

    #[test]
    fn a_subtitle_is_offered_to_epub3_only() {
        let fetched = Fetched {
            subtitle: Some("Bir Alt Başlık".to_string()),
            edition_language: Some("tr".to_string()),
            ..Fetched::default()
        };
        let epub2 = Metadata {
            epub_version: Some("2.0".to_string()),
            ..turkish_book()
        };
        let plan = plan_enrich(&epub2, &fetched, &EnrichOptions::default()).unwrap();
        assert!(plan.update.subtitle.is_none());
        assert!(
            plan.skipped
                .iter()
                .any(|s| s.field == "subtitle" && s.reason == SkipReason::NoSubtitleInEpub2)
        );
        let epub3 = Metadata {
            epub_version: Some("3.0".to_string()),
            ..turkish_book()
        };
        let plan = plan_enrich(&epub3, &fetched, &EnrichOptions::default()).unwrap();
        assert_eq!(plan.update.subtitle.as_deref(), Some("Bir Alt Başlık"));
    }

    #[test]
    fn allow_foreign_keeps_subjects() {
        let fetched = Fetched {
            subjects: vec!["Psychology".to_string()],
            edition_language: Some("tr".to_string()),
            ..Fetched::default()
        };
        let opts = EnrichOptions {
            allow_foreign_meta: true,
            include_subjects: true,
            ..EnrichOptions::default()
        };
        let plan = plan_enrich(&turkish_book(), &fetched, &opts).unwrap();
        assert_eq!(
            plan.update.subjects.as_deref(),
            Some(&["Psychology".to_string()][..])
        );
    }

    #[test]
    fn edition_language_mismatch_warns_and_skips() {
        let fetched = Fetched {
            title: Some("How Full Is Your Bucket?".to_string()),
            edition_language: Some("en".to_string()), // English edition for a Turkish book
            ..Fetched::default()
        };
        // Use a book with no existing title so the only reason to skip is language.
        let mut book = turkish_book();
        book.titles.clear();
        let plan = plan_enrich(&book, &fetched, &EnrichOptions::default()).unwrap();
        assert!(plan.update.title.is_none());
        assert!(!plan.warnings.is_empty());
    }

    #[test]
    fn does_not_overwrite_without_flag_but_does_with_it() {
        let fetched = Fetched {
            publisher: Some("Yeni Yayınevi".to_string()),
            edition_language: Some("tr".to_string()),
            ..Fetched::default()
        };
        let mut book = turkish_book();
        book.publisher = Some("Eski Yayınevi".to_string());

        let plan = plan_enrich(&book, &fetched, &EnrichOptions::default()).unwrap();
        assert!(plan.update.publisher.is_none());

        let opts = EnrichOptions {
            overwrite: true,
            ..EnrichOptions::default()
        };
        let plan = plan_enrich(&book, &fetched, &opts).unwrap();
        assert_eq!(plan.update.publisher.as_deref(), Some("Yeni Yayınevi"));
    }

    #[test]
    fn missing_language_requires_override() {
        let book = Metadata::default(); // no dc:language
        let fetched = Fetched {
            title: Some("X".to_string()),
            ..Fetched::default()
        };
        assert!(plan_enrich(&book, &fetched, &EnrichOptions::default()).is_err());
        let opts = EnrichOptions {
            lang_override: Some("tr".to_string()),
            ..EnrichOptions::default()
        };
        assert!(plan_enrich(&book, &fetched, &opts).is_ok());
    }

    #[test]
    fn open_library_fetch_parses_fixtures() {
        let mut m = HashMap::new();
        m.insert(
            "https://openlibrary.org/api/books?bibkeys=ISBN:9780140328721&jscmd=data&format=json"
                .to_string(),
            r#"{"ISBN:9780140328721":{"title":"Fantastic Mr Fox","authors":[{"name":"Roald Dahl"}],"publishers":[{"name":"Puffin"}],"publish_date":"1988","subjects":[{"name":"Foxes"}],"identifiers":{"isbn_13":["9780140328721"]}}}"#.to_string(),
        );
        m.insert(
            "https://openlibrary.org/isbn/9780140328721.json".to_string(),
            r#"{"languages":[{"key":"/languages/eng"}],"works":[{"key":"/works/OL45804W"}]}"#
                .to_string(),
        );
        let f = OpenLibrary
            .fetch("978-0-14-032872-1", &Mock(m), false)
            .unwrap();
        assert_eq!(f.title.as_deref(), Some("Fantastic Mr Fox"));
        assert_eq!(f.authors, vec!["Roald Dahl"]);
        assert_eq!(f.publisher.as_deref(), Some("Puffin"));
        assert_eq!(f.edition_language.as_deref(), Some("en")); // mapped from "eng"
        assert_eq!(f.isbn13.as_deref(), Some("9780140328721"));
    }

    #[test]
    fn identifiers_count_as_existing_isbn() {
        let book = Metadata {
            languages: vec!["en".to_string()],
            identifiers: vec![Identifier {
                value: "9780140328721".to_string(),
                scheme: Some("ISBN".to_string()),
                unique: false,
            }],
            ..Metadata::default()
        };
        let fetched = Fetched {
            isbn13: Some("9780140328721".to_string()),
            edition_language: Some("en".to_string()),
            ..Fetched::default()
        };
        let plan = plan_enrich(&book, &fetched, &EnrichOptions::default()).unwrap();
        assert!(plan.update.isbn.is_none()); // already have an ISBN identifier
    }

    #[test]
    fn google_books_fetch_parses_fixture() {
        let mut m = HashMap::new();
        m.insert(
            "https://www.googleapis.com/books/v1/volumes?q=isbn:9780140328721".to_string(),
            r#"{"items":[{"volumeInfo":{"title":"Fantastic Mr Fox","authors":["Roald Dahl"],"publisher":"Puffin","publishedDate":"1988","categories":["Juvenile Fiction"],"language":"en","industryIdentifiers":[{"type":"ISBN_10","identifier":"0140328726"},{"type":"ISBN_13","identifier":"9780140328721"}],"description":"A story about a clever fox."}}]}"#.to_string(),
        );
        // want_description = false → description must be omitted (parity with OL).
        let f = fetch_isbn("google", "978-0-14-032872-1", &Mock(m), false).unwrap();
        assert_eq!(f.title.as_deref(), Some("Fantastic Mr Fox"));
        assert_eq!(f.authors, vec!["Roald Dahl"]);
        assert_eq!(f.publisher.as_deref(), Some("Puffin"));
        assert_eq!(f.edition_language.as_deref(), Some("en"));
        assert_eq!(f.isbn13.as_deref(), Some("9780140328721"));
        assert_eq!(f.subjects, vec!["Juvenile Fiction"]);
        assert!(f.description.is_none());
    }

    #[test]
    fn catalogue_dates_become_w3c_dates() {
        for (raw, want) in [
            ("October 1, 1988", Some("1988-10-01")),
            ("1 Oct 1988", Some("1988-10-01")),
            ("Mar 2003", Some("2003-03")),
            ("1988", Some("1988")),
            ("c1988", Some("1988")),
            ("[1988?]", Some("1988")),
            ("2007-05-01", Some("2007-05-01")),
            ("2007-05", Some("2007-05")),
            ("2007-05-01T00:00:00Z", Some("2007-05-01")),
            ("unknown", None),
            ("", None),
        ] {
            assert_eq!(w3c_date(raw).as_deref(), want, "{raw}");
        }
    }

    #[test]
    fn google_books_takes_the_callers_key() {
        let mut m = HashMap::new();
        m.insert(
            "https://www.googleapis.com/books/v1/volumes?q=isbn:9780140328721&key=k-123"
                .to_string(),
            r#"{"items":[{"volumeInfo":{"title":"X","language":"en"}}]}"#.to_string(),
        );
        let f =
            fetch_isbn_keyed("google", "9780140328721", &Mock(m), false, Some(" k-123 ")).unwrap();
        assert_eq!(f.title.as_deref(), Some("X"));
    }

    #[test]
    fn google_books_includes_description_when_asked() {
        let mut m = HashMap::new();
        m.insert(
            "https://www.googleapis.com/books/v1/volumes?q=isbn:9780140328721".to_string(),
            r#"{"items":[{"volumeInfo":{"title":"X","language":"en","description":"A story."}}]}"#
                .to_string(),
        );
        let f = fetch_isbn("google", "9780140328721", &Mock(m), true).unwrap();
        assert_eq!(f.description.as_deref(), Some("A story."));
    }

    #[test]
    fn unknown_provider_errors() {
        assert!(fetch_isbn("nope", "123", &Mock(HashMap::new()), false).is_err());
    }
}
