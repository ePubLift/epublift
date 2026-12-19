# ePubLift: detail for code agents and maintainers

`README.md` is the short introduction. This file holds the detail and is kept
true at every release. Options are in `docs/usage.md` and the other guides
linked below; this file does not repeat them. Past changes: `CHANGELOG.md`.

## Scope

ePubLift is a pure-Rust EPUB toolbox for readers and publishers. One Cargo
workspace holds three components, each with its own version:

- the CLI `epublift` and its library (root crate), tags `cli-vX.Y.Z`;
- the web service `epublift-web` (Axum, `epublift-web/`), tags `web-vX.Y.Z`;
- the desktop app `epublift-gui` (egui, `epublift-gui/`), in development: test
  pre-releases `gui-vX.Y.Z` for macOS (universal), Windows x64 and Linux
  x64/arm64, built and signed by `gui-release.yml`.

A hosted instance runs at <https://epublift.veripublica.org>. The image is
`ghcr.io/epublift/epublift-web` (amd64, arm64).

It declines:

- **DRM removal.** Point users to DeDRM or calibre.
- **Amazon metadata,** which would mean scraping. The providers are Open Library
  and Google Books.
- **Any C toolchain.** Dependencies are pure Rust, including TLS (rustls,
  RustCrypto, webpki-roots over the small client in `src/http.rs`) and images
  (imagoverto, over the imazen zen* codecs). Benchmark-only features may link
  C; they never ship.
- **Deconvolution, vectorising and ML upscaling of images.** They were tested
  and rejected.

Rules the code follows:

- **Never make a book worse.** The input is never modified. An image is replaced
  only when the re-encode is smaller. WebP quality is capped at the source JPEG's
  estimated quality. Grayscale stays gray.
- **Kobo does not render WebP** (its Qt 5.2.1 has no plugin for it), so images
  are kept by default and `--kepub` keeps originals. `--kepub-webp` is for
  devices with the plugin in `kobo-webp-plugin/`.
- **The family's tools do the family's work.** Validation, repair, KEPUB markup
  and PDF reading live in the crates below and are not reimplemented here.

## Family crates

| Crate | Used for |
| --- | --- |
| [`epubveri`](https://github.com/veripublica/epubveri) | `check`; `xmlguard::check` before every roxmltree parse (`util::parse_xml`) |
| [`epubsana`](https://github.com/veripublica/epubsana) | `repair`; the last step of the upgrade (`src/upgrade_fixes.rs`) |
| [`kepubverto`](https://github.com/veripublica/kepubverto) | `--kepub` (`src/kepub.rs`), with `--wrapper-style-fixes` passed through as `Options::wrapper_style_fixes`; refused with zstd packaging |
| [`paginaverto`](https://github.com/veripublica/paginaverto) | PDF import, pinned exactly; `src/pdf/` keeps the title, language, reflow and model download |
| [`styloria`](https://github.com/veripublica/styloria) | The cascade behind presentational attributes (`src/presentational.rs`) |

The web service runs epubveri and epubsana in the browser from WASM vendored in
`epublift-web/static/vendor/`. The crate and its WASM move in one change, or the
CLI and the web grade the same book differently. `VENDOR.md` there has the steps
and digests.

## CLI

| Command | What it does | Guide |
| --- | --- | --- |
| `epublift -i book.epub` | Upgrade to `book_v3.3.epub` (`_v3.4` with `--target 3.4`; `.kepub.epub` with `--kepub`) | `docs/usage.md`, `docs/epub-3.4.md` |
| `check` | Validate, epubcheck-compatible message ids | `docs/validate.md` |
| `repair` | Apply fixes, asking about those that need a decision; up to 3 passes while a fix reveals more | `docs/repair.md` |
| `meta show`, `set`, `enrich` | Read, edit, or fill metadata by ISBN | `docs/metadata.md` |
| `archive`, `restore` | Lossless `.eparc`, and back | `docs/archiving.md` |
| `import` | PDF, or a Markdown file, folder or zip, into a reflowable EPUB (experimental) | `docs/pdf-import.md`, `docs/markdown-import.md` |

The command line conforms to [veripublica conventions](https://github.com/veripublica/conventions/blob/main/CLI.md)
v0.7: input only through `-i`, one per run except for `check`, and no existing
file replaced without `-f`.

Exit codes:

| Code | Upgrade, `import`, re-targeting `restore` | `meta`, `archive`, plain `restore` | `check` | `repair` |
| --- | --- | --- | --- | --- |
| 0 | written, and the book is valid | done | every input valid | goal met |
| 1 | written, but errors remain | | at least one invalid | defects remain |
| 2 | usage error, refusal or failure | the same | an input unreadable | unreadable, output = input, or a decision with no terminal to ask in |

`check --format json` and `repair --format json` emit the veripublica envelope.
`meta show --format metadata` prints one JSON object. Changing exit codes, JSON
output or flags is a CLI major.

`--help` on every command lists its options and is the reference for names.

## The upgrade

`convert()` in `src/lib.rs`, in order:

1. Extract into a system temporary directory, under the limits below. Entry names
   come back as the book had them, and a book with two files differing only in
   case is refused where the file system cannot hold both.
2. Find and parse the OPF. A package without a unique identifier gets the NCX's
   `dtb:uid`, else a new UUID.
3. With `--webp`, `--target 3.4` or `--image-format`, re-encode images (all
   cores but two, one image each) and rewrite references in XHTML, CSS, SVG
   and the manifest; `--image-format jpeg|png` turns WebP, AVIF and JPEG XL
   images back into JPEG/PNG. `--image-compression` is handed to imagoverto
   as it is (encoding time against size, never quality); a deadline (web) or
   a Stop (desktop) reaches the encoders through imagoverto's `Cancel` token.
   With `--subset-fonts`, after step 7, cut each embedded TrueType/OpenType
   font to the book's characters with skera, checked against the original
   (`src/fonts.rs`, `docs/usage.md`).
4. Raise the package to 3.0, translate EPUB 2 metadata to `<meta refines>`, add
   `dcterms:modified`.
5. Build `nav.xhtml` from `toc.ncx`, which stays for old readers; turn `<guide>`
   into landmarks. Links that lead nowhere are mended or left out
   (`docs/usage.md`).
6. Set HTML5 DOCTYPEs.
7. Write presentational attributes and obsolete elements as CSS, where the book's
   own CSS does not set the property (`docs/usage.md`).
8. Package with `mimetype` first and stored.
9. Run epubsana's EPUB 3 fixes.
10. Write the size report.

## Library

The root crate is usable as a library: build `Options`, call `convert()`, read
`Report`. `read_metadata`, `write_metadata`, `write_metadata_and_cover` and
`read_cover` serve the metadata editor. Modules `meta`, `cover`, `enrich`,
`eparc`, `markdown`, `pdf` and `smart_import` are public, some behind features.
It is not published to crates.io.

## Web service

Modes, in workflow order: Validate, Metadata, Repair, Optimize, then Archive,
Restore, Create EPUB (`import`: PDF or Markdown to EPUB), Smart Import. Validate and Repair run in the browser and the book is not
uploaded. The others are synchronous server endpoints.

- `GET /version` gives `{version, engine, epubveri, commit}`, `GET /config` gives
  Smart Import's state and providers, never a key, `GET /healthz` gives `ok`.
- Static files are `include_str!`/`include_bytes!`: rebuild after any change in
  `static/`.
- The UI ships in 20 languages (`static/i18n.js`: en es tr de fr pt it nl pl cs
  sv ro hu id vi ru uk ja ko zh). A new key goes in every block; there is no English fallback.
- Port 8080 is fixed. Environment variables and the hardening profile are in
  `docs/web-service.md`.
- Import PDF reads a scan by OCR up to 50 pages (`OCR_MAX_PAGES` in
  `epublift-web/src/main.rs`, inside the 120 s request timeout); a longer one is
  refused before OCR starts. The Docker image carries the two OCR models
  (`EPUBLIFT_OCR_MODELS`); change them with paginaverto.
- Smart Import uses Mistral with the operator's own key. The hosted instance has
  none, on purpose (`docs/smart-import.md`).

## Desktop app

`epublift-gui` is an egui app over the same library, offline: books never leave
the machine. Its menu follows the workflow, Library (a remembered folder) and
Validate (one book, kept nowhere) → Metadata → Repair → Optimize, then the
tools eReader (Kobo) and Archive; Settings holds About and Report a problem
(`src/diag.rs`: a note plus the facts it shows in full, opened as a GitHub
issue or copied, never sent by the app; a panic leaves `crash.txt` beside the
settings, offered at the next launch). The web page has the same in its footer.
Create EPUB (`import`) is hidden until PDF import is good enough. The user
guide is `docs/desktop.md`. The look is fixed by a reference design: physical
keys, bead-blasted aluminium, LCD counters, light and dark themes following
the system.

- `src/engine.rs` holds everything without a UI type (scan, the worker pool,
  metadata, palette, grain); `src/draw.rs` the design's parts; `src/main.rs`
  the screens. Each mode's work without UI has its file: `repair.rs`,
  `optimize.rs` (Optimize and eReader), `archive.rs` (the only file that
  touches `.eparc`), `update.rs` (with `update_ui.rs` for its screens);
  `temp.rs` holds results waiting for Save, `naming.rs` the names new books get.
- The UI speaks the web app's 20 languages: one Fluent file per language in
  `locales/` (`en.ftl` is the source; a test holds every file to its ids, so
  there is no English fallback). It follows the system language unless
  Settings picks one. Upper case follows the language (Turkish `i` → `İ`).
- Settings persist as TOML: macOS `~/Library/Application Support/ePubLift/`,
  Linux `$XDG_CONFIG_HOME/epublift/`, Windows `%APPDATA%\ePubLift\`
  (`EPUBLIFT_GUI_SETTINGS` overrides the path). An API key is never written.
  The window opens at 1280 × 800 (at least 980 × 640) and its last size and
  place are kept beside them in `window.ron`.
- Inter (SIL OFL 1.1, `assets/fonts/`) is embedded; scripts it lacks (CJK) come
  from the system's fonts on demand.
- The palette test holds every text colour to WCAG AA on both themes.
- The Library's table shows status (a lamp), title, author, language, EPUB
  version, next step (a key that opens the book there), Done and size; a missing author or language shows as a
  dash in the warning colour. Its counter tiles filter
  the table: Books (all), Ready, Problems, Metadata, and Repair's lines Auto
  and Manual. The first four come from the check and stay; `ask_repair` then
  plans each remaining book's repair on half the cores and keeps the number
  of fixes with the epubsana version (`BookResult::fixes`). A search
  matches title, author or file name, and a column header sorts (first click:
  errors or most work first, A to Z, most first; second click reverses).
  Text sorts with marked letters beside their base letter (Ş with S).
- Settings › Validation picks an EPUB extension profile (dictionary, EDUPUB,
  index, preview: the CLI's `--profile`); a non-standard one is named on
  the Library's status line and applies to batch runs, single re-checks,
  Validate and saved reports. Settings scroll when they outgrow the window.
- The Library reopens the last folder with its last results
  (`library/<key>.json.gz` beside settings.toml). Each start and each return
  to the window rescans by size and modification time only (17 000 books:
  ~65 ms); new and changed books are checked without asking, a book whose
  time changed but content did not keeps its result (SHA-256, taken when it
  was validated), a renamed or moved book is matched by size then hash, and
  the status line sums it up ("25 new and 2 changed checked · 1 no longer
  here"; a click shows them). Results are kept with the epubveri version and
  profile: when either changes, a library over 2 000 books asks before
  checking all again (a record from before the language was kept is checked
  again once). Stored results keep the first 20 places of each kind with the
  true counts; Validate reads a book again in full. Shelf (562 books): record
  208 KB, reopen 29 ms with nothing to check.
- Done: Repair's, Optimize's and Metadata's saves mark the book they wrote
  (repaired, optimized, edited) and an eReader copy marks the book it came
  from (Kobo); the marks are kept in the record and survive checks of the
  same book, including Check all and a new epubveri.
- The next-step key (Library detail, Validate) sends a book with errors and gaps in its core
  metadata (title, author, language, identifier, ISBN) to Metadata first, else
  to Repair; the detail names the gaps. After a save, Metadata's "Continue in
  Repair" hands the saved book on. On the test shelf: 203 to Metadata, 111 to
  Repair, 248 valid.
- A row's context menu shows the book in Finder (a folder elsewhere),
  validates it again in the background, opens its report in Validate, opens
  it in another mode or moves it to the Trash (also ⌘⌫ on macOS, Delete
  elsewhere, not while the search has the keyboard). `src/trash.rs`: macOS
  asks NSFileManager (objc2-foundation; it returns where the book went, and
  Undo renames it back; Finder's AppleScript would need the Automation
  permission), Windows and Linux the `trash` crate (Undo = its
  `restore_all`). Undo never writes over a file in the book's place; it
  brings back the book's record, so Done survives. The detail panel names
  the book's file relative to the library folder.
- Repair all and Organize by author (`src/batch.rs`). Repair all runs
  epubsana on the books the Repair tile's Auto line shows, on all cores but two:
  safe fixes only, or every fix with epubsana's choice (`-y`); up to three
  passes; written only when something changed and errors did not rise, by a
  temporary file beside the book, after the original was renamed into
  `.epublift-backup/<UTC date_time>/<path in the library>`; Undo renames the
  originals back. Organize reads each book's first author (no role or `aut`;
  the part before a `;`; "Unknown" counts as none), groups spellings by a key
  (`Surname, Given` turned round, accents, case, dots and spaces dropped),
  names the folder after the most common spelling (or sort name), never moves
  over a file, moves a KOReader `.sdr` folder with its book, removes folders
  it emptied, and keeps each record (renamed paths keep their results). The
  scan skips hidden folders. Shelf copy (573 books, 313 with errors, 8
  workers, each book also checked before and after): safe fixes changed 68
  (9 valid; their errors 14 916 → 12 471) in 7.6 s, all fixes 252 (126 valid;
  45 161 → 18 992) in 11.6 s, none with more errors by epubveri; Organize read 573 authors in 0.17 s, planned 563 moves into 325
  folders (10 without an author) and made them in 0.08 s; all moved back.
- Findings are shown by kind (same id and rule: over 562 books a median of 8
  findings is 1 kind, the most is 7), three in the Library's detail panel;
  "All findings" or a double-click opens the book in Validate.
- Validate checks one book and keeps nothing (a new drop replaces it): EPUB
  version, errors, warnings and missing metadata on the counters, every kind
  with every place under a filter, the report saved as the family's JSON
  envelope or as text. A book of the Library (same path, or same SHA-256)
  shows "In library" and its row takes the new result; another book can be
  copied into the library folder (never moved; a taken name gets " (2)").
  Several files or a folder dropped on Validate ask: Open in Library (their
  folder) or Check the first. A folder dropped on the Library opens it.
- Metadata saves to a new book, `<name>_meta.epub` next to it or in the folder
  Settings names (`_meta-2.epub`, … when taken), or over the original when
  Settings › Metadata says so. Only changed fields are written, an emptied field is left as it is,
  and sort-as is shown but not edited. The unique identifier is picked from
  the book's identifiers or made new (UUID v5 from the ISBN, else v4; the
  library refuses a change when fonts are obfuscated); a book without one gets
  an amber lamp. The result is
  validated: if it has more errors than the original, it is removed.
- Repair, Optimize, eReader and Archive work into a temporary file and show
  the result; Save writes it (`<name>_repaired.epub`, `<name>_v3.3.epub`,
  `<name>_v3.3.kepub.epub`, `<name>.eparc` / `<name>.epub`; `-2` … when
  taken), Cancel deletes it, quitting deletes what is left, and a start sweeps
  previews an earlier run left. Repair, Metadata and Optimize can write over
  the original instead (Settings, off by default).
- Optimize and eReader take a valid book, or one with errors Repair cannot
  fix when no kind of finding grows (no new fatal; an (id, rule) count may not
  rise, except EPUB 3's image alt text, which EPUB 2 never checked). On the
  shelf after repair: 384 valid, 158 more offered, 31 refused.
- Archive is one mode both ways (the file decides): an archive is offered only
  after it was restored again here and every file inside came back byte for
  byte; a restored book is validated and its errors named.
- Updates: the release list on GitHub, 20 a page from the newest until a
  `gui-v*` release answers (at most 5 pages; other tags ignored), channel
  Stable (no pre-releases) or Beta, default by the build (0.x or a
  pre-release follows Beta); never older, never a skipped version unless
  asked. Download takes `<file>` and `<file>.sig` (raw Ed25519 over the file)
  and writes the file to Downloads only when the signature holds against
  `PUBLIC_KEY_HEX` in `update.rs`; nothing is installed.
- Development hooks (environment): `SPIKE_BENCH=<dir>` validates a folder at
  start and prints timings, `SPIKE_EXIT=1` quits after it, `SPIKE_SHOT=<png>`
  saves a screenshot, `SPIKE_MODE`, `SPIKE_THEME`, `SPIKE_SELECT`, `SPIKE_META`,
  `SPIKE_LANG` set the start state, `SPIKE_EXIT=1` alone reports a library
  run and quits, `SPIKE_SAVE_TITLE` saves a title change, `SPIKE_REPORT=<i>` (with
  `SPIKE_OPEN_ALL=1`) opens a book's report, `SPIKE_SHOW`, `SPIKE_SORT`
  (`<col>` or `<col>r`) and `SPIKE_QUERY` set the table, `SPIKE_FIT=1` reports rows of keys that
  wrap and keys whose label does not fit, `SPIKE_PROBLEM=1|crash` opens Report a
  problem, `SPIKE_LANG_OPEN=1` the language menu. `SPIKE_UPDATE_JSON=<file>` reads a release list from a file
  (`SPIKE_UPDATE_NOTES=1`, `SPIKE_UPDATE_DOWNLOAD=1`; a debug build takes
  `SPIKE_UPDATE_KEY` and `file://` URLs). Any `SPIKE_` variable keeps
  settings and the library from being written.

## Limits

| Limit | Value | Where |
| --- | --- | --- |
| Archive entries | 50,000 | `src/lib.rs` |
| Total uncompressed | 1 GiB | `src/lib.rs` |
| Image dimension | 16,384 px | `src/images.rs` |
| Image allocation | 512 MiB | `src/images.rs` |
| Markdown zip | 5,000 entries, 200 MiB | `src/markdown.rs` |
| Cover | 10 MB | `src/cover.rs` |
| Web upload | 50 MiB | `epublift-web/src/main.rs` |

Request time, result lifetime and the rate limit are in `SECURITY.md`. The CSP is
`script-src 'self' 'wasm-unsafe-eval'`. The rate limit trusts `X-Forwarded-For`
only from a private or loopback peer. Measurements behind the design are in the
guides and in each `CHANGELOG.md` entry, with the versions they ran on.

## Build features

Default: `archival`. Opt-in:

| Feature | Adds |
| --- | --- |
| `metadata` | `meta enrich` |
| `epub34` | `--target 3.4`, with AVIF and JPEG XL images |
| `validate` | `check` |
| `pdf` | PDF import from a text layer |
| `pdf-ocr` | `pdf` plus OCR; models download on first use and are checked by SHA-256 |
| `markdown` | Markdown import |
| `smart-import` | Mistral |
| `zstd-experimental` | Research packaging, not conformant (`docs/zstandard-research.md`) |

Release binaries ship `epub34,metadata,pdf-ocr,markdown,validate`. The web crate
uses `epub34,metadata,pdf,markdown,smart-import`. Others (`*-bench`, `gen-sample`)
are for development.

## Layout

```
src/lib.rs             convert(), Options, Report, limits
src/main.rs            the CLI
src/opf.rs nav.rs      package document, navigation
src/toc_targets.rs     which links of a table of contents lead somewhere
src/images.rs          image conversion and its size and quality rules
src/fonts.rs           --subset-fonts: cut, check, (de)obfuscate
src/presentational.rs  attributes to CSS, guarded by the cascade
src/upgrade_fixes.rs   the upgrade's epubsana pass
src/kepub.rs           kepubverto wrapper
src/meta.rs cover.rs enrich.rs  metadata
src/unique_id.rs       the package's unique identifier
src/eparc.rs           .eparc format
src/epub_writer.rs     EPUB writer the importers share
src/pdf/ markdown.rs smart_import/  importers
src/http.rs            pure-Rust HTTPS client
src/util.rs            parse_xml, shared helpers
src/bin/               development tools
tests/                 integration tests, including the family's CLI conventions
epublift-web/          web service; static/vendor/ is the vendored WASM
epublift-gui/          desktop app (egui)
kobo-webp-plugin/      WebP plugin for Kobo devices
docs/                  user guides; docs/design/ holds design notes
```

## Build and test

MSRV (`rust-version`, equal in every crate) is the lowest Rust the shipped
build compiles with. It rises only when a dependency or our own code needs it,
and the CI `msrv` job builds with exactly it. Release binaries, packages and
the Docker image build on latest stable.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
cargo test --all-targets --locked --features zstd-experimental,pdf-ocr,markdown,smart-import,validate
cargo build --release --locked --features epub34,metadata,pdf-ocr,markdown,validate --bin epublift
docker build -t epublift-web:pre .
```

XML goes through `util::parse_xml`. A change to a flag or behaviour updates its
`docs/*.md` in the same commit.

## Releases

Released from `main` by annotated tag. `cli-vX.Y.Z` fires `release.yml`: a GitHub
Release with five targets, `.deb`, `.rpm` and `.sha256` files. `web-vX.Y.Z` fires
`docker.yml`: the image, and a GitHub Release not marked latest.
`gui-vX.Y.Z` fires `gui-release.yml`: the desktop app for macOS (universal),
Windows x64 and Linux x64/arm64, each file with a `.sig` (Ed25519, checked
against the key in `epublift-gui/src/update.rs` before publishing) and a
`.sha256`, as a GitHub Release not marked latest, a pre-release while 0.x.
Run by hand without a tag, it builds and signs only.
Each release takes its notes from the `CHANGELOG.md` section whose heading
contains the exact tag.

## Licence

AGPL-3.0-or-later. The imazen `zen*` codecs are AGPL-or-commercial, so a permissive
relicense is not possible while they are linked. The desktop app embeds the Inter
typeface under the SIL Open Font License 1.1 (`epublift-gui/assets/fonts/`).
Each component lists the crates it links and their license texts:
`THIRD-PARTY-LICENSES.txt` (CLI; in the release archives, `.deb` and `.rpm`),
`epublift-web/static/THIRD-PARTY-LICENSES.txt` (served at
`/third-party-licenses.txt`) and `epublift-gui/assets/THIRD-PARTY-LICENSES.txt`
(the desktop's About). `python3 -I epublift-gui/tools/third_party.py` writes all
three; run it after a dependency change.
