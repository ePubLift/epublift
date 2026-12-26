# Changelog

All notable changes to **epublift** are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

The CLI, the web service and the desktop app version independently (`cli-v*` /
`web-v*` / `gui-v*`); entries are tagged with the component they belong to.

## [Unreleased]

### Fixed (CLI)
- `repair --dry-run` no longer says that what remains needs a person to decide
  when every fix is a safe one. It says what the real run would do, and how
  many fixes need a decision. It shows the book's counts once, as "Now",
  instead of an "After" that was always the same as "Before". Exit codes and
  JSON are unchanged.

### Fixed (web)
- An error message names the file you sent, no longer the server's temporary
  folder.

### Fixed (desktop)
- Windows: **Report a problem › Open on GitHub** opens the issue with the
  report in it. Windows cut the address, so the page came up without it.
- About no longer names Google Books: the app looks books up on Open Library
  only.
- Optimize and eReader: the lines under "Why the size changed" are no longer
  cut in languages with longer words.
- Turkish: metadata is called "Üst veri" everywhere.

### Documentation
- [Privacy](docs/privacy.md): what the desktop app sends, keeps and leaves to
  you.

## [gui-v0.13.0] - 2026-12-26

A test release: the Windows app gets ready for the Microsoft Store.

### Added (desktop)
- Windows: a package for the Microsoft Store (MSIX) is now built beside the
  zip. It is not in the Store yet, and this release does not contain it. In
  that package the app leaves updates to the Store and never asks GitHub;
  Settings and About say so.

### Changed (desktop)
- Windows: the program file itself now states that the app is sharp on every
  display and needs no administrator rights.

## [cli-v7.7.1] - 2026-12-26

Security: PDF import refuses more PDFs made to fill the memory.

### Security (CLI)
- PDF import refuses more PDFs made to fill the memory (paginaverto 0.3.12).
  A 7 KB file that took 688 MB is now refused at once.

### Changed (CLI)
- PDF import on paginaverto 0.3.12: newer OCR engine (ocrs 0.14, rten 0.28)
  and image decoders. On a 292-page scan the text is the same as before.

## [web-v1.49.1] - 2026-12-26

Security: PDF import refuses more PDFs made to fill the memory.

### Security (web)
- PDF import refuses more PDFs made to fill the memory (paginaverto 0.3.12).
  A 7 KB file that took 688 MB is now refused at once.

### Changed (web)
- PDF import on paginaverto 0.3.12: newer OCR engine (ocrs 0.14, rten 0.28)
  and image decoders. On a 292-page scan the text is the same as before.
- The engine is cli-v7.7.1's.

## [cli-v7.7.0] - 2026-12-20

epubveri 0.61, epubsana 0.54 (six new fixes), every dependency at its newest release.

### Changed (CLI)
- Validation by epubveri 0.61.0. Media Overlays: a `body` or `seq` with no
  `par` or `seq`, and a `par` with no `text`, are now errors, as EPUB 3.3
  requires. No longer errors: a second `dcterms:modified` with `refines`, a
  `media` list ending in a comma, and a rootfile `full-path` starting with `/`
  (now RSC-026, and the rest of the book is checked). EPUB 2 gains SPEC-010
  and SPEC-011. A character reference to a code point XML forbids now says
  which one and why.
- `repair` on epubsana 0.54.0. These fixes are applied without asking: an
  EPUB 2 NCX with no `dtb:uid` gets the package identifier; a rootfile path
  loses its leading `/`; an empty EPUB 2 `<guide>` is removed. These ask
  first: `panose-1` is deleted from an EPUB 2 `@font-face`; a CSS
  declaration whose value no CSS level has (`font-style: bold`) is deleted;
  a package with no `dc:identifier` gets the NCX's `dtb:uid`. A name inside
  a comment, PI or CDATA is no longer "fixed" as a missing `;`. The first
  three also run in the upgrade's final pass.
- kepubverto 0.9.2, imagoverto 0.2.2, paginaverto 0.3.10, styloria 0.26.0
  and zip 9.10.0: dependencies only, output unchanged. On the 452-book shelf
  the upgrade grades the same as cli-v7.6.0 on every book. All other
  dependencies are at their newest release (walkdir 3, structured-zstd 0.5;
  `.eparc` archives read and write as before, in both directions).

## [web-v1.49.0] - 2026-12-20

epubveri 0.61 and epubsana 0.54 in the browser; Optimize on cli-v7.7.0's engine.

### Changed (web service)
- The browser's Validate and Repair run epubveri 0.61.0 and epubsana 0.54.0,
  the same versions as the CLI.
- Optimize, Metadata, Archive and Import on cli-v7.7.0's engine: validation
  by epubveri 0.61.0, Kobo output by kepubverto 0.9.2, images by imagoverto
  0.2.2.

## [gui-v0.12.0] - 2026-12-20

egui 0.38; cli-v7.7.0's validation and repair.

### Changed (desktop)
- egui and eframe 0.38, rfd 0.18. On Linux the file dialogs reach the desktop
  portal through the system's `libdbus-1` (loaded at run time, as every
  desktop has it), and fall back to zenity without it. Validation, Repair and
  Kobo output as in the CLI above.

## [cli-v7.6.0] - 2026-12-19

`--image-compression`; image links rewritten only where whole; UTF-16 and other encodings handled (#81); epubveri 0.59, epubsana 0.53, imagoverto 0.2.1.

### Added (CLI)
- `--image-compression smaller|balanced|faster` on the default command: how
  much encoding time is spent on a smaller image file when images are
  re-encoded. `smaller` takes longer (AVIF about seven times as long as
  `balanced`, the default); quality and dimensions never change. Measured on
  421 book covers: AVIF 73% smaller than the originals against 70% at
  `balanced`, median 5.5 s per cover against 1.1 s.

### Fixed (CLI)
- The upgrade no longer breaks a page whose `<html>` declares its namespace in
  single quotes or with spaces around `=` (`xmlns='…'`, `xmlns = "…"`): it
  added a second `xmlns`, which made the page unreadable XML (#81).
- A UTF-16 page or package document is now written as UTF-8 with every
  character kept, its declaration and `<meta>` charset updated; before, its
  text came out garbled, or the upgrade stopped on a UTF-16 package document.
  A page in another encoding (ISO-8859-1 and the like, which EPUB does not
  allow) is now left exactly as it is, with a warning, instead of having its
  accented letters turned into U+FFFD (#81). The upgrade no longer rewrites a
  page it did not change.
- Converting images no longer breaks links whose address only contains an
  image's name: when `a.jpg` became `a.webp`, a link to a page named
  `a.jpg.wrap.xhtml`, or to another image `ba.jpg`, was renamed too while
  the file kept its name, so a valid book came out with "not in the
  publication" errors (seen in Project Gutenberg books). Only whole
  references are rewritten now.
- A link whose address has `&lang=` (or another entity name) without a
  semicolon keeps its address: the upgrade's repair pass now writes
  `&amp;lang=` instead of turning it into `〈` (epubsana 0.53.0; #81, second
  part). In the web service's and the desktop's Repair as well.

### Changed (CLI)
- Validation by epubveri 0.59.0: a character reference to a surrogate or above
  U+10FFFF, and a processing instruction named `xml` in any case, are now
  fatal (epubcheck 5.4.0 agrees), so a book known as valid may be reported
  invalid for one of them.
- Images by imagoverto 0.2.1: AVIF is encoded by zenravif, and an image's
  colour profile is kept instead of being converted to sRGB.
- kepubverto 0.9.1: in a KEPUB's navigation document, a link that holds only an
  image no longer gets a `koboSpan`, which made a valid book invalid.
- paginaverto 0.3.9 (dependencies only; PDF import output unchanged).

## [web-v1.48.0] - 2026-12-19

The AVIF deadline stops the encode instead of guessing; cli-v7.6.0's fixes; epubveri 0.59 and epubsana 0.53 in the browser; the new icon in the header.

### Changed (web service)
- The browser's Validate and Repair run epubveri 0.59.0 and epubsana 0.53.0,
  the same as the CLI.
- The 90-second AVIF deadline now stops an AVIF encode still running then
  (within milliseconds) and encodes that image as WebP; before, it guessed
  each encode's time from the image's size and could guess wrong both ways.
- The page's header shows the ePubLift icon (the grey and orange ribbons over
  the page) instead of the old document mark, as the favicon already did.
- Optimize runs cli-v7.6.0's engine:
  validation by epubveri 0.59.0, images by imagoverto 0.2.1 (AVIF by
  zenravif, colour profiles kept), Kobo output by kepubverto 0.9.1.

### Fixed (web service)
- The upgrade no longer breaks a page whose `<html>` declares its namespace in
  single quotes or with spaces around `=` (`xmlns='…'`, `xmlns = "…"`): it
  added a second `xmlns`, which made the page unreadable XML (#81).
- A UTF-16 page or package document is now written as UTF-8 with every
  character kept, its declaration and `<meta>` charset updated; before, its
  text came out garbled, or the upgrade stopped on a UTF-16 package document.
  A page in another encoding (ISO-8859-1 and the like, which EPUB does not
  allow) is now left exactly as it is, with a warning, instead of having its
  accented letters turned into U+FFFD (#81). The upgrade no longer rewrites a
  page it did not change.
- Converting images no longer breaks links whose address only contains an
  image's name: when `a.jpg` became `a.webp`, a link to a page named
  `a.jpg.wrap.xhtml`, or to another image `ba.jpg`, was renamed too while
  the file kept its name, so a valid book came out with "not in the
  publication" errors (seen in Project Gutenberg books). Only whole
  references are rewritten now.
- A link whose address has `&lang=` (or another entity name) without a
  semicolon keeps its address: the upgrade's repair pass now writes
  `&amp;lang=` instead of turning it into `〈` (epubsana 0.53.0; #81, second
  part). In the web service's and the desktop's Repair as well.

## [gui-v0.11.0] - 2026-12-19

Smallest image compression with no time limit; Stop and an image counter in Optimize; cli-v7.6.0's fixes.

### Added (desktop)
- Settings › Optimize › **Compression**: *Balanced* or *Smallest* (slow, no
  time limit), when images are converted to WebP, AVIF or JPEG XL.
- While Optimize or eReader runs, the status line counts the images done, and
  **Stop** ends the run at once without writing anything.

### Fixed (desktop)
- The upgrade no longer breaks a page whose `<html>` declares its namespace in
  single quotes or with spaces around `=` (`xmlns='…'`, `xmlns = "…"`): it
  added a second `xmlns`, which made the page unreadable XML (#81).
- A UTF-16 page or package document is now written as UTF-8 with every
  character kept, its declaration and `<meta>` charset updated; before, its
  text came out garbled, or the upgrade stopped on a UTF-16 package document.
  A page in another encoding (ISO-8859-1 and the like, which EPUB does not
  allow) is now left exactly as it is, with a warning, instead of having its
  accented letters turned into U+FFFD (#81). The upgrade no longer rewrites a
  page it did not change.
- Converting images no longer breaks links whose address only contains an
  image's name: when `a.jpg` became `a.webp`, a link to a page named
  `a.jpg.wrap.xhtml`, or to another image `ba.jpg`, was renamed too while
  the file kept its name, so a valid book came out with "not in the
  publication" errors (seen in Project Gutenberg books). Only whole
  references are rewritten now.
- A link whose address has `&lang=` (or another entity name) without a
  semicolon keeps its address: the upgrade's repair pass now writes
  `&amp;lang=` instead of turning it into `〈` (epubsana 0.53.0; #81, second
  part). In the web service's and the desktop's Repair as well.

### Changed (desktop)
- Validation by epubveri 0.59.0: a character reference to a surrogate or above
  U+10FFFF, and a processing instruction named `xml` in any case, are now
  fatal (epubcheck 5.4.0 agrees), so a book known as valid may be reported
  invalid for one of them.
- Images by imagoverto 0.2.1: AVIF is encoded by zenravif, and an image's
  colour profile is kept instead of being converted to sRGB.
- kepubverto 0.9.1: in a KEPUB's navigation document, a link that holds only an
  image no longer gets a `koboSpan`, which made a valid book invalid.
- paginaverto 0.3.9 (dependencies only; PDF import output unchanged).

## [gui-v0.10.0] - 2026-12-18

### Added (desktop)
- Metadata: the Published calendar has **Month only** beside *Year only*, for a
  book that names a month and a year ("May 2019"); it is written `YYYY-MM`.
- Windows: `ePubLift.exe` carries the app's icon, name and version, so
  Explorer, the taskbar and Task Manager show them.
- Linux: the download has `add-to-menu.sh`, which puts ePubLift with its icon
  in the applications menu (your user only; `--remove` takes it out). An app
  updated from inside does not get it; download the `.tar.gz` once for it.

### Changed (desktop)
- Metadata: a publication date shows its month in words in every European
  language, Turkish and Indonesian, as English did ("14 Kasım 2026", not
  "14.11.2026"), so day and month cannot be confused. Vietnamese writes
  "14 tháng 11, 2026"; Japanese, Korean and Chinese stay year first. The date
  in the book keeps its form.
- Library: the EPUB column is now **Format** and says "EPUB 3.0" or
  "KEPUB 3.0", so a book and its Kobo copy can be told apart; sorting by it
  puts the KEPUBs together. **Done** no longer says "Kobo" on the book a copy
  was made from: that file is still an EPUB.

## [gui-v0.9.1] - 2026-12-16

### Fixed (desktop)
- A page that had a book open went on showing it as it was before another
  page, Repair all or another program wrote over the file: after Optimize made
  an EPUB 2 book EPUB 3, Metadata still said its subtitle was for EPUB 3 only.
  Pages now read a changed book again when you come back to them or to the
  window. Metadata keeps edits you have not saved.
- With "Overwrite original", a preview waiting in Optimize or Repair could be
  saved over metadata saved after it, and undo that edit. Such a preview is
  now dropped and the book opened as it is.

## [gui-v0.9.0] - 2026-12-16

### Changed (desktop)
- Library: a book's **Next step** is now a key. One click on Metadata or
  Repair in the table opens that book there; nothing changes until you save.
  The ticked books stay ticked. A ready book shows the word alone, as before.
  The box below the table no longer repeats that key.
- Optimize: after Save, **Open in Library** takes the place of *Continue in
  eReader*: a Kobo copy is for those who have a Kobo, not the next step of
  every book. The eReader key on the left opens the book Optimize just saved,
  also when it was saved outside the library folder, until another book is
  selected in the Library.
- Library: the counters are now Books, Ready, **Problems**, Metadata and
  **Repair**. The first four are final once the check ends. Repair has two
  lines, **Auto** and **Manual**, which count up while the app asks in the
  background which books Repair has a fix for (kept, and asked again only
  when the book or epubsana changes). Each counter and line shows its books.
- Library: a book whose problems have no automatic fix says **Manual fix**
  instead of offering Repair, and Repair all leaves it out; until that is
  known its next step is "…". On a shelf of 571 books Repair had been
  offered for 172; for 120 of them there was nothing it could fix.
- Search boxes (Library, book language): an **×** at the right clears the text
  and keeps the cursor there. In the Library, Esc in the box does the same.
- Metadata: the book language list no longer cuts off its last row when only
  a few languages match.
- Repair: where there is nothing to fix, the page now has a way on: **All
  findings** opens the book's report in Validate when problems are left, and
  **Open in Library** goes back to the book's row.

### Fixed (desktop)
- Library: in a narrow window the keys of the top row covered the folder's
  name, and in some languages each other. Where they do not fit, Edit
  metadata, Rename and Organize by author move into the menu of one **⋯** key.
- Optimize offered to save, even over the original, a book it had not
  changed (one optimized before): only the modification date was new, and
  "Why the size changed" stood empty. It now says the book is already
  optimized and offers nothing to save.

## [cli-v7.5.0] - 2026-12-14

AVIF back for EPUB 3.4; `--image-format jpeg|png`; Kobo books keep their own styles.

### Changed (CLI)
- **AVIF output is back**, through imagoverto 0.1.8: `--image-format avif`
  writes AVIF instead of being refused, `--image-format best` tries AVIF
  besides WebP and JPEG XL, and the `--target 3.4` default sends photos
  (JPEG sources) to **AVIF** instead of JPEG XL; line-art (PNG) stays WebP.
  On 548 shelf books the default's images came to 41.4% of the original
  against 44.0% with JPEG XL, and no AVIF came out broken. AVIF is slower:
  about 15× a WebP per image. AVIF is lossy only and written in sRGB (a
  source with another profile is converted).
- A book's images are converted **on all cores but two** at once, one image
  per core, instead of one after another; the book comes out the same.
- An ISBN whose last digit does not match the others is refused with the
  digit it should end in: "'9780140328722' is not a valid ISBN: its last
  digit does not match the others (with these digits it should end in 1)".
  Exit codes are unchanged.
- **kepubverto 0.9.0**: a `--kepub` book keeps its own CSS working inside
  Kobo's `div#book-columns > div#book-inner` wrapper. A selector naming a
  child of `body` (`body.titleleaf > p`) gets a twin through the wrapper,
  and the wrapper takes its text properties from `body`, so a book's `div`
  rules no longer restyle the whole text. On kepubverto's 730-book shelf:
  no epubveri finding added, spans unchanged.

### Added (CLI)
- **`--wrapper-style-fixes <on|off>`** (default `on`), with `--kepub` on
  the default command and on `restore`: `off` leaves the book's CSS as
  kepubify does, byte for byte kepubverto 0.8.0's output. Refused without
  `--kepub` (exit 2).
- **`--image-format jpeg`** turns WebP, AVIF and JPEG XL images back into
  JPEG (PNG where they are lossless or transparent), for readers that show
  none of them; **`--image-format png`** makes them all PNG. JPEG and PNG
  images stay as they are, and the result is kept even when larger. Works
  with `--kepub`, for a Kobo copy whose pictures show. Tried on 60 books
  made from 20 shelf books (WebP, AVIF and JPEG XL copies): no new-format
  image left, no error added.

## [web-v1.47.0] - 2026-12-14

AVIF and JPEG choices; Kobo books keep their own styles; seven more languages; Report a problem.

### Added (web service)
- **Keep the book's styles on Kobo**, shown with Kobo `.kepub` output in
  Optimize and Restore, on by default: the book's own CSS keeps working
  inside Kobo's wrapper (kepubverto 0.9.0); off leaves it as kepubify does.
  In every language.
- **Seven more languages**: Czech, Swedish, Romanian, Hungarian,
  Indonesian, Vietnamese and Ukrainian, for 20 in all. The date field
  takes year-first dates in Swedish and Hungarian.
- An **AVIF** choice under EPUB 3.4 in Optimize. An image whose AVIF would
  not be done within 90 seconds of the upload is encoded as WebP instead,
  so the request stays within its 120-second limit; the result then says
  how many images became WebP, in every language.
- A **JPEG** choice under EPUB 3.3 in Optimize, as `--image-format jpeg`:
  WebP, AVIF and JPEG XL images become JPEG (PNG when lossless or
  transparent), JPEG and PNG images stay; with Kobo `.kepub` output a WebP
  book comes out as a copy a stock Kobo shows. In every language.
- A book's images are converted on several cores at once: all cores but
  two, shared among the conversions running at the time.
- **Report a problem** in the footer: a box for your note, and below it
  the whole text that goes with it (page version, browser, language, mode
  and options, the picked book's size, Validate's finding codes, the errors
  shown since the page opened; the book's name only if you tick the box).
  The page sends nothing: **Open on GitHub** opens a filled-in issue,
  **Copy** copies the text. In every language.
- Metadata's ISBN lookup says when only the ISBN's last digit is off, and
  which digit the others call for, instead of a lookup that finds nothing.
  In every language.

## [gui-v0.8.0] - 2026-12-14

AVIF and JPEG choices; Kobo books keep their own styles; seven more languages; Report a problem.

### Changed (desktop app)
- **Optimize** and **eReader** convert a book's images on as many cores as
  Settings › cores gives the app (all but two by default), instead of one.
- **AVIF** joins JPEG XL as an image format for EPUB 3.4 in Settings ›
  Optimize. It is slower than the others (about 15× WebP per image).
- **Library**: a plain click on a row shows that book below and leaves the
  ticked books ticked; before, it cleared them. Escape still clears them.

### Added (desktop app)
- **Settings › eReader › Book styles** for a Kobo copy: *Kept working* (the
  default) keeps the book's own CSS working inside Kobo's wrapper
  (kepubverto 0.9.0); *As kepubify* leaves it as kepubify does. In every
  language.
- **Seven more languages**, as on the web: Czech, Swedish, Romanian,
  Hungarian, Indonesian, Vietnamese and Ukrainian, for 20 in all. The
  language menu lays them out in columns when the window is short.
- **JPEG** as an image format for EPUB 3.3 in Settings › Optimize, and in
  Settings › eReader for a Kobo: WebP, AVIF and JPEG XL images become JPEG
  (PNG when lossless or transparent), JPEG and PNG images stay, so a stock
  Kobo shows a WebP book's pictures.
- **Settings › Report a problem**: a box for your note, and below it the
  whole text that goes with it (app version, system, language, mode and
  settings, the open book's shape: size, EPUB version, files by type,
  finding codes; the errors shown since the app started, folder names taken
  out; the book's file name only if you tick the box). Nothing is sent by
  the app: **Open on GitHub** opens a filled-in issue in your browser,
  **Copy** copies the text. After a crash, the next launch opens it with
  the crash details. In every language.
- Metadata says when only the ISBN's last digit is off, and which digit
  the others call for, on Save and on Fill gaps. In every language.

## [cli-v7.4.0] - 2026-12-14

Embedded fonts cut to the characters the book uses, with `--subset-fonts`.

### Added (CLI)
- `--subset-fonts` (default command and `restore`) cuts each embedded
  TrueType/OpenType font down to the characters the book uses, with skera
  (fontations, pure Rust). Every cut font is checked against the original:
  each character the book uses still draws with the same outline and
  advance, and kerning, ligatures and the licence names stay; a font that
  fails, is not smaller, or whose licence forbids subsetting is kept as it
  is. Obfuscated fonts are cut and obfuscated again. A format 4 character
  map labelled as format 12's (Unicode encoding 4, Windows 10) is cut under
  its proper label, where the subsetter would otherwise drop it. Off by
  default, as some licences forbid changing a font. On 255 test books with
  fonts: 541.1 → 427.2 MiB (−21.1%), 1,330 fonts cut, 18 kept by the check;
  validation findings unchanged in every book.
- `THIRD-PARTY-LICENSES.txt`: the crates the CLI links and their license
  texts, in every release archive and in the `.deb` and `.rpm`
  (`/usr/share/doc/epublift/`).

### Changed (CLI)
- Timestamps (`dcterms:modified`, the report's time, an archive's
  creation time) come from jiff instead of chrono, which is unmaintained
  (RUSTSEC-2026-0543). The released binary still links chrono through the
  PDF import's lopdf.

### Fixed (CLI)
- The Windows zip's `.sha256` is now `<hash>  <name>`, which `shasum -c` and
  `sha256sum -c` read (it was certutil's output).
- A book with a JPEG and a PNG of the same name (`a.jpeg`, `a.png`) lost one
  of them to `--webp` or `--target 3.4`: both became `a.webp`, the second
  written over the first, and two manifest items named one file (OPF-074).
  The second is now `a-2.webp`. 17 shelf books (36 images) have such pairs.

## [web-v1.46.0] - 2026-12-14

Smaller fonts in Optimize; Metadata edits the description as plain text.

### Added (web service)
- Optimize and Restore › Modernize: **Smaller fonts** cuts each embedded
  font to the characters the book uses, as the CLI's `--subset-fonts`
  (cli-v7.4.0). Off by default; in all 13 languages.
- `/third-party-licenses.txt`: the crates the service links and their
  license texts, linked from the page in all 13 languages.

### Changed (web service)
- **Metadata** shows the description as plain text, not as the HTML many
  books (most from Calibre) hold it in, with a note in all 13 languages when
  it also has italic, bold or links, which an edit drops. An unedited
  description is left as it was; an edited one is written as HTML paragraphs
  when the book's was HTML, as plain text otherwise, as the desktop app does.
- Optimize runs on cli-v7.4.0's engine.

### Fixed (web service)
- A book with a JPEG and a PNG of the same name lost one of them when
  Optimize converted images (the engine's fix in cli-v7.4.0).

## [gui-v0.7.0] - 2026-12-14

Smaller fonts in Optimize.

### Added (desktop app)
- Settings › Optimize › **Fonts**: *Cut to the book* cuts each embedded
  font to the characters the book uses, as the CLI's `--subset-fonts`
  (cli-v7.4.0). Off by default; in all 13 languages.

### Changed (desktop app)
- Optimize runs on cli-v7.4.0's engine. The app no longer links chrono
  (RUSTSEC-2026-0543, unmaintained); timestamps come from jiff.

### Fixed (desktop app)
- A book with a JPEG and a PNG of the same name lost one of them when
  Optimize converted images (the engine's fix in cli-v7.4.0).

## [gui-v0.6.1] - 2026-12-11

Tick boxes select books in the Library. On Windows and Linux, this is the
first version 0.6.0 can install by itself with Update and restart.

### Added (desktop app)
- A **tick** left of each book in the Library selects it without ⌘-click
  (Ctrl-click); Shift with a tick selects every book from the last one. The
  tick over the table selects every book shown, or none once they all are.
  The status line counts the selected books.

### Changed (desktop app)
- **Rename** and **Edit metadata** take the selected books even when only one
  is selected; before, a single selected book made them take every book
  shown. With nothing selected they still take every book shown, and the
  preview's line now says so first ("No selection: all 8 books shown").

## [web-v1.45.1] - 2026-12-11

The hosted instance moves to epublift.veripublica.org.

### Changed (web service)
- The hosted instance moves to <https://epublift.veripublica.org>; the page
  footer and the docs name the new address. The old address,
  epublift.itpax.net, keeps working.

## [gui-v0.6.0] - 2026-12-10

Several books at once in the Library: Rename and Edit metadata, with a
preview and Undo. Update and restart on Windows and Linux too.

### Added (desktop app)
- **Several books at once** in the Library: ⌘-click (Ctrl-click), Shift-click
  and ⌘A select rows. **Rename** names the selected books (or every book
  shown) from their metadata, Title - Author or Author - Title, in their own
  folders. **Edit metadata** sets author, sort name, series, number in
  series, publisher, language, subjects, translators, editors and
  illustrators alike in all of them, and can rename the files too. Both show
  every change before they make it; edited books are written over with their
  originals kept in `.epublift-backup/`, and Undo (or ⌘Z) reverses the whole
  job.
- **Update and restart** on Windows and Linux too: the new version is
  downloaded, its signature checked, put in place of the app and started.
  When the app's folder is not writable (on Windows, `C:\Program Files`), the
  update is saved to Downloads as before.
- ⌘Z (Ctrl+Z on Windows and Linux) undoes Move to Trash, Repair all and
  Organize by author in the Library, as long as the status line offers Undo.

### Fixed (desktop app)
- The Library could show a book under a name it no longer had (and miss
  others) when a check still running finished a book after the folder had
  changed, for example after Undo of Organize by author.
- A long status line in the Library (such as the system's reason why a book
  could not be moved to the Trash) no longer runs over the search field: it
  is cut to fit, and shows whole when the pointer rests on it.

## [cli-v7.3.0] - 2026-12-10

PDF import takes out decorated page numbers too.

### Changed (CLI)
- PDF import reads through paginaverto 0.3.8: page numbers printed with
  something around them (`- 12 -`, `~ 12 ~`, or a number with a short running
  head) are taken out too, and a paragraph they split across two pages is
  joined again. On 12 test PDFs one book changed: 50 page numbers with their
  running head gone, 36 paragraphs joined, 3 hyphenated words made whole; the
  other 11 are unchanged.

## [web-v1.45.0] - 2026-12-10

Import PDF takes out decorated page numbers too; the image runs on Alpine 3.25.

### Changed (web service)
- Import PDF takes out decorated page numbers too (paginaverto 0.3.8).
- The image runs on Alpine 3.25.

## [gui-v0.5.0] - 2026-12-10

The checks and repairs of cli-v7.2.0: EPUB 2 style sheets are held to CSS2.

### Changed (desktop app)
- Validate and the Library (epubveri 0.58.0) check an EPUB 2 book's style
  sheets against CSS2 (CSS-008), so some EPUB 2 books that passed before
  now need repair; Optimize's upgrade to EPUB 3 clears these findings.
- Repair (epubsana 0.52.0) fixes five of them in EPUB 2 books and removes an
  end tag that closes no element; see cli-v7.2.0.
- eReader (Kobo) uses kepubverto 0.8.0; the output is the same.

## [cli-v7.2.0] - 2026-12-10

EPUB 2 style sheets are held to CSS2, and repair fixes five of the findings.

### Changed
- `check` (epubveri 0.58.0): an EPUB 2 book's style sheets are checked
  against CSS2, as the EPUB 2 specification asks. What goes beyond it
  (`::before`, `rem`, `vh`, `white-space: pre-wrap`, CSS3 properties, …) is
  reported as CSS-008, so some EPUB 2 books that passed before no longer do.
  Upgrading to EPUB 3 clears these findings.
- `repair` (epubsana 0.52.0) fixes five of them in EPUB 2 books: without
  asking, `border-…: currentColor` dropped, `::after` → `:after`, `grey` →
  `gray`, `overflow: unset` → `visible`, `@charset utf-8;` quoted; after
  asking, an unused `@namespace` rule removed. It also removes, without
  asking, an end tag that closes no element (e.g. a second `</div>`), where
  an HTML parser drops the same tag.
- `--kepub` uses kepubverto 0.8.0; the output is the same.

### Security
- serde_json 1.0.157 (RUSTSEC-2026-0649, -0650, -0659: a deep JSON value
  could overflow the stack; a raw value read from a map skipped validation).
- serde 1.0.230 and ecdsa 0.17.1 replace releases withdrawn from crates.io
  (serde 1.0.229, ecdsa 0.17.0).

## [web-v1.44.0] - 2026-12-10

Validate holds EPUB 2 style sheets to CSS2; Repair fixes five of the findings.

### Changed (web service)
- Validate and Repair run epubveri 0.58.0 and epubsana 0.52.0 in the
  browser, Optimize runs cli-v7.2.0's engine: the changes listed under
  cli-v7.2.0 apply here too.

## [web-v1.43.0] - 2026-12-10

The page wears the desktop app's icon; dependency fixes.

### Added (web service)
- The same icon as the desktop app, as the page's favicon and home-screen icon.

### Security
- serde_json 1.0.157 (RUSTSEC-2026-0649, -0650, -0659: a deep JSON value
  could overflow the stack; a raw value read from a map skipped validation).
- serde 1.0.230 and ecdsa 0.17.1 replace releases withdrawn from crates.io
  (serde 1.0.229, ecdsa 0.17.0).

## [gui-v0.4.1] - 2026-12-10

Dependency fixes only; the app works as in gui-v0.4.0.

### Security
- serde 1.0.230 and ecdsa 0.17.1 replace releases withdrawn from crates.io
  (serde 1.0.229, ecdsa 0.17.0).

## [gui-v0.4.0] - 2026-12-08

The Library repairs many books at once and sorts them into author folders.

### Added (desktop app)
- **Repair all** in the Library: with Needs repair chosen, repair the books
  shown in place, with the safe fixes or with every fix. Each original is
  kept in the hidden `.epublift-backup` folder of the library; **Undo** puts
  them all back.
- **Organize by author** in the Library: every book into a folder named
  after its first author ("Jane Austen" or "Austen, Jane"), shown first and
  then moved, with **Undo**. Spellings of one author share a folder; a
  KOReader `.sdr` folder moves with its book; books without an author stay.

### Changed (desktop app)
- The Library no longer looks into hidden folders (`.Trashes`, `.kobo`, the
  backup folder).

### Security
- serde_json 1.0.157 (RUSTSEC-2026-0649, -0650, -0659: a deep JSON value
  could overflow the stack; a raw value read from a map skipped validation).

## [gui-v0.3.1] - 2026-12-06

Extra copies of a book leave the Library for the Trash, with Undo.

### Added (desktop app)
- **Move to Trash** in the Library: a row's menu, or ⌘⌫ on macOS and Delete on
  Windows and Linux. The book goes to the system's Trash (Recycle Bin), never
  deleted for good; the status line offers **Undo** for a minute, and the next
  book is selected, so extra copies go one key at a time.
- The Library's detail names the selected book's file, which tells two copies
  of a book apart.

## [gui-v0.3.0] - 2026-12-06

The folder of books becomes the Library; Validate checks one book on its own.
The app has an icon. The first version that 0.2.4 on macOS installs by itself.

### Added (desktop app)
- **Library.** The remembered folder has its own screen, first in the menu.
  Each book shows its author, language, next step (Metadata, then Repair) and
  what the app has done to it (**Done**: repaired, optimized, edited, Kobo
  copy). The counters count books by next step (ready, needs metadata, needs
  repair) and filter the table. **Check all** checks every book again; a
  missing author or language shows as an amber dash. With no folder chosen, a
  start panel asks for one.
- **Validate checks one book** and keeps nothing: drop it or open it; a new
  one replaces it. Its counters show the EPUB version, errors, warnings and
  missing metadata; below is the full report, saved as JSON or text. **Copy to
  library** copies the book into the Library's folder (the original stays
  where it is); a book already there shows **In library**. Several files or a
  folder dropped on Validate ask: **Open in Library** or **Check the first**.
- **An icon.** The app had none: macOS showed a blank app in the Dock,
  Applications and the disk image. Now a grey and an orange bookmark ribbon over
  the app's LCD page, the orange one higher. It is also the window's icon on
  Windows and Linux.

### Changed (desktop app)
- A book's report opens in Validate (double-click in the Library, or All
  findings). Hints that said "in Validate" now say "in the Library".
- The first start after the update checks the library once from scratch (the
  record now keeps each book's language): 575 books in about 4 s.

## [gui-v0.2.4] - 2026-12-06

On macOS the app now updates itself: Update and restart puts the new version in
place and starts it again. A disk image to install from.

### Added (desktop app)
- **macOS: Update and restart.** The update downloads the new version, checks
  its signature against the key built into the app, puts it in place of the
  app and starts it again. When the app cannot replace itself (started from
  Downloads, where macOS runs a read-only copy, or kept in a folder the user
  may not write to), the verified file is saved to Downloads and shown, as
  before, and the notice says why. Windows and Linux still download.
- **macOS: a disk image** (`ePubLift-<version>-macos.dmg`) to install from: drag
  the app onto Applications. The zip stays, for the update.

This version still arrives the old way (Download, then replace the app); the
updates after it install themselves.

## [gui-v0.2.3] - 2026-12-06

The checks, repairs and conversions of cli-v7.1.0: stricter checks, more
repairs, and an upgrade that leaves fewer new errors behind.

### Changed (desktop app)
- Validate, Repair, Optimize and eReader run epubveri 0.56.0, epubsana 0.50.0,
  kepubverto 0.7.1 and imagoverto 0.1.6, the same as cli-v7.1.0. Validate: in
  an EPUB 2 book, a CSS declaration with no value (`font-weight: ;`) is an
  error, as in epubcheck; `DATA:` URLs are read as `data:`. Repair: an `is`
  attribute that can never take effect and `xsi:schemaLocation` are removed
  without a question; it asks before removing the full stop that ends a link's
  host, before turning `http://name@example.com` into a mail link, and before
  deleting `direction: inherit` in a `style` attribute. eReader leaves out the
  `__MACOSX/` folder and `.DS_Store` files a Mac's archiver adds.
- The family's libraries are listed under AGPL-3.0-only alone in About's
  third-party licenses. epublift stays AGPL-3.0-or-later.

### Fixed (desktop app)
- Optimize no longer copies dead links from `toc.ncx` into the new table of
  contents, and gives a book without a unique identifier the one its
  `toc.ncx` still carries, or a new UUID.

### Security
- `rsa` 0.10.0 (GHSA-c38w-74pg-36hr), as in cli-v7.1.0; the app was not
  affected: it only checks servers' signatures and holds no RSA key.

## [cli-v7.1.0] - 2026-12-06

Stricter checks and more repairs from epubveri 0.56.0 and epubsana 0.50.0;
the upgrade leaves fewer new errors behind and no dead links in the table of
contents.

### Changed
- **`check` runs epubveri 0.56.0.** In an EPUB 2 book, a CSS declaration with
  no value (`font-weight: ;`) is an error, as in epubcheck. A font in a `data:`
  URL is noted. `DATA:` is read as `data:`, so valid books no longer get
  remote-resource errors for it.
- **`repair` runs epubsana 0.50.0.** An `is` attribute that can never take
  effect and `xsi:schemaLocation` are removed without a question. It asks
  before removing the full stop that ends a link's host
  (`http://example.org.`), before turning `http://name@example.com` into a mail
  link when the link's text is that address, and before deleting
  `direction: inherit` in a `style` attribute. Brackets and other characters a
  URL does not allow in a link's path are encoded.
- **The upgrade's last pass removes the first two by itself,** so fewer
  upgraded books carry errors their EPUB 2 version did not.
- **`--kepub` runs kepubverto 0.7.1:** it leaves out the `__MACOSX/` folder and
  `.DS_Store` files a Mac's archiver adds, unless the book's manifest lists
  them.
- epubveri, epubsana and kepubverto are now under AGPL-3.0-only alone.
  epublift stays AGPL-3.0-or-later.

### Fixed
- Replacing a metadata field (`meta set`) also removes what referred to the old
  one (`refines`), so no reference to a missing element stays behind.
- Replacing translators keeps the sort name of those who stay.
- The upgrade no longer copies dead links from `toc.ncx` into the navigation
  document. An entry whose anchor is gone opens its file; one whose file is gone
  opens the document with that title, or is left out. A table of contents with
  no working entry is made again from the book's headings.
- The upgrade gives a book without a unique identifier the one its `toc.ncx`
  still carries, or a new UUID. EPUB 3 requires one.

### Security
- `rsa` 0.10.0 (GHSA-c38w-74pg-36hr, RUSTSEC-2023-0071), through
  `rustls-rustcrypto` 0.1.0-pre.0 from crates.io instead of a pinned commit.
  epublift was not affected: the flaw can leak an RSA private key, and epublift
  only checks servers' signatures and holds none.

## [web-v1.42.0] - 2026-12-06

Validate and Repair on epubveri 0.56.0 and epubsana 0.50.0 in the browser, the
same as cli-v7.1.0; Optimize on cli-v7.1.0's engine.

### Changed
- **Validate runs epubveri 0.56.0.** In an EPUB 2 book, a CSS declaration with
  no value (`font-weight: ;`) is an error, as in epubcheck. A font in a `data:`
  URL is noted. `DATA:` is read as `data:`, so valid books no longer get
  remote-resource errors for it.
- **Repair runs epubsana 0.50.0.** An `is` attribute that can never take effect
  and `xsi:schemaLocation` are removed without a question. It asks before
  removing the full stop that ends a link's host, before turning
  `http://name@example.com` into a mail link when the link's text is that
  address, and before deleting `direction: inherit` in a `style` attribute.
  Brackets and other characters a URL does not allow in a link's path are
  encoded.
- **Optimize** leaves fewer new errors in an upgraded book, and no dead links in
  its table of contents (see cli-v7.1.0). The .kepub leaves out `__MACOSX/` and
  `.DS_Store` files (kepubverto 0.7.1).
- The vendored browser builds no longer carry a commercial licence; epubveri
  and epubsana are under AGPL-3.0-only alone.

### Fixed
- Metadata: replacing a field also removes what referred to the old one, and
  replacing translators keeps the sort name of those who stay.

### Security
- `rsa` 0.10.0 (GHSA-c38w-74pg-36hr), as in cli-v7.1.0; the service was not
  affected.

## [gui-v0.2.2] - 2026-12-04

Metadata grows: fields can be emptied, three more can be edited, and Previous
and Next go through a library book by book. New books can be named by title and
author.

### Added (desktop app)
- Metadata edits the subtitle (EPUB 3 books; EPUB 2 has no field for it),
  editors and illustrators.
- An emptied field is taken out of the book. Before, it was left as it was. The
  line beside Save names what will go; title and language cannot be emptied,
  nor an ISBN that is also the book's identifier. A filled field has a × under
  the pointer, the calendar a Clear key.
- Previous and Next (‹ ›) step through the books of Validate's table, in its
  order and with its filter and search.
- Settings › Output names new books by title and author (either first, with the
  ISBN at the end if wanted) instead of the file's name, and can write ASCII
  letters only (Işık → Isik). A book written over is renamed in place.

### Fixed (desktop app)
- Edits not saved yet are no longer lost when another book is opened in
  Metadata or selected in Validate: the form asks to save or revert first.
- A new ISBN replaces the old one instead of standing beside it.
- WebP and JPEG XL covers are shown; they read "No cover".
- Replacing translators keeps the sort name of those who stay, and a replaced
  field leaves no reference (`refines`) to the old one behind.

### Changed (desktop app)
- Validate, Repair, Optimize and eReader run epubveri 0.55.0, epubsana 0.49.0,
  kepubverto 0.6.2 and imagoverto 0.1.6, the same as cli-v7.0.0.

## [cli-v7.0.0] - 2026-12-04

The command line meets the whole of the veripublica conventions, which changes
what scripts see: read the first section before updating one. `check` finds
more, and `repair` no longer loses letters in files that are not UTF-8.

### Changed (breaking)
- **The command line now meets all of veripublica conventions v0.7**, as its
  help has said since 5.0. `docs/usage.md` ("Moving from 6.x to 7.0") lists what
  scripts notice.
- The upgrade's and `meta enrich`'s progress (`[*]`) and warnings go to stderr;
  stdout carries the result only.
- `repair` without a terminal, on a book with a fix that needs a decision,
  stops before writing and exits 2, naming `--yes`. It used to skip the fix and
  exit 1, which looked like an ordinary result. Books whose fixes are all safe
  are repaired as before.
- `repair --dry-run` and `meta enrich --dry-run` exit 1 when the real run would
  change something, and refuse an existing output without `-f` as the real
  run does.
- A value outside its set is refused (exit 2) with the values listed and a
  pointer to `--help`: `--quality 0` or `101` is no longer corrected to 1 or
  100, and an unknown `check --profile` is no longer ignored. `--provider` is
  checked before the lookup starts; `google-books` and `googlebooks` are gone
  (use `google`).
- The token after a value-taking option is always its value: `-i -x.epub`
  names the file `-x.epub`. `--` is ignored instead of ending the options.
- A second `-i` says how many inputs were expected and given.
- `--ascii`'s help names `--report`, not the removed `-r`. The crate now
  includes `AGENTS.md`.

### Changed
- **`check` follows epubveri 0.55, which checks more of HTML, XHTML 1.1 and the
  EPUB specifications**, so a book that passed may now fail with a fault that
  was always in it. Most likely to be met: in EPUB 2, `target` on a link and
  text that is not in Unicode Normalization Form C; in EPUB 3, a web address
  whose host is not valid, such as a mail address written as
  `http://name@example.com`, and attribute values HTML does not allow. On our
  574-book shelf 7 books that were valid no longer are; `repair -y` makes all 7
  valid again. Messages say more, and every finding on the shelf that had no
  `rule` in the JSON report has one now.
- **`repair` has two new repairs** (epubsana 0.49.0): `target` is removed from
  a link where the book's EPUB version has no such attribute (asked about
  first), and EPUB 2 text is written in Normalization Form C, which looks the
  same (not asked about). On our shelf, 385 books are valid after `repair -y`
  instead of 374.
- An ISBN is written as ISBN-13 digits, the form ONIX and retailers use:
  `978-975-10-2656-9` and the ISBN-10 `975-10-2656-3` are both stored as
  `urn:isbn:9789751026569` (EPUB 2: `9789751026569` with `opf:scheme="ISBN"`).
  It may still be typed or pasted with hyphens, spaces or as ISBN-10; a value
  that is not an ISBN is written as given. A book's ISBN written another way is
  no change, and an ISBN the book already holds is never rewritten unless the
  field is edited. `meta set --unique-identifier` with an ISBN names the
  identifier holding that ISBN however it is written.
- Every book the library writes (the upgrade, a metadata or cover save, an
  import) is deflated at the strongest level. At the default level an
  upgraded book grew even where nothing in it changed: fonts and text were
  compressed less tightly than Calibre had them. On our 567-book shelf, images
  kept: output +0.02% → −0.67% of the input in all, 484 → 316 books larger
  than their input, 555 books smaller than before; time the same; every
  validation result identical.
- Dependencies for the family's update round of 2026-12-03: epubveri 0.55.0,
  epubsana 0.49.0, kepubverto 0.6.2, imagoverto 0.1.6, paginaverto 0.3.6 and
  others. The upgrade gives the same book as before from the same input.

### Fixed
- **`repair` replaced letters it could not read.** Any repair that edited a
  file holding a byte that is not UTF-8 wrote `�` over it: `café` in
  Latin-1 came back as `caf�`, and the error about it disappeared. The byte is
  now kept and the error stays. Affected: cli-v3.0.0 to cli-v6.1.0. If you
  repaired a book that had an `RSC-028` error, look for `�` in it and repair
  the original again.
- `repair`, renaming an invalid `id`, left behind the references that name it
  without a `#`: a table cell's `headers`, a label's `for`, `aria-labelledby`
  and the like. They are renamed with it.
- `--kepub` made a valid EPUB 3 book invalid when it held an `rp` (Japanese
  ruby) or a `time` without `datetime`: their text no longer gets Kobo spans.
- A translator listed as a creator is no longer lost when `meta set --author`
  or the web form gives an author list without them: it is written back as a
  translator.
- `meta enrich` and the web's metadata lookup wrote Open Library's free-text
  date ("October 1, 1988") into `dc:date`, which takes a W3C date. The date is
  now written `1988-10-01` (or `1988-10`, `1988`), as `docs/metadata.md`
  already said; one that cannot be read is left out.

### Security
- sha2 0.11.2 → 0.11.3 (GHSA-3wc7-wpgp-g7qq, wrong SHA-384 and SHA-512 on
  32-bit RISC-V only, which we publish no build for).

## [web-v1.41.0] - 2026-12-04

### Changed
- **Validate and Repair run epubveri 0.55.0 and epubsana 0.49.0** in the
  browser, the same as cli-v7.0.0. Validate checks more of HTML, XHTML 1.1 and
  the EPUB specifications, so a book that passed may now fail with a fault that
  was always in it; its messages say more. Repair has two new repairs: `target`
  removed from a link where the book's EPUB version has no such attribute, and
  EPUB 2 text written in Unicode Normalization Form C. On our 574-book shelf,
  both grade and repair every book exactly as the CLI does.
- An ISBN is written as ISBN-13 digits, the form ONIX and retailers use:
  `978-975-10-2656-9` and the ISBN-10 `975-10-2656-3` are both stored as
  `urn:isbn:9789751026569` (EPUB 2: `9789751026569` with `opf:scheme="ISBN"`).
  It may still be typed or pasted with hyphens, spaces or as ISBN-10, and an
  ISBN the book already holds is never rewritten unless the field is edited.
- A book written by Optimize, Metadata or Create EPUB is compressed at the
  strongest level: on our shelf, with images kept, the books come out 0.67%
  smaller than they went in, instead of 0.02% larger.
- Optimize, .kepub and Create EPUB run cli-v7.0.0's engine.

### Fixed
- **Repair replaced letters it could not read.** Any repair that edited a file
  holding a byte that is not UTF-8 wrote `�` over it. The byte is now kept,
  and the error about it stays. If you repaired a book that had an `RSC-028`
  error, look for `�` in it and repair the original again.
- Repair, renaming an invalid `id`, also renames the references that name it
  without a `#`, such as a table cell's `headers`.
- A .kepub of a valid EPUB 3 book holding an `rp` (Japanese ruby) or a `time`
  without `datetime` was invalid: their text no longer gets Kobo spans.
- Metadata: a translator listed as a creator is no longer lost when the form
  gives an author list without them.
- Metadata's lookup wrote Open Library's free-text date ("October 1, 1988") as
  it was; it is now written `1988-10-01` (or `1988-10`, `1988`), and one that
  cannot be read is left out.

### Security
- sha2 0.11.2 → 0.11.3 (GHSA-3wc7-wpgp-g7qq, 32-bit RISC-V only; our images are
  amd64 and arm64).

## [gui-v0.2.1] - 2026-12-02

A small update to the second test build, and the first that 0.2.0 finds and
offers on its own (Settings › Updates). Fill gaps asks Open Library only for
now, and a few screens are set right.

### Changed (desktop app)
- The update check reads the release list 20 at a time from the newest and
  stops at the first desktop release that answers: about 0.4 MB a check
  instead of 2.1 MB (the list holds the CLI's and the web's releases and
  their notes too).
- The line under Settings names the app and its version (ePubLift 0.2.1)
  instead of the validator's; the engines' versions are in About.
- Metadata's Fill gaps asks Open Library only, and Settings › Metadata no
  longer shows the Google Books switch and API key: Google Books returns
  once it has been tested in the desktop app. A saved setting is kept.

### Fixed (desktop app)
- Metadata's start card (Drop an EPUB here) sits in the middle of the
  window's work area, as in Repair, Optimize, eReader and Archive; it was
  centred on the form beside the cover, off to the right.
- Settings › Optimize and eReader: the image format and image quality labels
  were cut off in Russian (and left out of the label column's width, so in
  English, Spanish, Dutch, Portuguese and Turkish, where they are the
  longest label, too); the column now fits them.
  Russian says "Изображения" and "Качество" there, so its keys stay on one
  line.

## [gui-v0.2.0] - 2026-12-02

The second test build of the desktop app, and the first for **Windows** (x64)
and **Linux** (x64 and ARM64) beside the universal macOS app. From this build
the app tells you when a newer one is out (Settings › Updates); a test build
follows the Beta channel. Install and first start, including the one question
an unsigned app asks: `docs/desktop.md`. Each file has a `.sig` (the app's own
signature) and a `.sha256`.

### Added (desktop app)
- Settings › Metadata › On save: **Keep original** (the default) or
  **Overwrite original**. Keeping it, the first save writes `<name>_meta.epub`
  and later saves update that copy instead of adding `_meta-2`, `_meta-3`.
  Overwriting writes beside the book, checks the result and only then puts it
  in the book's place, so the book is changed whole or not at all; a result
  with more errors is still not kept.
- Metadata: the language is picked from a list of about 120 languages and
  regional variants (English (United States) `en-US`, English (United Kingdom)
  `en-GB`, Português (Brasil) `pt-BR` …), each in its own language with its
  tag, searchable by tag, own or English name; a well-formed tag not in the
  list can be typed and used, and a value the book holds is kept until changed.
- Metadata: Published shows day, month and year in the UI language and opens a
  calendar (month steps, the year typed, "Year only"); a picked day is written
  `YYYY-MM-DD`.
- Metadata: "Fill gaps from Open Library" works. It looks the form's ISBN up
  in the catalogues Settings turns on (Open Library first, then Google Books
  for what is still empty, with the API key from Settings), fills empty
  fields only (title, author, publisher, date, description; the language when
  the form has none) under the same language rule as `meta enrich`, and says
  what it filled. Nothing is written until Save. The lookup runs in the
  background.
- Metadata: **Translator** (several separated by `;`), **Series** with its
  number, and an editable **Sort as** (the first author's sort name; until it
  is edited it follows the first author, "Surname, Name" for a new one).
  Translators are written as `dc:contributor` with role `trl` and replace the
  ones the book lists, including those written as `Çeviren`. Writing all three
  to a copy of each of our 563 shelf books added no error to any.
- Metadata with no book open shows the form's faint outline and a start
  panel: drop an EPUB, Open book…, or choose one in Validate. An EPUB dropped
  on Metadata opens there instead of switching to Validate (folders and
  several files still go to Validate).
- **Repair**, with epubsana's `repair()` as `epublift repair` and the web page
  run it. Opening a book lists its fixes, safe ones ticked and those that need
  a decision not; a click on a fix shows why and what it changes; Select all
  and Safe only set the ticks. Apply writes `<name>_repaired.epub` beside the
  book (or in Settings' folder), or over the book when Settings › Repair › On
  save says Overwrite original (written beside it first, then put in its
  place; Keep original is the default, set apart from Metadata's), and shows
  each fix's outcome
  (fixed, skipped, or undone because it made the book worse), the fatal, error
  and warning counts before and after, and Show in Finder. When a fix lets the
  validator see more of the book, Find more fixes plans again on the repaired
  copy and updates it. A book opens in Repair from Validate (its selection,
  or the row menu), from Metadata after a save, by Open book… or by dropping
  it on the window. On a 64-error shelf book the desktop and `epublift repair`
  wrote byte-identical books.
- A book Repair or Metadata writes into Validate's folder shows its state there
  at once: a new copy is added, checked and selected; a book written over is
  checked again. Before, Validate found it only at its next rescan.
- Validate cuts a long folder path to its field instead of running under the
  keys beside it.
- **Optimize**, with the library's `convert` as `epublift -i` and the web page
  run it, behind two guards. Only a valid book goes in: a book with fatal
  errors or errors is not upgraded, since converting it can make it worse;
  the screen says so and sends it to Metadata (when core metadata is missing)
  or Repair first. Only a valid book comes out: the result is written beside
  its destination, validated, and put in place only when it has no fatal
  error and no error, otherwise nothing is written. Counters show the size
  before and after and the change; the result line, the images converted and
  any warnings left. `<name>_v3.3.epub` beside the book (or in Settings'
  folder), or over the book when Settings › Optimize › On save says so. A
  valid book opens in Optimize from Validate (its detail, report and row
  menu), and a repaired valid book from Repair's Continue in Optimize.
- Optimize's result says why the size changed, largest part first: images
  (converted, or kept and packed again), files EPUB 3 requires (by name,
  e.g. `nav.xhtml`), files no longer needed, text, style and package files
  brought up to EPUB 3, and unchanged files compressed again. The parts add up
  to the change shown.
- Repair's Apply and Optimize's Optimize no longer write anything: they make
  a preview in the temporary folder and show it (each fix's outcome and the
  counts; the size and why it changed). **Save** then writes it as Settings
  says (Save as a copy, or Overwrite original); **Cancel** drops it and leaves
  no file anywhere. An unsaved preview is also dropped when another book is
  opened or the app closes. Find more fixes works on the unsaved repair.
- **eReader**, after Optimize in the menu: a copy of a book for a reading
  device or app, Kobo the first target (`.kepub.epub` with Kobo's page and
  reading-statistics markup, through kepubverto, as `epublift --kepub`). The
  same rules as Optimize (a book with errors goes to Metadata or Repair first;
  a preview, then Save or Cancel), but always saved as a copy
  (`<name>_v3.3.kepub.epub`, numbered before `.kepub.epub` when taken, as Kobo
  needs that ending). Settings › eReader: the target and its images (kept as
  they are by default; WebP only for a Kobo with the WebP plugin, said there).
  Opens from Validate's row menu, from Optimize's Continue in eReader, by
  selection or by dropping a book.
- Optimize and eReader take a book whose remaining errors Repair cannot fix
  (core metadata complete, no fix left), with **Optimize anyway**: the errors
  stay, and the result is offered only if it has no new fatal error and no
  kind of error more often than before. The one kind allowed to grow is an
  image without `alt` text, which EPUB 3 requires and EPUB 2 never checked;
  the preview names how many. Before, such a book could go nowhere: Repair
  had nothing left to do and Optimize asked for Repair first. On the shelf,
  158 of the 189 books Repair leaves with errors pass; the 31 refused would
  have gained broken links or an identifier error in the upgrade.
- **Archive**, one mode for both ways (Archive and Restore were two menu
  entries): a book goes into a compact `.eparc`, a `.eparc` comes back as its
  book; the file decides the way, and a switch on the start screen says what
  Open looks for. One book at a time; a preview, then Save or Cancel, always
  a new file (`book.eparc`, `book.epub`; numbered when taken). An archive is
  offered only after it has been restored here and every file inside the book
  came back byte for byte (the `.epub` container is written anew, which the
  screen says). A restore checks each file against the archive's checksums
  and says whether the restored book is valid. Opens from Validate's row menu
  (Open in Archive), by selection, or by dropping a `.epub` or `.eparc`.
- Create EPUB is out of the menu until the PDF importer is good enough; the
  menu's six keys are evenly spaced until more tools come. Settings drops its
  OCR section with it (a placeholder that always said the models were ready
  and whose Delete did nothing).
- Settings in two columns by meaning: the whole app on the left (Appearance,
  Updates, Processing, Output), the modes on the right in the menu's order
  (Validation, Metadata, Repair, Optimize, eReader).
- About lists the family's engines the app runs on, each with its built-in
  version, what it does here and a link to its page: epubveri (validator),
  epubsana (repairer), imagoverto (images), kepubverto (Kobo). The version
  line under the name now shows only the app's own.
- About's privacy note says two things go online (the update check and Fill
  gaps): with Create EPUB hidden, the app downloads no text recognition
  models. The third comes back with it.
- Previews a quit left in the temporary folder (Cmd+Q can skip the app's exit
  hook) are deleted at the next start, unless their run is still open.
- Settings › Optimize holds the target (EPUB 3.3, or 3.4 with a note that it
  is experimental), the image format (keep as they are, WebP, or JPEG XL under
  3.4), the image quality when images are converted, and On save. Target and
  images left Output, which now holds only where copies go. Kobo `.kepub`
  output is not in Optimize; it gets its own tab later.
- **About** (Settings › About): what ePubLift is, the desktop and engine
  versions, "© 2026 ePubLift contributors", the AGPL-3.0-or-later notice with
  its no-warranty clause (the notices GPLv3 §5(d) asks an interactive program
  to show), the full license text, the third-party licenses (469 components,
  each with its license text; `epublift-gui/tools/third_party.py` regenerates
  them from `Cargo.lock`), a link to the source, what goes online and what
  never does, and Buy Me a Coffee / GitHub Sponsors.
- Settings: Rose and Gold themes, light aluminium anodised rose gold and
  champagne gold.
- Metadata: the description is shown and edited as plain text (paragraphs,
  line breaks; tags dropped, `&amp;` and the like decoded). Unedited, the
  book's own description stays as it is; edited, it is written the way the
  book had it: HTML paragraphs (`<p>`) when it was HTML, as Calibre writes it,
  plain text otherwise. A description with italic, bold or links says that an
  edit removes them. On our shelf 290 of 357 descriptions are HTML, 30 of them
  with such formatting.
- **Updates**: the app tells you when a newer version is out, in the title
  bar, with What's new (the release notes), Download, Later and Skip this
  version. Settings › Updates picks how often it checks (at launch, daily,
  weekly, never) and the channel: Stable (releases only), Beta (test builds
  too), or by this version (a test build follows Beta), with Check now. The
  check reads the release list on github.com and sends nothing about you or
  your books. Nothing is installed: Download saves this computer's file to
  Downloads only when its Ed25519 signature holds against the key built into
  the app, and shows it there; a file that does not verify is not saved.
- **Windows and Linux**: the desktop app is built for Windows x64 and Linux
  x64 and ARM64 beside the universal macOS app, each file signed. The user
  guide is `docs/desktop.md` (install, the modes, what each writes, updates,
  privacy, reporting a problem).

### Changed (desktop app, from the shared library)
- An ISBN is written as ISBN-13 digits, the form ONIX and retailers use:
  `978-975-10-2656-9` and the ISBN-10 `975-10-2656-3` are both stored as
  `urn:isbn:9789751026569` (EPUB 2: `9789751026569` with `opf:scheme="ISBN"`).
  It may still be typed or pasted with hyphens, spaces or as ISBN-10; a value
  that is not an ISBN is written as given. A book's ISBN written another way is
  no change, and an ISBN the book already holds is never rewritten unless the
  field is edited.
- Every book the library writes (the upgrade, a metadata or cover save, an
  import) is deflated at the strongest level. At the default level an
  upgraded book grew even where nothing in it changed: fonts and text were
  compressed less tightly than Calibre had them. On our 567-book shelf, images
  kept: output +0.02% → −0.67% of the input in all, 484 → 316 books larger
  than their input, 555 books smaller than before; time the same; every
  validation result identical.

### Fixed (desktop app)
- Book sizes show two decimals everywhere (0.75 MB, 3.23 MB): Validate's
  list and Metadata's header showed one, so books of 0.65 and 0.74 MB both
  read 0.7 MB, while Optimize already showed two.
- Settings › Processing: on a machine with many cores the Cores slider
  printed every number from 1 up, which ran together from about 20 cores on.
  The numbers now thin out to stay readable (1, 4, 8 … 36 on 36 cores),
  the first and last always shown, with a notch for every core in between.
- Switching to Metadata (and Repair) opens the book now selected in Validate.
  It used to keep the book opened before, so picking another book in Validate
  seemed to do nothing. A book being repaired or a form with unsaved edits is
  kept.
- Text copied in another app can be pasted into every field (the system
  clipboard was not connected).
- Validate's search box is as wide as the Books counter above it; its hint is
  just "Search".
- Metadata: a translator listed among a book's creators is kept when the
  authors are edited (it was lost).
- Metadata › Fill gaps writes a date from Open Library as a W3C date
  (`1988-10-01`, `1988-10` or `1988`) instead of its free text ("October 1,
  1988"); one that cannot be read is left out.

## [gui-v0.1.0] - 2026-12-01

A first test build of the desktop app, for **macOS 11 or later** (Apple Silicon
and Intel in one app). It is not signed with an Apple Developer ID, so macOS
asks before the first start: right-click `ePubLift.app` and choose **Open**; on
macOS 15 and later, open **System Settings › Privacy & Security** and choose
**Open Anyway**. Books are never uploaded and never changed in place: every
result is written as a new file.

### Added (desktop app, first test pre-release, macOS)
- **`epublift-gui`, the desktop app**: egui over the same
  library, offline. Validate checks a folder or files on all cores but two,
  Metadata reads and edits a book's metadata, Settings holds theme, text size,
  updates, output and processing choices. Light and dark themes follow the
  system.
- The desktop app speaks the web app's 13 languages, follows the system
  language unless Settings picks one, and remembers its settings between runs.
- Desktop Metadata saves: to a new `<name>_meta.epub` (never over the book or an
  earlier save), only the fields you changed, with an optional new cover. A
  result with more errors than the original is not kept.
- Desktop Validate groups a book's findings by kind with a count (×56), and a
  book's full report (filter, every place, save as JSON or text) opens from
  "All findings" or a double-click.
- Desktop Validate's counters filter the book list, a search finds a title or
  file, and the column headers sort it.
- Desktop Validate: right-click a book to show it in Finder, validate it again,
  open its report or open it in Metadata; the report has the first two as keys.
- Desktop Settings › Validation: check against an EPUB extension profile
  (dictionary, EDUPUB, index, preview), as `epublift check --profile` does.
- Desktop: the search also finds a book by its author (shown in the detail),
  the window opens at 1280 × 800 and comes back at its last size and place.
- Desktop: the menu follows the workflow (Validate, Metadata, Repair, Optimize,
  then the tools; Import is now Create EPUB). Validate's next step is Metadata
  for a book with errors and missing core metadata, else Repair, and names the
  gaps; after a save, Metadata continues in Repair with the saved book.
- Desktop Metadata picks the unique identifier: one of the book's identifiers
  or a new one (from the ISBN, else random), as `meta set --unique-identifier`
  does.
- Desktop Validate remembers its folder and results: it reopens where you left
  off, finds books added, changed, renamed or removed (on start and when you
  come back to the window) and checks only those, and says what it found.

## [web-v1.40.0] - 2026-12-01

### Changed (web)
- **The modes follow the workflow: Validate, Metadata, Repair, Optimize**, then
  Archive, Restore and **Create EPUB** (was "Import": it makes a new EPUB from a
  PDF or Markdown) and Smart Import. The intro lists the steps in that order.

### Fixed (web)
- **Dutch: Repair and Restore no longer share a name.** Both modes read
  "Herstellen"; Repair is now "Repareren" in its tab, heading and messages, and
  Restore keeps "Herstellen".

## [cli-v6.1.0] - 2026-11-30

### Changed
- **`check` follows epubveri 0.51.** An `@import` placed after a style rule
  no longer reports its target missing: CSS drops such an `@import`, so it
  names no file (the stylesheet only it names is now reported unused). A
  content document with a media overlay and no stylesheet is valid. Bytes
  that cannot begin an XML document (an encrypted file with no
  `encryption.xml` entry) get one finding, not two.
- **`repair` has two new repairs** (epubsana 0.47.0), both asked about
  first: it restores the manifest entry for a spine item whose file is in
  the book but unlisted, instead of dropping the spine item; and in an
  EPUB 2 book it removes an empty `<wbr>`, which EPUB 2 does not allow.
- Dependencies for the family's update round of 2026-11-29: epubveri 0.51.2,
  epubsana 0.47.0, kepubverto 0.6.1, imagoverto 0.1.5, paginaverto 0.3.5,
  styloria 0.23.2, zip 9.9.0, zlib-rs 0.6.9 and others. On our 562-book
  shelf, `check`, `repair -y` and the upgrade give the same results as
  cli-v6.0.0, byte for byte apart from the modification date.

### Security
- curve25519-dalek 5.0.0 → 5.1.0 (RUSTSEC-2026-0620, a scalar multiplication
  bug in its AVX-512 backend), used by the TLS of metadata lookups and the
  OCR model download.

## [web-v1.39.0] - 2026-11-30

### Changed
- **Validate and Repair run epubveri 0.51.2 and epubsana 0.47.0** in the
  browser, the same as cli-v6.1.0: an `@import` after a style rule no
  longer reports its target missing, a media overlay without a stylesheet
  is valid, and Repair has the two new repairs (a lost manifest entry
  restored; an empty `<wbr>` removed from an EPUB 2 book). On our 562-book
  shelf, both grade and repair every book exactly as the CLI does.
- Optimize, .kepub and Import run cli-v6.1.0's engine.

### Security
- curve25519-dalek 5.0.0 → 5.1.0 (RUSTSEC-2026-0620), used by the TLS of
  metadata lookups.

## [cli-v6.0.0] - 2026-11-28

### Changed (breaking)
- **`--image-format avif` is refused (exit 2)**, on the default command and on
  `restore --target 3.4`: the AVIF encoder wrote some images visibly corrupt.
  `--image-format jxl` and `best` stay; AVIF returns when imagoverto writes it.

### Changed
- **Images are converted by imagoverto 0.1**, the family's image converter;
  epublift keeps the book's rules on top (format by EPUB version, the cap at a
  source JPEG's quality, the original kept when the result is not smaller).
  On our 562-book shelf with `--webp`, 11,382 of 11,539 WebP images come out
  byte-identical, every book gets the same findings, and the time is the
  same. A JPEG whose quality the old reader could not read is now capped at
  it: in one book, 45 images that were kept convert, smaller.
- **`--target 3.4` writes no AVIF for now.** Photos (JPEG) go to JPEG XL,
  line-art (PNG) to WebP; `--image-format best` picks the smaller of WebP and
  JPEG XL.
- A converted image keeps its source's colour profile (Adobe RGB, Display P3;
  a gray profile as its RGB equivalent, since WebP has no gray) unless the
  profile is plain sRGB; before, every profile was dropped. On the shelf, 32
  of 11,600 WebP images carry one.
- The crate manifest no longer sets `homepage`, which only repeated
  `repository`; newer cargo warns about it (`cargo::redundant_homepage`).

### Fixed
- **A CMYK JPEG is kept as it is**, with a message: it used to be converted
  without its colour profile, so its colours shifted. On the shelf, one cover.

## [web-v1.38.0] - 2026-11-28

### Changed
- **Optimize, .kepub and Import run cli-v6.0.0's engine:** images are
  converted by imagoverto 0.1, a colour profile other than plain sRGB is kept,
  and EPUB 3.4 writes JPEG XL for photos and WebP for line-art. The AVIF
  choice is gone until its encoder is fixed.

### Fixed
- **A CMYK JPEG is kept as it is**: it used to be converted with shifted
  colours.

## [cli-v5.6.0] - 2026-11-26

### Changed
- **`repair` has ten new repairs** (epubsana 0.44.0). Among them: it removes
  `link`, `vlink` and `alink` from `<body>` where they colour nothing,
  rewrites a damaged `mimetype` entry, converts a text file in a legacy
  single-byte encoding to UTF-8 (it asks first), points the spine at the
  book's NCX (it asks first) and writes `en_US` as `en-US` (it asks first).
  On our 562-book shelf, `repair -y` applies one more repair, in one book,
  which clears 4 of its errors.
- **`check` runs epubveri 0.50.0**, which checks more of HTML in EPUB 3: a
  `<meta>` needs exactly one of `name`, `http-equiv`, `charset` or
  `itemprop`, and `name` needs `content`; an `itemprop` must belong to an
  item; a file read as UTF-8 must be UTF-8; HTML's customizable `select` is
  accepted. On our shelf, one book that was already invalid gains 29 errors
  (DRM `<meta>` elements without `content`); every other book, original or
  upgraded, gets the same findings as before.
- `--kepub` runs kepubverto 0.6.0, which numbers spans as kepubify 5.0.0
  does; on our shelf its output is unchanged.
- PDF import runs paginaverto 0.3.4; output unchanged.
- Minimum supported Rust stays 1.97. The rest of the family declares 1.95;
  we stay until it reaches 1.97, then all move together.
- Also: styloria 0.23.1, zip 9.8.2 (fixes the file-header length checks when
  reading a ZIP).

## [web-v1.37.0] - 2026-11-26

### Changed
- **Validate and Repair run epubveri 0.50.0 and epubsana 0.44.0 in the
  browser**, the same versions as cli-v5.6.0, and give every book on our
  562-book shelf the same verdict as the CLI. Repair has ten new repairs.
- **Optimize, .kepub and Import run cli-v5.6.0's engine.**

## [cli-v5.5.0] - 2026-11-19

### Security
- **`import` can no longer be crashed by a crafted PDF** (paginaverto 0.3.3).
  A PDF whose streams point their length at one another, thousands deep,
  overflowed the stack of the PDF parser and aborted the process
  (GHSA-4597-5x94-x3xg). Such a file is now refused before it is parsed; a
  correct PDF has no such chain, and imports are unchanged.

### Changed
- **`repair` can remove `clear` from a `<br>` when nothing in the book
  floats** (epubsana 0.42.0). Without a float the attribute changes nothing on
  the page. It needs a decision, so `repair` asks, or applies it with `-y`. On
  our 562-book shelf, 6 books that `repair -y` left invalid now come out valid.
- `check` runs epubveri 0.47.0. On our shelf it reports exactly what 0.43.0
  did, for every original book and for every book after the upgrade and
  `--kepub`.
- `--kepub` runs kepubverto 0.5.3; its output on our shelf is unchanged.
- **Minimum supported Rust is back to 1.97,** the lowest version the build
  compiles with (paginaverto 0.3.3 needs it for PDF import). From now on it
  rises only when a dependency or our own code needs a newer Rust, not
  whenever stable moves. Release binaries, packages and the Docker image are
  unaffected: they build on the latest stable.

## [web-v1.36.0] - 2026-11-19

### Security
- **Import PDF can no longer be crashed by a crafted PDF** (paginaverto
  0.3.3, the same fix as cli-v5.5.0).

### Changed
- **Validate and Repair run epubveri 0.47.0 and epubsana 0.42.0 in the
  browser**, the same versions as cli-v5.5.0, and give every book on our
  562-book shelf the same verdict as the CLI. Repair can now remove `clear`
  from a `<br>` when nothing in the book floats.
- **Optimize, .kepub and Import run cli-v5.5.0's engine.**

## [cli-v5.4.0] - 2026-11-14

### Changed
- **In an EPUB 3 book, a style sheet with a CSS parse error no longer makes
  the book invalid** (epubveri 0.43.0). EPUB 3.3 does not require a style
  sheet to parse; `check` still reports it, now as usage (CSS-008). EPUB 2 is
  unchanged. On our 562-book shelf, 12 books upgraded to 3.3 carried such a
  finding, and 2 of them now pass.
- **`--kepub` writes a file name the same way in the table of contents as in
  the manifest** (kepubverto 0.5.2). When they were spelled differently
  (`%27` against `'`), a Kobo counted the book twice: it opened halfway
  through and showed double the pages. 3 books on our shelf were affected.
- `repair` runs epubsana 0.41.0; its repairs on our shelf are unchanged.
- Minimum supported Rust is 1.98.

## [web-v1.35.0] - 2026-11-14

### Changed
- **Validate and Repair run epubveri 0.43.0 and epubsana 0.41.0 in the
  browser**, the same versions as cli-v5.4.0, and give every book on our
  562-book shelf the same verdict as the CLI. In an EPUB 3 book, a style
  sheet with a CSS parse error is now reported as usage, not an error.
- **Optimize, .kepub and Import run cli-v5.4.0's engine:** .kepub writes a
  file name the same way in the table of contents as in the manifest, so a
  Kobo no longer opens such a book halfway through with double the pages.

## [cli-v5.3.0] - 2026-11-12

### Changed
- **`check` judges a book by the EPUB specification where it and epubcheck
  disagree** (epubveri 0.40.1). Some books that passed before now fail, most
  often for an EPUB 3 image with no `alt`. On our 562-book shelf, 2 original
  books and 24 upgraded books that passed before now fail. The footer under
  `check` says so, instead of quoting a match rate against epubcheck.
- **An EPUB 2 book upgraded to 3.3 can now be reported invalid for images
  with no `alt`.** EPUB 2 does not require `alt`, EPUB 3 does, and the upgrade
  does not invent one: `alt=""` would call a content image decorative.
- **`repair` runs epubsana 0.40.0.** Its repairs are unchanged; it grades with
  the same epubveri as `check`.
- **`--kepub` runs kepubverto 0.5.0:** an image that needs no `alt` because a
  figure caption stands in for it is no longer wrapped in a span that made it
  an error.
- `import` reads PDFs through paginaverto 0.3.2 (no change to its output),
  and zip 9.5.1.

## [web-v1.34.0] - 2026-11-12

### Changed
- **Validate and Repair run epubveri 0.40.1 and epubsana 0.40.0 in the
  browser**, the same versions as cli-v5.3.0, and give every book on our
  562-book shelf the same verdict as the CLI. Validate judges a book by the
  EPUB specification where it and epubcheck disagree, so some books that passed
  before now fail; the note under Validate says so, in all 13 languages.
- **Optimize, .kepub and Import run cli-v5.3.0's engine:** EPUB 2 books
  upgraded to 3.3 can be reported invalid for images with no `alt`, and .kepub
  no longer turns a captioned figure image into an error.

## [cli-v5.2.0] - 2026-11-07

### Added
- **An imported PDF has its cover.** When page 1 is a cover picture,
  it becomes the EPUB's cover and opens the book, instead of coming through as
  separate photos and paragraphs of its lettering. A cover whose lettering is
  set in fonts over the picture is not found yet.
- **Imported books carry images a reader can show:** at most 1,920 pixels on
  the longest side (an 8" reader at 300 ppi), and 2,560 for the cover (Amazon
  KDP's ideal). A JPEG keeps its own quality, gray stays gray, and nothing is
  enlarged or kept when it would not be smaller. `import` only; the optimizer
  does not resize.

### Changed
- **`import` reads PDFs through paginaverto 0.3.1:** words broken by a
  soft hyphen at a line end are joined again (about 2,000 to 4,500 broken words
  in 3 of our 12 test PDFs), and fewer paragraphs break in the middle of a
  sentence.

### Fixed
- **`import` writes a DOCTYPE and `lang` in every XHTML file** (PDF and
  Markdown). EPUB 3 does not require the DOCTYPE, but Sigil "cleaned" every file
  without one on open and said so.
- **An imported PDF gets its title and author from the file name** when the PDF
  has none: `Title (Author) (site.one, site.two).pdf` becomes "Title" by
  Author, not the whole file name. Site names, download numbers and a
  computer's name as author ("Lenovo") are left out.
- **Imported books have a style sheet** (PDF and Markdown): indented,
  justified, hyphenated paragraphs, and images that fit the screen. Before,
  a large picture could overflow it.
- **No more "Section 1" in an imported book.** The part of a PDF before its
  first heading (cover, imprint, blurb) got an English heading "Section 1" that
  the book does not have, and a Markdown chapter without a heading was listed
  as "Section n". Such a part now has no made-up heading and stays out of the
  table of contents; a book with no heading at all lists its title once.

## [web-v1.33.0] - 2026-11-07

### Added
- **Import PDF reads scans by OCR**, up to 50 pages, with the CLI's
  engine (Latin-script languages, Turkish letters included). The result says
  the book was read by OCR, and warns when its language is one OCR cannot read.
  A longer scan is refused before OCR starts, pointing to the CLI or Smart
  Import. The image carries the two OCR models (10.5 MB, checked by SHA-256 at
  build time), so the service downloads nothing and still runs with no route
  out.
- **A file of the wrong type is refused in the browser** before upload,
  in the page's language (a dropped file skipped the picker's filter), and the
  upload modes' errors are shown in the page's language where they are known.

### Changed
- **Import PDF and Import Markdown use the new engine (see cli-v5.2.0):** an
  imported PDF has its cover, images are sized for readers, words broken by a
  soft hyphen are joined again, every file has a DOCTYPE and `lang`, the title
  and author come from the file name when the PDF has none, the book has a
  style sheet, and no "Section 1" is made up.

## [cli-v5.1.0] - 2026-11-06

### Changed
- **`import` reads PDFs through paginaverto 0.3.** What a reader notices:
  - **OCR reads Turkish and the other Latin-script alphabets.** Recognition now
    uses PaddlePaddle's PP-OCRv5 Latin model, so `ş ğ ı İ ç ö ü` come through.
    On a 292-page Turkish scan, 88.4% of the words came out exactly right, in
    order, against the publisher's EPUB; the old model got 47.1% on the same
    pages. With `--language tr`, `İ` and `ı` are told from `I` and `i` (983
    of 1,059 capital `İ` right). The first scan downloads 8.0 MB more.
  - **Scans in JBIG2 and JPEG 2000 are read** instead of refused (that Turkish
    scan was one), and figures in those formats and CCITT reach the book.
    Covers, plates and end papers of a scan with a text layer are kept.
  - **Chapters follow the PDF's own outline** when it is a table of contents,
    else a printed contents page. Headings inside a chapter become `h2` to
    `h6`, and italic text stays italic.
  - **Pages that could not be read are named** in a warning, and the rest of
    the book is written.
  - **The OCR warning is only for languages the model cannot read:** a scan
    in a non-Latin script (Cyrillic, Greek, Arabic, CJK and others), or in
    Azerbaijani, Vietnamese or Uzbek, whose letters it lacks, says the text is
    wrong or missing.
  - **The book's title comes from the PDF** (its document properties) when it
    has a real one, else from the file name as before.
  `docs/pdf-import.md` has the numbers.

## [web-v1.32.0] - 2026-11-06

### Added
- **Import PDF names the pages it could not read**, as the CLI does: a page
  that is only an image in a PDF with a text layer, or whose image could not be
  decoded. In all 13 languages.

### Changed
- **Import PDF uses the new engine (see cli-v5.1.0):** chapters follow the
  PDF's own outline or contents page, headings inside a chapter and italics
  stay, JBIG2, JPEG 2000 and CCITT figures reach the book, covers and plates of
  scans with a text layer are kept, and the title comes from the PDF when it
  has a real one. The web build has no OCR: a scan without a text layer is
  still refused, and Smart Import reads it.

## [cli-v5.0.0] - 2026-11-04

### Changed (breaking)
- **The command line follows veripublica conventions v0.7.** What 4.x accepted
  with a warning is now an error, and `docs/usage.md` has the table:
  - a path without `-i`, and several paths to `archive` or `restore`;
  - `-q` and `-r` on the default command and `restore`: use `--quality` and
    `--report`;
  - `meta show --json`, and `meta enrich --lang` and `--cover`.
- **An existing output or report file is refused (exit 2) without `-f`.** 4.x
  replaced it with a warning.
- **A run that fails exits 2, not 1,** on every command. `check` and `repair` still
  use 1 for a book with problems.
- **The upgrade, `import` and a re-targeting `restore` exit 1 when the book they
  wrote still has errors,** where 4.x exited 0. The file is written and the
  message says how many errors remain.

### Added
- **The upgrade deletes `direction: ltr` from a style sheet,** which EPUB 3 forbids
  and EPUB 2 allowed, through epubsana 0.39.0. epubsana declines on any sign of
  right-to-left text in the book. The new fixer that turns `http://name%40domain`
  into `mailto:` is not applied by the upgrade: it changes where a link goes, so
  `repair` asks about it.
- **The upgrade repairs a book labelled older than EPUB 2 first.** `version="1.0"`
  stops a validator at the package document, so errors behind it reached the
  upgraded book. Such a book now gets what `repair -y` does before it is upgraded.
  The 6 such books on the 562-book shelf come out the same as with `repair -y`
  run by hand.
- **The upgrade writes `align` as CSS** on tables (`float`, or centred with
  auto margins), paragraphs and headings (`text-align`) and images (`float` or
  `vertical-align`), as the HTML Standard maps them. `<img align="middle">` stays,
  and is counted in the report: no standard CSS gives it exactly. `align` on `div`
  and table cells stays too.

### Fixed
- **The upgrade keeps a folder spelled two ways.** On macOS and Windows, a book
  with both `images/` and `Images/` came out with one folder and a manifest that
  no longer matched, so the file was lost to the reader. A book with two files
  that differ only in case is now refused on such a system, where one used to
  replace the other silently.
- **A guide entry for an image no longer makes a landmark.** EPUB 3 does not allow
  `nav.xhtml` to link to an image, so a book with its cover image in `<guide>` came
  out with a new error. The rest of the guide still becomes landmarks.
- **An imported book says when it was made.** `import` wrote a fixed
  `dcterms:modified` of 2026-01-01 on every book; it now writes the real time.
- **The upgrade keeps an attribute a pseudo-element rule reads.** `td[width]::before`
  would have lost its box when `width` was written as CSS; the check that the
  book's selectors match as before now covers pseudo-elements.
- **An upgrade no longer leaves a layout attribute the book's CSS already
  overrides.** `<table cellspacing="0" style="border-spacing:0">` kept its
  `cellspacing`, which EPUB 3 doesn't allow, so a valid EPUB 2 book came out
  invalid. Such an attribute has no effect, so it is now removed and no rule is
  written. An attribute whose property the CSS sets only in part, or may set, stays.

### Measured
On the 562-book shelf, cli-v4.6.0 vs this release, `repair -y` then upgrade then
`check` with one grader: no book gains errors and 14 lose some (16,276 → 16,243);
valid books go from 429 to 435. Body text and image counts are the same in every
book. The upgrade's exit code is 1 exactly for the 127 books with errors left.

## [web-v1.31.0] - 2026-11-04

### Changed
- **epubsana 0.39.0** in the web's in-browser Repair (the vendored WASM moved with
  the crate; `VENDOR.md` has the digests). Repair now offers to delete
  `direction: ltr` from a style sheet and to turn `http://name%40domain` into
  `mailto:`. Both ask first.
- **Optimize uses the new engine (see cli-v5.0.0):** it writes `align` as CSS,
  deletes `direction: ltr`, repairs a book labelled older than EPUB 2 first,
  removes a layout attribute the book's CSS already overrides, and no longer makes
  a landmark from a guide entry for an image.

## [cli-v4.6.0] - 2026-11-04

### Added
- **Choose a book's unique identifier.** `meta set --unique-identifier <VALUE>`
  makes one of the book's identifiers the package's unique one, and
  `--new-unique-identifier` makes a new UUID: v5 from the ISBN, else v4. The NCX's
  `dtb:uid` follows and empty identifiers go. A book with obfuscated fonts is
  refused, naming `META-INF/encryption.xml`. The web's Metadata form offers the
  same choice, in all 13 languages. See `docs/metadata.md`.

### Changed
- **zip 9.3.0** (was 9.1.3), both crates, floor raised. It carries reader
  fixes merged upstream that no advisory lists yet, so their severity is
  unknown. On the 562-book shelf no book that opened before is refused now.
- **epubveri 0.37.1, epubsana 0.38.0, kepubverto 0.4.0, styloria 0.19**, in the
  CLI and in the web's in-browser Validate and Repair (vendored WASM moved with
  the crates; `VENDOR.md` has the digests, and epubveri's third-party licence
  file now sits beside it). Measured on the 562-book shelf, old vs new, repair
  first: exit codes the same; `check` gives the same findings, except the
  reworded text of CSS-007 (info) in 28 books; `repair -y` books byte-identical
  in all 257 it changes; upgraded books and `--kepub` (50 measured) differ only
  in `dcterms:modified`. The browser build's `validate` equals the CLI's `check`
  in all 562.
- **pulldown-cmark 0.13.6** for RUSTSEC-2026-0433 (wikilinks are never enabled
  here), crc32fast 1.5.4, and 20 indirect dependencies to their newest
  compatible versions.
- **zenwebp 0.4.6** (was 0.4.4), the WebP encoder, with roxmltree 0.21.2,
  structured-zstd 0.2.6, uuid 1.29, webpki-roots 1.0.11,
  unicode-normalization 0.1.26, tokio 1.54.1 and brotli 9.1.1 (the last
  bench-only). zenwebp 0.4.6 fixes demuxer panics and hangs on crafted input
  and a lossless-encoder fault; epublift encodes lossy, so the lossless fix
  does not reach it. Measured on the 562-book shelf, old vs new: `check`
  findings identical in all 562; `--webp` output graded the same in all 562,
  WebP bytes −0.37% over 11,365 images, all decodable, quality against the
  source unchanged (295 sampled images: median PSNR 38.78 → 38.84 dB); in 6
  books one or a few images flip between converted and kept-original, as the
  never-larger rule decides; `.eparc` archives the same size, and every
  archive restores to the original's content with either version.

### Fixed
- **PDF import keeps figures stored behind another filter.** paginaverto
  0.1.4 undoes a filter in front of `DCTDecode`, so such a figure is a real JPEG
  and not still-deflated bytes under a JPEG label. Measured on 18 PDFs: the 22
  errors (OPF-029 and PKG-021, 11 figures in 2 books) are gone, those 11 entries
  are the only ones that changed, and the other 16 PDFs import as before.
- **PDF import no longer writes text that breaks the XHTML.** Some fonts map
  glyphs they have no character for to U+FFFE or U+FFFF, which XML does not
  allow, so the chapter was not well-formed (RSC-016) and readers could
  refuse it. They are now dropped, as control characters already were; the
  same holds for Markdown import. Measured on 18 local PDFs: 2 imports
  carried them (2–4 per chapter), both are now valid, and no other byte changed.

## [web-v1.30.0] - 2026-11-04

### Added
- **Choose a book's unique identifier in the Metadata form:** keep it, take
  another of the book's identifiers, or make a new one (see cli-v4.6.0). A book
  with obfuscated fonts keeps its identifier, and the form says why. In all 13
  languages.

### Changed
- **zip 9.3.0** (was 9.1.3), both crates, floor raised. It carries reader
  fixes merged upstream that no advisory lists yet, so their severity is
  unknown. On the 562-book shelf no book that opened before is refused now.
- **epubveri 0.37.1, epubsana 0.38.0, kepubverto 0.4.0, styloria 0.19**, in the
  CLI and in the web's in-browser Validate and Repair (vendored WASM moved with
  the crates; `VENDOR.md` has the digests, and epubveri's third-party licence
  file now sits beside it). Measured on the 562-book shelf, old vs new, repair
  first: exit codes the same; `check` gives the same findings, except the
  reworded text of CSS-007 (info) in 28 books; `repair -y` books byte-identical
  in all 257 it changes; upgraded books and `--kepub` (50 measured) differ only
  in `dcterms:modified`. The browser build's `validate` equals the CLI's `check`
  in all 562.
- **pulldown-cmark 0.13.6** for RUSTSEC-2026-0433 (wikilinks are never enabled
  here), crc32fast 1.5.4, and 20 indirect dependencies to their newest
  compatible versions.
- **zenwebp 0.4.6** (was 0.4.4), the WebP encoder, with roxmltree 0.21.2,
  structured-zstd 0.2.6, uuid 1.29, webpki-roots 1.0.11,
  unicode-normalization 0.1.26, tokio 1.54.1 and brotli 9.1.1 (the last
  bench-only). zenwebp 0.4.6 fixes demuxer panics and hangs on crafted input
  and a lossless-encoder fault; epublift encodes lossy, so the lossless fix
  does not reach it. Measured on the 562-book shelf, old vs new: `check`
  findings identical in all 562; `--webp` output graded the same in all 562,
  WebP bytes −0.37% over 11,365 images, all decodable, quality against the
  source unchanged (295 sampled images: median PSNR 38.78 → 38.84 dB); in 6
  books one or a few images flip between converted and kept-original, as the
  never-larger rule decides; `.eparc` archives the same size, and every
  archive restores to the original's content with either version.

### Fixed
- **The web service starts when its log directory can't be written.** An
  `EPUBLIFT_LOG_DIR` that exists but can't be written, such as a mounted volume
  owned by root, made it exit at startup. It now logs to stdout and warns. With
  the variable unset, the default image no longer warns on every start: that
  message is now INFO.
- **PDF import keeps figures stored behind another filter.** paginaverto
  0.1.4 undoes a filter in front of `DCTDecode`, so such a figure is a real JPEG
  and not still-deflated bytes under a JPEG label. Measured on 18 PDFs: the 22
  errors (OPF-029 and PKG-021, 11 figures in 2 books) are gone, those 11 entries
  are the only ones that changed, and the other 16 PDFs import as before.
- **PDF import no longer writes text that breaks the XHTML.** Some fonts map
  glyphs they have no character for to U+FFFE or U+FFFF, which XML does not
  allow, so the chapter was not well-formed (RSC-016) and readers could
  refuse it. They are now dropped, as control characters already were; the
  same holds for Markdown import. Measured on 18 local PDFs: 2 imports
  carried them (2–4 per chapter), both are now valid, and no other byte changed.

## [cli-v4.5.2] - 2026-11-01

### Changed
- **PDF import now runs on paginaverto**, the veripublica family's new
  PDF reader. It took over reading the PDF — classifying it, extracting the
  text layer, OCR and finding the chapters — and its first release does
  exactly what epublift did; epublift still writes the EPUB. Measured on 18
  local PDFs (text layer and scans, with OCR): 17 EPUBs identical entry by
  entry apart from the modification date and the random identifier, the same
  refusal on the 18th, the same `epublift check` results, the same wall time.
  Language and OCR work continues in paginaverto, which epublift takes from
  crates.io (pinned at `=0.1.3`).
- **The OCR models are checked against their published SHA-256** on every
  load, downloaded or cached; a file that doesn't match is refused (it was
  trusted on TLS alone).
- **jxl-encoder 0.3.4** (was 0.3.1), the JPEG XL encoder of `--target 3.4`
  / `--image-format jxl`, and magetypes 0.9.30 (was held at 0.9.26). 0.3.2–0.3.4
  backport upstream's fixes to the 0.3 line: the ARM64 build against newer
  magetypes, two out-of-bounds index panics and an endless loop on crafted
  input, and several streams that decoders could not read (lossless
  grayscale + alpha, multi-group lossless at effort 9, alpha in progressive
  frames). Measured on 5 books (359 images, `--image-format jxl`): every
  image decodes with libjxl's `djxl`, before and after; total size +0.01%;
  old vs new pixels differ by at most 16 of 255 (PSNR ≥ 62 dB, median ~90).

### Fixed
- **OCR works again on a machine that has never downloaded the models.** The
  ocrs project stopped serving the `.rten` model files (HTTP 403), so a fresh
  install could not OCR a scan. epublift now downloads the `.onnx` files ocrs
  serves today, checked against their SHA-256. They carry the same weights:
  on the two scans measured the text was byte-identical, at the same speed.
  A cache that already holds the `.rten` files keeps using them.
- **Grayscale images converted to WebP keep their tones.** They were handed to
  zenwebp as one-channel gray, a path that writes gray straight into WebP's
  limited-range luma, so every reader stretched the contrast and clipped
  shadows and highlights (a 0–255 ramp came back with 16 as 0 and 235 as 253).
  They now go in as RGB; WebP stores no gray mode, so the files are no larger.
  Measured on the 562-book shelf at the default quality (1,617 grayscale
  images without alpha): luma PSNR against the source median 31.3 → 38.4 dB,
  5th percentile 24.8 → 32.3 dB, total WebP bytes −3.7%, the same 1,155
  images converted. 312 pure black-and-white PNGs that the old path happened
  to keep exact now come out at ≥ 38.9 dB (median 45.2).
- **The source JPEG's quality is read correctly.** The cap that keeps a
  re-encode from going above the source's quality compared the JPEG's
  quantisation table, stored in zigzag order, with the standard table in row
  order, and read most JPEGs 1–7 points low (up to 26 on unusual tables), so
  re-encodes lost more than intended. It is now exact at every quality for
  libjpeg-style tables. On the shelf, 4,468 JPEGs get a higher cap at the
  default quality 80; their WebP output is 7.7% larger, and 95 of them (was
  10) now keep their original because the re-encode is no longer smaller.

## [web-v1.29.4] - 2026-11-01

### Changed
- **PDF import now runs on paginaverto**, the veripublica family's new
  PDF reader. It took over reading the PDF — classifying it, extracting the
  text layer, OCR and finding the chapters — and its first release does
  exactly what epublift did; epublift still writes the EPUB. Measured on 18
  local PDFs (text layer and scans, the scans with the CLI's OCR): 17 EPUBs identical entry by
  entry apart from the modification date and the random identifier, the same
  refusal on the 18th, the same `epublift check` results, the same wall time.
  Language and OCR work continues in paginaverto, which epublift takes from
  crates.io (pinned at `=0.1.3`).
- **jxl-encoder 0.3.4** (was 0.3.1), the JPEG XL encoder of `--target 3.4`
  / `--image-format jxl`, and magetypes 0.9.30 (was held at 0.9.26). 0.3.2–0.3.4
  backport upstream's fixes to the 0.3 line: the ARM64 build against newer
  magetypes, two out-of-bounds index panics and an endless loop on crafted
  input, and several streams that decoders could not read (lossless
  grayscale + alpha, multi-group lossless at effort 9, alpha in progressive
  frames). Measured on 5 books (359 images, `--image-format jxl`): every
  image decodes with libjxl's `djxl`, before and after; total size +0.01%;
  old vs new pixels differ by at most 16 of 255 (PSNR ≥ 62 dB, median ~90).

### Fixed
- **Grayscale images converted to WebP keep their tones.** They were handed to
  zenwebp as one-channel gray, a path that writes gray straight into WebP's
  limited-range luma, so every reader stretched the contrast and clipped
  shadows and highlights (a 0–255 ramp came back with 16 as 0 and 235 as 253).
  They now go in as RGB; WebP stores no gray mode, so the files are no larger.
  Measured on the 562-book shelf at the default quality (1,617 grayscale
  images without alpha): luma PSNR against the source median 31.3 → 38.4 dB,
  5th percentile 24.8 → 32.3 dB, total WebP bytes −3.7%, the same 1,155
  images converted. 312 pure black-and-white PNGs that the old path happened
  to keep exact now come out at ≥ 38.9 dB (median 45.2).
- **The source JPEG's quality is read correctly.** The cap that keeps a
  re-encode from going above the source's quality compared the JPEG's
  quantisation table, stored in zigzag order, with the standard table in row
  order, and read most JPEGs 1–7 points low (up to 26 on unusual tables), so
  re-encodes lost more than intended. It is now exact at every quality for
  libjpeg-style tables. On the shelf, 4,468 JPEGs get a higher cap at the
  default quality 80; their WebP output is 7.7% larger, and 95 of them (was
  10) now keep their original because the re-encode is no longer smaller.

## [cli-v4.5.1] - 2026-10-29

### Security
- **zip 9.1.3** (was 9.0.4), for GHSA-m665-v7pm-7grj (CVE-2026-115905: the
  local header and the central directory disagree), GHSA-gmfj-vffv-32pw and
  GHSA-wjr6-mhvj-cjvm. Every book epublift reads is opened with zip, so they
  reached us. **pulldown-cmark 0.13.5** (was 0.13.4) for RUSTSEC-2026-0414;
  Markdown import never enables wikilinks, so that one did not.

### Changed
- **epubveri 0.35.0, epubsana 0.36.0, kepubverto 0.3.1, styloria 0.17**
  (were 0.33.0, 0.35.0, 0.3.0, 0.16), in the CLI and in the web's in-browser
  Validate and Repair alike. `check` reads a damaged ZIP as epubcheck reads
  it; `repair` and `--kepub` keep every entry they leave unchanged byte for
  byte, headers included. Measured on 562 books, old vs new: `check`
  findings identical in all 562 (and the browser build agrees with the CLI
  in all 562); `repair -y` findings and entry contents identical in all 257
  books it changes; the upgraded book differs in no entry but the
  `dcterms:modified` time in all 562, `--kepub` likewise in the 50 measured.
- crypto-bigint 0.7.10 and ctutils 0.4.6 in the HTTPS stack used by `meta
  enrich`, `--cover` and the OCR model download (the web's Metadata lookups
  and Smart Import too). 0.7.6 was yanked upstream for a breaking change,
  not a vulnerability; the move also brings 0.7.7's correctness fixes
  (`invert_odd_mod` truncation, `mul_mod_special` boundary cases).

### Fixed
- **`import` gives every book its own random UUID** as its unique identifier.
  Before, it wrote `urn:uuid:epublift-import-<chapter count>`: not a UUID,
  and the same for every import with as many chapters, so a reading system
  or library that tells books apart by it could take two books for one.

## [web-v1.29.3] - 2026-10-29

### Security
- **zip 9.1.3** (was 9.0.4), for GHSA-m665-v7pm-7grj (CVE-2026-115905: the
  local header and the central directory disagree), GHSA-gmfj-vffv-32pw and
  GHSA-wjr6-mhvj-cjvm. Every book epublift reads is opened with zip, so they
  reached us. **pulldown-cmark 0.13.5** (was 0.13.4) for RUSTSEC-2026-0414;
  Markdown import never enables wikilinks, so that one did not.

### Changed
- **epubveri 0.35.0, epubsana 0.36.0, kepubverto 0.3.1, styloria 0.17**
  (were 0.33.0, 0.35.0, 0.3.0, 0.16), in the web's in-browser Validate and
  Repair, and in the CLI they ship with. `check` reads a damaged ZIP as
  epubcheck reads it; `repair` and `--kepub` keep every entry they leave
  unchanged byte for byte, headers included. Measured on 562 books, old vs
  new: `check` findings identical in all 562 (and the browser build agrees
  with the CLI in all 562); `repair -y` findings and entry contents identical
  in all 257 books it changes; the upgraded book differs in no entry but the
  `dcterms:modified` time in all 562, `--kepub` likewise in the 50 measured.
- crypto-bigint 0.7.10 and ctutils 0.4.6 in the HTTPS stack used by the web's
  Metadata lookups and Smart Import. 0.7.6 was yanked upstream for a breaking
  change, not a vulnerability; the move also brings 0.7.7's correctness fixes
  (`invert_odd_mod` truncation, `mul_mod_special` boundary cases).

### Fixed
- **Import and Smart Import give every book their own random UUID** as its
  unique identifier. Before, they wrote `urn:uuid:epublift-import-<chapter
  count>`: not a UUID, and the same for every import with as many chapters,
  so a reading system or library that tells books apart by it could take two
  books for one.

## [web-v1.29.2] - 2026-10-26

### Fixed
- **Optimize writes a `<font face>` into the book's new stylesheet only when
  it is a plain list of family names**, re-quoted, and every rule is checked
  with epubveri first. Before, a face such as `"Book Antiqua` (unterminated
  quote) or `a /* b` made the stylesheet invalid, and `a } body { display:
  none` added a rule of its own. Such a `<font>` is now left as written.

### Build
- Thin LTO instead of fat, and the image's dependencies built in their own
  cached layer (cargo-chef): faster image builds, no change in what the
  service does.

## [cli-v4.5.0] - 2026-10-26

### Fixed
- **A `<font face>` is written into the upgrade's stylesheet only when it is
  a plain list of family names**, re-quoted by styloria, and every rule is
  checked with epubveri first. Before, the face went in as written: a face
  such as `"Book Antiqua` (unterminated quote) or `a /* b` made the
  stylesheet invalid and swallowed the next rule, and `a } body { display:
  none` added a rule of its own. Such a `<font>` is now left as written. On
  the 562-book test shelf the 5 books with a `face` upgrade byte-identically.
- **An `-o` that names the input is refused** (exit 2) on the default
  command, `meta set`, `meta enrich` and `import`, as `repair` already did.
  Before, `epublift -i book.epub -o book.epub` replaced the original book.
- **`-h` / `--help` now wins over a malformed line** (veripublica conventions
  CLI.md §5): `epublift meta enrich --typo --help` prints the `meta enrich`
  help and exits 0 instead of failing on the unknown option. After `--` it is
  still an operand.

### Added
- **`-i, --input` on every command** (`check` takes it more than once), the
  form epublift's sibling tools use. A path without `-i` still works, with a
  warning, until 5.0.0.
- **`-f, --force`** on every command that writes files. Until 5.0.0 an
  existing output is still replaced without it, with a warning; from 5.0.0
  it is refused.
- **`--format human`** on the commands that had no `--format` (the default
  command, `archive`, `restore`, `import`, `meta set`, `meta enrich`).
- An **Exit codes** section and examples in every command's help.

### Changed
- `-h` prints the same full help as `--help`.
- A flag given twice (`--webp --webp`) means the same as once instead of
  failing; an option with a value given twice still fails.
- Errors start with `error:` and warnings with `warning:` (was
  `[!] Fatal Error:`).

### Deprecated
- `-q` / `-r` for `--quality` / `--report` (default command; `-q` on
  `restore`): `-q` is the family's `--quiet`. They warn and go in 5.0.0.
- Paths without `-i`, and several paths to `archive` / `restore` (one `-i`
  per run, a file or a folder, from 5.0.0).

### Build
- Release binaries are built with thin LTO instead of fat: a cold release
  build takes 83 s instead of 193 s (measured locally), with no measurable
  change in speed and identical output; the binary grows from 20.6 to
  24.0 MB (macOS arm64).

See docs/usage.md, "Moving to 5.0.0".

## [cli-v4.4.1] - 2026-10-24

### Security
- crypto-bigint 0.7.6 and ctutils 0.4.5 (RUSTSEC-2026-0387, RUSTSEC-2026-0385):
  constant-time fixes in the HTTPS stack used by `meta enrich`, `--cover` and
  the OCR model download. Nothing else changes.

## [web-v1.29.1] - 2026-10-24

### Security
- crypto-bigint 0.7.6 and ctutils 0.4.5 (RUSTSEC-2026-0387, RUSTSEC-2026-0385):
  constant-time fixes in the HTTPS stack used by Metadata lookups and Smart
  Import. Nothing else changes.

## [cli-v4.4.0] - 2026-10-23

### Changed
- epubveri 0.33.0, epubsana 0.35.0, kepubverto 0.3.0 and styloria 0.16, in
  the CLI and in the browser's Validate and Repair. Repair now closes a
  stylesheet left with unclosed blocks (CSS-008) and drops a CSS background
  or list image the book doesn't contain (RSC-007); neither changes how the
  book looks. Test shelf, 562 books: `repair -y` fixes 5 more errors in
  5 books, and 1 more book comes out valid. Validate, the upgrade and
  `--kepub` give the same findings and the same files as before on every
  book; the browser's Validate agrees with `epublift check` on all 562.
- structured-zstd 0.2 (Dependabot #66). `.eparc` archives from earlier
  releases restore exactly as before, and new ones restore with earlier
  releases too: all 562 books on the test shelf come back entry for entry in
  every direction. The experimental shared-dictionary packing
  (`--zstd --zstd-mode shared-dict`) trains on each file as a separate
  sample, which is 35% faster and 0.2% smaller over the shelf; a book the
  trainer can't learn from is packed per entry instead of failing.

## [web-v1.29.0] - 2026-10-23

### Changed
- epubveri 0.33.0 and epubsana 0.35.0, in the browser's Validate and Repair
  (the vendored WASM is re-vendored). Repair now closes a stylesheet left
  with unclosed blocks (CSS-008) and drops a CSS background or list image
  the book doesn't contain (RSC-007); neither changes how the book looks.
  Measured with the CLI's repair on the 562-book test shelf: `repair -y`
  fixes 5 more errors in 5 books, and 1 more book comes out valid. Validate
  in the browser gives the same findings as `epublift check` on all 562.

## [web-v1.28.1] - 2026-10-22

### Changed
- Archive and Restore run on structured-zstd 0.2. Archives made by earlier
  releases restore exactly as before, and new ones restore with earlier
  releases too: on the 562-book test shelf every book comes back entry for
  entry in every direction.

## [cli-v4.3.0] - 2026-10-22

### Fixed
- Test shelf, 562 books, `repair -y` then upgrade: 394 → 427 come out valid
  (cli-v4.2.0 → cli-v4.3.0), and no book has more errors than before. The
  changes below add up to that.
- Upgrading an EPUB 2 book no longer makes it invalid over layout attributes
  that EPUB 2 allowed and EPUB 3 does not: an image sized in percent
  (`<img width="40%">`), a table's `cellspacing`, `cellpadding`, `border`,
  `width` and `height`, `width`, `height` and `valign` on its cells, and a
  line break's `clear` (`<br clear="all">`). Each
  is written as the CSS the HTML Standard maps it to, as a class rule in
  `epublift-presentational.css`, wherever the book's own CSS doesn't already
  set that property and none of its selectors reads the attribute; the rest
  are left as written and counted in the report. See docs/usage.md.
- The upgrade renames the elements HTML made obsolete to their HTML
  counterparts, under the same checks: `<strike>` → `<s>`, `<big>` → `span`
  at `font-size: larger`, `<center>` around inline content → `div` at
  `text-align: center`, `<font face size>` → `span` with `font-family` and
  the legacy size keyword. `<font color>` and `size="7"` are left as they are.
  Test shelf: all 14 books holding these elements lose 162 → 67 findings, and
  4 come out valid.
- The upgrade's closing epubsana pass also points the package's
  `unique-identifier` at the book's one real identifier when the element it
  names is empty (`fix.package_identifier`; declined when the book holds two
  candidates, a UUID and an ISBN say). Eight books on the test shelf that
  stayed invalid after `repair` now come out of the upgrade valid.
- The upgrade's closing pass also renames an `id` the upgrade itself made
  invalid, with every link to it (`fix.content_document_invalid_id`). XHTML
  1.x trimmed the spaces from an `id` through its DTD, HTML does not, so a
  valid EPUB 2 book with `id="k10 "` came out invalid. One book on the test
  shelf; 426 → 427 valid, none worse.
- `repair` (CLI and web) fixes two more defects, from epubsana 0.34.0: a
  list placed directly inside another list instead of inside its item
  (`<ul><li>…</li><ul>…</ul>` — common in tables of contents) moves into
  the item before it, and an image declared as one standard type but holding
  another (a PNG declared `image/jpeg`) gets its declaration corrected.
  Test shelf, `repair` then upgrade: 418 → 426 valid books, none worse.

### Changed
- **veripublica conventions v0.7** (a long option name means one thing in
  every family tool). Three `meta` spellings change; the old ones still
  work in 4.x, print a warning on stderr, and go in the next major:
  - `meta enrich --lang` → `--assume-language` (`--language` writes
    `dc:language`; this one only steers the lookup);
  - `meta enrich --cover` → `--include-cover` (`meta set --cover` takes an
    image path);
  - `meta show --json` → `meta show --format metadata` (`--json` is the
    shared envelope in `check`).
- The `check` and `repair` JSON envelopes now say `"convention": "0.7"`.
- Optimize writes out the named characters an XHTML 1.x DOCTYPE declared
  (`&nbsp;`, `&rsquo;`, …) when it replaces that DOCTYPE with EPUB 3's,
  instead of leaving them undeclared for the final repair pass. Same output,
  much faster on books with many documents: an 805-document book took 11
  minutes on the command line and timed out on the web; it now takes 5
  seconds.
- epubveri 0.31.0, epubsana 0.34.0 and kepubverto 0.2.3 (crates and the
  web's Validate and Repair modules together), on styloria 0.15.

### Security
- HTTPS (metadata lookup, OCR model download, Smart Import): rustls-webpki
  0.103.16 and webpki-roots 1.0.10 (RUSTSEC-2026-0382, RUSTSEC-2026-0381:
  distrusted intermediates could be accepted).

## [web-v1.28.0] - 2026-10-22

### Changed
- **Validate runs epubveri 0.31.0 and Repair epubsana 0.34.0** in the
  browser, the same versions as the CLI. Repair gains the two fixes of
  cli-v4.3.0 (a list placed directly in another list, an image declared as
  the wrong standard type). On 60 shelf books, Repair agrees with the CLI on
  every one.

### Fixed
- Optimize carries the upgrade fixes of cli-v4.3.0: layout attributes and
  obsolete elements EPUB 3 no longer allows are written as HTML and CSS; an
  empty unique identifier points at the book's one real identifier; an `id`
  the upgrade made invalid is renamed with its links. Test shelf, Repair then
  Optimize: 394 → 427 of 562 books come out valid (web-v1.27.0 → web-v1.28.0),
  and no book has more errors than before.
- Optimize no longer times out on books with many XHTML 1.x documents (an
  805-document book went from over the 120-second limit to 5 seconds).

### Security
- HTTPS (metadata lookup, Smart Import): rustls-webpki 0.103.16 and
  webpki-roots 1.0.10 (RUSTSEC-2026-0382, RUSTSEC-2026-0381).

## [cli-v4.2.0] - 2026-10-17

### Changed
- **zip 9** for reading and writing EPUB containers, and the family on it:
  epubveri 0.29.1, epubsana 0.31.0, kepubverto 0.2.1 (crates and the
  web's Validate and Repair modules together). zip 8 is gone from the
  build; every zip below 9.0.0 fails `cargo audit`
  (RUSTSEC-2026-0367/0368/0369, in extraction code epublift never calls).
  Plus the dependencies' compatible updates. Measured on our 562-book test
  shelf: converted books, `.eparc` archives and restores are the same as
  before (the new build also restores the old build's archives), upgraded
  and repaired books get the same findings, and the web's Validate and
  Repair agree with the CLI.
- `epublift check` and web Validate (epubveri 0.29):
  - an entry that cannot be inflated is a fatal PKG-008 (with RSC-003 for
    `container.xml`, OPF-001 for the package document), where it used to
    read as a missing file, so an unreadable `container.xml` came out VALID;
  - a wrong CRC alone is no longer a finding, as in epubcheck;
  - a compressed `mimetype` with the right contents is advisory (NEXT-016),
    not an error. epublift's own output always stores it.
- `.eparc` archiving applies the converter's entry-count and decompressed-size
  limits to the book it reads.

### Fixed
- A book with an entry longer than its header declares (zip 9 refuses to
  read one; zip 8 and epubcheck read it whole) converts, archives and shows
  its metadata as before. Stored and deflated entries are inflated from
  their raw bytes, as in epubveri, epubsana and kepubverto.

## [web-v1.27.0] - 2026-10-17

### Changed
- **Validate runs epubveri 0.29.1 and Repair epubsana 0.31.0** in the
  browser, the same versions as the CLI, with the Validate changes of
  cli-v4.2.0 (unreadable entries are a fatal PKG-008; a wrong CRC alone and a
  compressed `mimetype` are no longer errors). On 50 shelf books, both agree
  with the CLI on every one.
- Archive applies the converter's entry-count and decompressed-size limits.

### Fixed
- Optimize, Metadata and Archive read a book with an entry longer than its
  header declares, as before zip 9 (see cli-v4.2.0).

## [cli-v4.1.0] - 2026-10-17

### Changed
- **`epublift repair` and the upgrade run epubsana 0.30.0.** New repairs:
  - Every XHTML 1.x named entity is mapped, not 117 of the 248 (`&emsp;`
    and the rest of the Latin-1, symbol and special sets).
  - A link nested inside another link in an EPUB 3 document is unwrapped,
    as it already was in EPUB 2.
  - Spaces in content-document URLs are percent-encoded.
  - An XHTML file declared as `text/html` is declared as
    `application/xhtml+xml` (needs a decision).
  - A `<script>` whose file is not in the book is deleted, with the
    document's `scripted` property when nothing else needs it (needs a
    decision: the four shelf cases all name Kobo's `kobo.js`).
- **The upgrade relabels XHTML files declared as `text/html`** with
  epubsana's `fix.html_media_type`, applied without asking like the empty
  `<title>` fix. EPUB 2 only warns about the label; EPUB 3 rejects it, so
  every upgrade of such a book failed validation. The file must parse as
  XHTML, or the label stays. epubveri never fully checked a file labelled
  `text/html`, so the relabel can bring defects the book always had to
  light: on the test shelf, 95 hidden errors in one book and 2 in
  another. The deleted-script fix stays out of the
  upgrade: it answers no EPUB 3 requirement, and `repair` asks for it.
- Measured on our 562-book test shelf against cli-v4.0.0: upgraded books
  that validate 293 → 301; after `repair -y` 378 → 398. Of 252 valid
  books, 249 stay valid, as before.

### Fixed
- **The upgrade no longer adds errors of its own** in four shapes found on
  the test shelf:
  - A package document that writes its namespace with a prefix
    (`<ns0:package>`, from some converters) gets its added `meta` and
    `item` elements with the same prefix; before, they fell outside the
    namespace and broke the package (6 of 562 books).
  - A `<guide>` reference without a title becomes a landmark labelled with
    its type ("Cover") instead of an empty link; a table-of-contents entry
    with a blank label gets "Untitled", as a missing one already did
    (7 books).
  - A `<guide>` that lists the same reference twice yields one landmark
    (1 book).
  - Links in the generated `nav.xhtml` percent-encode spaces in file names
    (`My%20Book_split_004.html`); before, they were copied from `toc.ncx`
    as invalid URLs (4 books).

## [web-v1.26.0] - 2026-10-17

### Changed
- **Repair runs epubsana 0.30.0** in the browser, the same version as the
  CLI, with its new repairs (see cli-v4.1.0). On 50 shelf books, the
  browser's Repair and `epublift repair -y` leave the same error count on
  every one.
- **Optimize** gets the upgrade fixes and the `text/html` relabel of
  cli-v4.1.0.

## [cli-v4.0.0] - 2026-10-16

### Security
- **rustls 0.23.46** (RUSTSEC-2026-0346 to 0349, published on release day),
  used for the metadata lookups' HTTPS connections.

### Changed
- **Breaking: images are kept as they are by default.** `epublift -i
  book.epub` upgrades the structure and leaves JPEG and PNG untouched; add
  `--webp` to re-encode them to WebP (size-safe, as before). Many readers,
  Kobo e-ink among them, show WebP blank, so keeping images is the default
  that works everywhere. `--keep-images` still works (it is now the default),
  `--target 3.4` still re-encodes to its formats unless `--keep-images` is
  given, and `--kepub --webp` is the same as `--kepub --kepub-webp`. `restore`
  follows the same rules, with `--webp` for WebP on re-target.
- **Breaking: the default report goes beside the output**, not beside the
  input. With `-o elsewhere/`, a run no longer writes `<input>_report.txt`
  into the input's directory, which may be read-only or shared. Without `-o`
  nothing changes; `-r/--report` still sets the path.
- **`epublift check` runs epubveri 0.28.0 and `epublift repair` runs
  epubsana 0.29.0.** epubveri checks `<style>`, `<script>`, `<meta>` and
  `<base>` in EPUB 2 against XHTML 1.1's attribute lists, grades the encoding
  of every XML file, checks MathML attribute names per element (`<mi title>`
  is now `RSC-005`, as in epubcheck) and names the rule and the element path
  on SVG findings. epubsana adds safe fixes, applied without asking: SVG
  attribute and element names back to their camelCase (`viewbox` →
  `viewBox`, `lineargradient` → `linearGradient`), and `dir="LTR"`/`"RTL"`
  lowercased. It now asks before giving a document with no `<title>` one,
  before giving an NCX `navPoint` with no `id` one, and an empty title falls
  back to the book's title. It drops an empty optional metadata element in
  an EPUB 3 package too, where it is an error, not only in EPUB 2. Measured
  on 562 books, epubveri 0.26.0 against 0.28.0: the same findings, statuses
  and exit codes on every book.
- **`--kepub` runs kepubverto 0.2.0**, the family's KEPUB converter, in place
  of epublift's own transform. The span ids are kepubify's, as before, but
  kepubverto inserts its markup without re-serializing the document, so
  every other byte stays as it was, and its Kobo style element is valid.
  Measured on 562 books, graded by epubveri 0.28.0 against the same
  conversion without `--kepub`: the old transform added findings to every
  book (4,686 `RSC-005` errors, 22,128 `RSC-036` usage notes); kepubverto
  adds none. `--kepub` with the experimental Zstandard packaging is now
  refused (Kobo reads only a conformant EPUB).
- **The `gen-sample` test-book binary needs the `gen-sample` feature**
  (`cargo run --features gen-sample --bin gen-sample`), so installing the
  crate installs `epublift` alone. The package sent to crates.io holds only
  the code, README, LICENSE and CHANGELOG.

### Fixed
- **An upgraded book stays valid far more often.** Measured on 562 books
  (epubveri 0.28.0): of 252 valid inputs, 249 come out valid (54 with
  cli-v3.3.0); 44 invalid inputs come out valid. What changed:
  - **EPUB 2 metadata is translated to EPUB 3** instead of carrying
    attributes EPUB 3 forbids. `opf:role`, `opf:file-as` and an
    identifier's `opf:scheme` become `<meta refines>` (`role`, with
    `scheme="marc:relators"` for a MARC code; `file-as`;
    `identifier-type`); an empty element just loses them. Of several
    `dc:date`s one stays (publication first); a modification date gives way
    to `dcterms:modified`, a creation date becomes `dcterms:created`.
  - **The upgrade finishes with epubsana's EPUB 3 fixes**, run on the
    packaged book. Its safe fixes are applied — named entities such as
    `&nbsp;` become the characters they stand for (the new DOCTYPE declares
    none), inline SVG gets the manifest's `svg` property — and three fixes
    that EPUB 3 requires of a book EPUB 2 accepted: an empty `<title>`
    filled from the book's table of contents, heading or title, the
    `Content-Type` meta spelled as EPUB 3 wants it, an empty metadata
    element dropped. Other fixes that need a decision are left to
    `epublift repair`.
  - **The navigation document generated from `toc.ncx` escapes its text.**
    A label such as `A &amp; B` was written back as a bare `&`, which made
    the whole book invalid (`RSC-016`, fatal).
  - **An SVG 1.1 DOCTYPE is dropped** (`OPF-073`: EPUB 3 allows no external
    identifier on SVG), unless it declares entities the file needs.
- **A conversion that makes the book larger says so**: "Size grew from 0.86
  MB to 0.92 MB (+6.7%)" instead of "Size reduced … (-6.7% savings)". The
  first line of `--help` no longer says images are converted to WebP.
- **`-V` no longer says `.dirty` for a clean `cargo install --git` build**
  (Cargo's untracked `.cargo-ok` marker counted as a change), and takes no
  hash from a repository the crate merely sits inside.
- **Help texts:** `meta enrich --lang` applies even when the book has a
  `dc:language` and is never written into the book; `meta set --isbn` writes
  a `dc:identifier`, not `dc:source`; `-q/--quality` covers AVIF/JPEG XL too.

## [web-v1.25.0] - 2026-10-16

### Security
- **rustls 0.23.46** (RUSTSEC-2026-0346 to 0349, published on release day),
  used for the metadata lookups' HTTPS connections.

### Changed
- **The modes follow the order a book goes through them:** Validate,
  Repair, Metadata, Optimize, then Archive, Restore, Import, Smart. The page
  opens on Validate, and the opening text (13 languages) tells that order:
  check, repair where a fix is certain, complete the metadata, modernize.
- **Keep original is the pre-selected image format** in Optimize and
  Restore; WebP is one click away.
- **Validate runs epubveri 0.28.0 and Repair runs epubsana 0.29.0** in the
  browser, the same versions as the CLI (see cli-v4.0.0). Measured on 562
  books: the browser validator gives the same counts as the CLI on all 562.
- **The .kepub output runs kepubverto 0.2.0** and no longer adds findings to
  the book (see cli-v4.0.0).

### Fixed
- **Optimize keeps a valid book valid far more often:** of 252 valid books
  on our 562-book test shelf, 249 come out valid (54 before). The EPUB 2
  metadata is translated to EPUB 3, epubsana's EPUB 3 fixes finish the
  upgrade, the generated navigation document escapes its text, and an SVG
  1.1 DOCTYPE is dropped (details under cli-v4.0.0).

## [cli-v3.3.0] - 2026-10-08

### Added
- **Change a book's cover** (issue #61). `meta set --cover new.jpg` makes a
  JPEG or PNG (up to 10 MB) the cover; `meta enrich` shows Open Library's
  cover next to the book's own, with both sizes, and `--cover` uses it;
  `meta show` prints the cover. The image goes in as given. Every page that
  shows the old cover follows, including Calibre's SVG cover pages, which
  take the new size; a book with no cover gets one, with a cover page first in
  the reading order. Nothing is written if the result would have more errors.
  On 544 books every cover was set and none came out with more errors. See
  `docs/metadata.md` § Cover.

### Fixed
- **Editing an EPUB 2 book's metadata no longer makes it invalid.** The writer
  put EPUB 3 markup (`refines`, `property` metas, `dcterms:modified`) into
  EPUB 2 packages: re-writing just the title added RSC-005 errors to 457 of
  457 EPUB 2 books on our shelf (2,285 in all). EPUB 2 is now written in
  EPUB 2's own syntax (`opf:role`, `opf:file-as`, `opf:scheme="ISBN"`,
  Calibre's series metas). An EPUB 2 book has no subtitle field, so
  `--subtitle` on one is refused with a message instead of written, and
  `meta enrich` no longer proposes one.
- **Setting a field to the value it already has changes nothing.** Before, it
  dropped every `dc:language` but the first, and added a second copy of an
  ISBN the book already carried.
- **An author who stays keeps their role and sort name** (`file-as`); a
  translator listed as a creator was turned into an author.
- **Metadata edits work on Calibre 0.7-era books** that write the OPF namespace
  as `ns0:` (6 books on our shelf failed with "unknown namespace prefix").
- **A series position may be a range** (`--series "Dune:1-6"`); it was read as
  part of the name.
- **Catalogue text is cleaned.** HTML entities are decoded (`Computers &amp;
  the internet` was written as is) and duplicate subjects are dropped,
  including broken copies (`Einfu hrung` next to `Einführung`).

Measured on 544 books: setting every field to its own value changes no field
on any book, a real edit (title, authors, publisher, series, ISBN) adds no
error to any book, and every author keeps role and sort name.

### Changed
- **`meta enrich` no longer writes subjects unless `--include-subjects` is
  given; it lists them.** Open Library merges many libraries' subject headings
  in their own languages with no language tag, so an English book got German
  and Dutch subjects.
- **`epublift check` runs epubveri 0.24.0 and `epublift repair` runs epubsana
  0.25.0.** epubveri checks SVG attributes per element and their keyword values
  as epubcheck 5.4.0 does (EPUB 2: RSC-005 errors; EPUB 3: RSC-025 usage
  only), and no longer flags a padded keyword (`fill-rule=" evenodd"`) or
  `paint-order`, `transform-box`, `transform-origin` at EPUB 3. epubsana reads
  ids and links as epubcheck does (whitespace trimmed, `%`-escapes resolved,
  NFC/NFD names match). Measured on 544 books, cli-v3.2.0 vs this release: the
  same findings, statuses and exit codes on every book, and every repaired file
  is byte-identical.

## [web-v1.24.0] - 2026-10-08

### Added
- **Cover in the Metadata form** (issue #61): keep the current cover, use the
  one the ISBN lookup found on Open Library (shown next to the book's own, with
  sizes, and a note when it is smaller), or upload a JPEG/PNG up to 10 MB. The
  covers are previewed as `data:` URLs; the browser never contacts a catalogue.
  The cover is changed as in cli-v3.3.0.
- **Subjects from a lookup are offered as tick boxes**, none ticked: catalogue
  subjects come from many libraries, in their languages.

### Fixed
- **Saving metadata no longer makes an EPUB 2 book invalid** — the form sends
  every field, so every save did it before (see cli-v3.3.0). The Subtitle field
  is off for an EPUB 2 book, which has none, and says why.
- **Saving keeps what the form does not show:** further `dc:language` values,
  an ISBN's own markup, authors' roles and sort names.
- **A metadata save reads the book with the zip-bomb limits** (entry count,
  decompressed size) the other modes already had.
- Catalogue text is cleaned, as in cli-v3.3.0.

### Changed
- **Validate runs epubveri 0.24.0 and Repair runs epubsana 0.25.0** in the
  browser, the same versions as cli-v3.3.0 (`vendor/VENDOR.md`). On 544 books
  the browser's Validate gives the same report as `epublift check`, and the
  browser's Repair (every fix ticked, another round while it reveals more)
  writes the same bytes as `epublift repair --yes`.

## [cli-v3.2.0] - 2026-10-08

### Changed
- **`epublift check` runs epubveri 0.23.0 and `epublift repair` runs epubsana
  0.24.0.** A malformed content document, SVG or package document now also
  reports what came before the break, as epubcheck does; an empty or broken
  SVG is RSC-016; stray text in package metadata is RSC-005; EPUB 2 SVG and
  XHTML-in-SVG follow epubcheck's rules; some EPUB 3 package `<meta>`/`link`
  cases are now RSC-005 or OPF-093. None of these touch a book epubcheck calls
  valid. Measured on 544 books, cli-v3.1.1 vs this release: the same findings,
  statuses and exit codes on every book.

### Fixed
- **`repair` no longer strips a no-break space when it wraps stray text in a
  `<div>`.** epubveri now reads a no-break space as text, as epubcheck does,
  so the old wrap left new stray-text errors behind. On 544 books the planned
  fixes change in 3, and each comes out of repair with fewer errors than
  before — one with 26 errors where it had 2,128.
- **`repair` no longer crashes on an href with `%` before a non-ASCII letter**
  (`%Bölüm.xhtml`); the href is left as written.

## [web-v1.23.0] - 2026-10-08

### Changed
- **Validate runs epubveri 0.23.0 and Repair runs epubsana 0.24.0** in the
  browser, the same versions as cli-v3.2.0 (`vendor/VENDOR.md`), with the same
  validator changes. On 544 books the browser's Validate and `epublift check`
  give the same report for every book.

### Fixed
- **Repair keeps no-break spaces** when it wraps stray text, and no longer
  stops on an href with `%` before a non-ASCII letter (see cli-v3.2.0).

## [cli-v3.1.1] - 2026-10-02

### Fixed
- **An `.eparc` that came out larger than its EPUB was reported as a negative
  saving.** `epublift archive` printed "-2.0% smaller"; it now says "2.0%
  larger", for each book and for the total. Seen on a book whose JPEGs carry
  several megabytes of embedded metadata: the EPUB had deflated them, and
  `.eparc` stores images as they are.

## [web-v1.22.1] - 2026-10-02

### Changed
- **Archive and Restore are marked Experimental**, like Import: each tab's
  description now opens with "Experimental." (all 13 languages).

### Fixed
- **An `.eparc` larger than its EPUB showed as "You saved -2%".** The result
  now reads "Larger by +2.0%", in all 13 languages.

## [cli-v3.1.0] - 2026-10-02

### Changed
- **`epublift check` runs epubveri 0.21.0 and `epublift repair` runs epubsana
  0.23.0.** A CSS syntax error (CSS-008) now says what is wrong and quotes it
  — `'margin' is not followed by ':'`, `'{' is never closed`, `invalid
  selector 'img . portrait' at '.'` — where it read only "CSS syntax error".
  Two CSS false positives are gone (a quoted or parenthesised unquoted `url()`
  naming a real file; a declaration directly in `@media`), and a rule inside
  `@font-face` or a value holding `{ }` is now a CSS-008, as in epubcheck, so
  such a book can fail where it passed. Reports come out in the same order on
  every run, and a stylesheet with very many findings is checked much faster.
  Measured on 544 books, cli-v3.0.0 vs this release: the same findings,
  statuses and exit codes on every book, 24 CSS-008 messages in 12 books
  reworded; `repair --dry-run` output identical on all 544.
- **Minimum supported Rust is 1.97** (latest stable − 2).

### Removed
- **The library's `epublift::repair` module, with `plan_repair` and
  `write_repaired`.** Both the command line (since cli-v3.0.0) and the web page
  (since web-v1.21.0) repair with epubsana, so nothing calls them. They were
  never documented and the crate is not published; code that called them
  through a git dependency should use epubsana's `repair()` instead. The CLI
  itself does not change.

## [web-v1.22.0] - 2026-10-02

### Changed
- **Validate runs epubveri 0.21.0 and Repair runs epubsana 0.23.0** in the
  browser, the same versions as cli-v3.1.0 (`vendor/VENDOR.md`). CSS syntax
  errors (CSS-008) now say what is wrong and quote it, two CSS false positives
  are gone, and a rule inside `@font-face` or a value holding `{ }` is now an
  error, as in epubcheck. A stylesheet with very many findings is checked much
  faster, which is felt most in the browser. On 544 books the browser's
  Validate and `epublift check` give the same report for every book.

## [web-v1.21.0] - 2026-10-01

### Changed
- **The Repair mode runs epubsana in the browser**, the repairer `epublift
  repair` runs since cli-v3.0.0, in place of the old three-fix repair on the
  server. The book is never uploaded. Drop an `.epub` and click **Find fixes**:
  the page lists every proposed fix with the safe ones ticked, each one opening
  to show why it is proposed and what it changes. Tick the fixes that need a
  decision if you agree, apply, and download `<name>_repaired.epub`. A fix that
  makes the book worse is undone automatically and shown as undone. When a fix
  lets epubveri check part of the book for the first time, **Find more fixes →**
  plans again on the repaired book. It is epubsana's published npm build
  (0.22.0, `vendor/VENDOR.md`); on *Project Hail Mary* with every fix approved it
  writes the same bytes as `epublift repair --yes`. The page's text is in all 13
  languages; the fixes' titles and reasons are epubsana's, in English.

### Removed
- **The server's `POST /repair` endpoint**, which the Repair page no longer
  calls; it now answers 404. Anyone who scripted against it can run
  `epublift repair` (cli-v3.0.0), which applies the same repair.

### Fixed
- **The privacy and beta notes in Validate no longer split into columns.** A note
  whose translation held bold text or a link rendered each piece as its own
  column; its text is now one line of prose, as in Repair's new note.
- **Validate's count line is readable.** "N error(s), N warning(s)" above the
  findings was dark brown on the dark result card; it is now the card's light
  text colour, as in Repair.

## [cli-v3.0.0] - 2026-10-01

**Major:** `repair` changes how it decides and what its exit code means; see
the first item. Nothing else in the command line changes.

### Changed
- **`epublift repair` now runs epubsana**, the veripublica family's repairer,
  in place of epublift's own three OPF fixes. It fixes what `check` finds
  wherever a fix is certain to be right: undeclared HTML entities, invalid ids
  and the links that point at them, repeated or dangling spine and manifest
  entries, empty metadata, unrecognised package versions, font rules for missing
  fonts, and more. On `tests/Project_Hail_Mary(Andy_Weir).epub` it clears 87 of
  1,171 errors and 33 of 37 usage notes, where the old repair cleared one error.
  On the 544-book test shelf, graded by the same epubveri 0.20.0, 346 books are
  valid after `repair --yes` against 251 after the old repair (247 before), and
  fatal plus error findings fall from 48,253 to 22,382 (old repair: 48,209). No
  valid book became invalid. The old repair also deleted the description of 3
  of those books (see web-v1.20.0); the new one keeps it.
  - **Safe fixes are applied; a fix that needs a decision is asked about** in a
    terminal, skipped without one, and applied without asking under the new
    `-y`/`--yes`. The old repair applied all of its fixes without asking, so a
    script that relied on it dropping a repeated spine entry now needs `--yes`.
  - **A fix that makes the book worse is undone**, and the report says which and
    why.
  - **A second pass runs by itself** when a fix lets epubveri check part of the
    book for the first time (an unrecognised package version, a fatal error that
    hid a chapter). A book whose `version="1.0"` showed one error is valid after
    one `repair`.
  - New: `--goal valid|openable` and `--format json` (the veripublica envelope,
    the same shape `epubsana --format json` prints).
  - **A run that applies no fix writes no file**, and the output path may not be
    the input.
  - **Exit codes now say whether the goal was met**, like `check`: `0` met, `1`
    not met, `2` the book could not be repaired at all. `repair` used to exit `0`
    whenever it wrote a file.
  - The web Repair mode still runs the old repair; it moves to epubsana in a
    later release. See `docs/repair.md`.
- **The validator moves to `epubveri` 0.20.0, on the CLI and in the browser.**
  It adds one error, PKG-021, for an image whose header stops before its width
  and height (a JPEG with no complete SOF segment, a PNG whose IHDR is cut short,
  a GIF that ends before its first image descriptor). epubcheck reports the same
  thing on the same files, so a book with such an image now fails where it
  passed before. On the 544-book test shelf no book's report changes. A
  truncated cover JPEG made for the purpose draws PKG-021 from both `epublift
  check` and the browser's Validate mode, which still give identical findings,
  in identical order, for every book. The browser build is epubveri's published
  npm package, as before (`vendor/VENDOR.md`).

## [web-v1.20.0] - 2026-10-01

### Fixed
- **Repair no longer deletes a book's description.** The Repair mode dropped a
  `dc:description` whose text sat in child elements
  (`<dc:description><p>…</p></dc:description>`) as if it were empty: it read
  only the element's first text node, which there is just a line break. Three
  of the 544 test-shelf books lost a description of 800 to 1,400 characters this
  way, and `epublift repair` up to cli-v2.3.0 did the same. An element that holds
  markup is now never empty, and a no-break space counts as content, as epubcheck
  counts it. The Repair mode still runs this older repair; it moves to epubsana,
  which cli-v3.0.0 runs, in a later release.

### Changed
- **Validate mode runs `epubveri` 0.20.0 in the browser**, the same validator
  as cli-v3.0.0: a book with an image whose header stops before its width and
  height now fails with PKG-021, as it does in epubcheck. On the 544-book test
  shelf no report changes, and the browser and `epublift check` give identical
  findings, in identical order, for every book.

## [cli-v2.3.0] - 2026-09-30

### Changed
- **The validator moves to `epubveri` 0.19.1, on the CLI and in the browser.**
  It now checks EDUPUB, EPUB Dictionaries, Indexes, Previews, collections,
  region-based navigation and ARIA roles the way epubcheck does, drops findings
  epubcheck never gives, reports every URL epubcheck's strict parser rejects
  under RSC-020 (not only those with spaces), judges the first file header of a
  container that cannot be opened, and reports RSC-010/RSC-011 once per link
  rather than once per target (so books with many such links show higher
  counts). Findings now come out in the same order on every run. A book that
  uses those specialised profiles may draw errors it did not draw before. On
  the 544-book test shelf no book's verdict changes: two books report more
  findings (RSC-010 61 → 67, one more OPF-003 usage note), and `epublift check`
  and the browser's Validate mode give identical findings, in identical order,
  for every book. 0.19.0 is skipped on purpose, because it slowed some large
  books down. The browser build is epubveri's published npm package, as before
  (`vendor/VENDOR.md`).
- **`--format`'s help uses the veripublica conventions' wording verbatim** on
  `check` and `meta show` — *"Report format. `human` (the default) is always
  supported; `json` is reserved for FORMATS.md."* — and shows the accepted
  values in its placeholder (`--format <human|json>`, `--format <human|metadata>`).

## [web-v1.19.0] - 2026-09-30

### Changed
- **Validate mode runs `epubveri` 0.19.1 in the browser**, the same validator
  as cli-v2.3.0. See cli-v2.3.0 for what changes in the reports. On the
  544-book test shelf the browser and `epublift check` give identical
  findings, in identical order, for every book.

## [cli-v2.2.0] - 2026-09-25

### Added
- **`epublift --version` (`-V`)** prints the version you are running, as the
  veripublica conventions ask of every tool — with the exact commit as SemVer
  build metadata when the build knew it (`epublift 2.2.0+<commit>`, plus `.dirty`
  for a build from uncommitted changes), and the plain version otherwise.

## [web-v1.18.0] - 2026-09-25

### Added
- **The footer says which CLI release the page runs:** `web 1.18.0 · cli 2.2.0
  · @<commit>`, each part linked to its release notes or commit. Web and CLI are
  built from the same library, so the CLI number names exactly the engine
  behind the page. `/version` gains the same, as `engine`, plus the linked
  `epubveri`; and a Validate result now names the validator that ran in the
  browser (`epubveri 0.17.5+ec09da4`). Copying the footer no longer runs the
  version into the text before it.

## [cli-v2.1.0] - 2026-09-25

### Added
- **`--format` on `check` and `meta show`**, as the veripublica conventions
  ask of every command. `check --format <human|json>`: `json` is the shared
  machine envelope. `meta show --format <human|metadata>`: `metadata` is the
  book's metadata as a JSON object — not `json`, which the conventions reserve
  for the envelope. `--json` keeps working on both as the older spelling
  (`--format json` and `--format metadata` respectively) and prints the same
  bytes. An unsupported value, `--format` given twice, or `--json` together
  with `--format` exits `2` with a message naming the supported values.

### Changed
- **Building from source now needs Rust 1.96 or newer (was 1.94).** The minimum
  follows a stated policy — latest stable minus two, reviewed at every release —
  and a new CI job builds every shipped feature with exactly that version, so a
  dependency that raises its own minimum is caught the day it lands. Release
  binaries, packages and the Docker image are unaffected: they are built with
  the latest stable Rust.
- **Archiving is about a quarter faster.** The pure-Rust Zstandard codec behind
  `.eparc` (`structured-zstd`) moves from 0.0.40 to 0.0.55, which also brings
  its decoder fixes. Measured on the 474-book test shelf: total archive time
  304 s → 234 s, archive size unchanged (+0.01%), and every combination of old
  and new versions restores every book's content exactly — archives made
  before this release open with it, and archives made with it open in older
  releases.
- **PDF OCR is about a quarter faster.** The pure-Rust OCR engine moves to
  `ocrs` 0.13 on `rten` 0.26. On the scanned PDFs at hand the recognised text
  is word-for-word the same as before, in 24% less time. The OCR models are
  unchanged (still downloaded once, on first use).
- **`quick-xml` 0.41 → 0.42**, the parser that reads and rewrites each book's
  package document, metadata and content for convert, kepub, `meta` and
  repair. 0.42 works in text rather than bytes and adds a fix for a panic on
  malformed attribute input. Its stricter UTF-8 handling never reaches us:
  epublift already hands it UTF-8 text, and none of the 22,847 XML documents
  on the 474-book test shelf is in another encoding. Convert, kepub,
  `meta show`, `meta set` (every field) and repair produce identical output on
  all 474 books.

## [web-v1.17.1] - 2026-09-25

### Security
- **Web: the per-IP rate limit can no longer be sidestepped with a forged
  header.** The service keyed its rate limit on the *first*
  `X-Forwarded-For` entry, which is whatever the client sends — a reverse
  proxy such as Nginx Proxy Manager keeps that value and appends the real
  address after it. Sending a different made-up address with every request
  therefore meant never being limited, including on the paid Smart Import
  calls. Now the header is read only when the connection comes from a
  loopback or private-network address (the reverse proxy), and then only its
  rightmost entry, the address the proxy saw. Checked through an Nginx
  configured like Nginx Proxy Manager: nine requests with forged addresses
  were all served before; now the seventh is refused, as for any client.

### Changed
- **Archive mode is about a quarter faster** and **quick-xml moves to 0.42** —
  the same engine changes as cli-v2.1.0, with identical output.
- **Building `epublift-web` from source needs Rust 1.96 or newer** — the same
  minimum as cli-v2.1.0, tested in CI. The Docker image is built with the latest
  stable Rust and is unaffected.

## [cli-v2.0.0] - 2026-09-24

A major release because `check`'s machine output and exit code changed (both
marked **BREAKING** below). Everything else is fixes, security and upkeep.

### Changed
- **Upgraded the validator engine to `epubveri` 0.17.5 (from 0.4.4) — on both the
  CLI and the browser.** `epublift check` and the web app's client-side Validate
  mode were re-pointed together, and on the 474-book test shelf they report
  identical findings — status, counts, and every finding's ID, severity, file,
  line, column and message — for every book. Against epubcheck's own test suite
  epubveri now catches 99.7% of the cases that should be flagged with the same
  message ID and raises no false alarm on the valid ones. On the shelf, 115
  books change verdict compared with 0.5.9, and epubcheck 5.3.0 was run on each
  of them as referee: 86 books that wrongly failed now pass (85 confirmed by
  epubcheck), 29 that wrongly passed now fail (all 29 confirmed), and the one
  disagreement is a documented, deliberate epubveri departure — a stray `;` in a
  CSS declaration list, which the CSS specification allows and epubcheck's
  older parser rejects. Among the fixes, many from MobileRead forum reports,
  mostly **EPUB 2 false positives**:
  - `&nbsp;`, `&eacute;`, `&copy;` and the other standard HTML named entities no
    longer raise a spurious **fatal** `RSC-016` in EPUB 2 content. (The most
    painful of the set: `&nbsp;` is everywhere, especially in French books.)
  - An EPUB 2 package with several `dc:date` elements — the creation/modification
    pair Sigil and Calibre write — is no longer flagged `RSC-005`, and a legacy
    OpenType font no longer draws `OPF-090`. Both are EPUB 3-only concepts.
  - A valid `<meta http-equiv="Content-Type">` in EPUB 2 content is no longer
    flagged: the exact-value rule is HTML5's, so it applies to EPUB 3 only.
  - Ordinary `META-INF/` metadata (Apple's `com.apple.ibooks.display-options.xml`,
    calibre's bookmark files) no longer draws `PKG-025`.
  - A nav `index` landmark no longer draws a false `RSC-005`.
  - Genuinely malformed content documents (e.g. an unclosed `<p>`) are no longer
    **silently accepted** — they now fail with `RSC-016` at the exact spot.
  - `RSC-005` now names *what* is wrong ("element \"p\" is not allowed here")
    instead of a blanket schema message, reports every offending node rather than
    only the first, and `RSC-011` points at the source `<a>` rather than the OPF
    root.
  - The engine also stops pulling second copies of `zip` and `roxmltree` into the
    build: it now shares the versions epublift already uses.
  - Findings now include epubcheck's `info` and `usage` levels, and the JSON
    `summary` always carries all five counters, zeros included.
- **BREAKING: `check --json` now emits the shared veripublica machine envelope**
  ([FORMATS.md](https://github.com/veripublica/conventions/blob/main/FORMATS.md))
  instead of a bespoke array, so epublift's validation output can be consumed by
  anything that already reads epubveri's or epubsana's — no per-tool parsing. One
  object per run: `{tool, tool_version, convention, status, inputs[]}`. Findings
  gain `rule` (a stable semantic sub-code such as `opf.spine.duplicate_itemref`,
  distinguishing the many unrelated violations one ID like `RSC-005` can mean),
  `data.params`, and `data.element_path` — an XPath-style path to the offending
  node, resolvable with the accompanying `namespaces` map. See
  [docs/validate.md](docs/validate.md#json) for the shape and a migration note.
- **BREAKING: an input that cannot be read now exits `2`, not `1`.** Exit `1`
  means every input was graded and at least one book is invalid; exit `2` means
  at least one input could not be processed at all (a missing file, an unreadable
  one) — so a typo in a path is no longer indistinguishable from a bad book. Both
  are non-zero, so an ordinary `check … || exit 1` gate is unaffected. Every
  input is still processed and reported even when an earlier one fails.

### Fixed
- **A fatally broken book no longer reports `(0 errors, 0 warnings)`.** epubveri
  counts fatal-severity findings apart from errors, so a book stopped dead by a
  corrupt container — the whole reason it failed — summarised as a failure that
  named nothing. Both surfaces now name them only when there are any: the CLI
  reads `FAIL book.epub (1 fatal, 0 errors, 0 warnings)`, and the web report's
  count line matches.
- **PDF import: text now comes from whichever extractor reads the page better.**
  Newer lopdf reads pages its `extract_text` used to give up on, but on some
  fonts it runs the words together ("Atyearend2022,Berkshirewas…") and on an
  unreadable composite font it returns the raw glyph codes as letters
  ("DXWKRUV" for "authors"). Our own extractor, which places spaces from the
  real glyph widths, used to take over only when lopdf found nothing. Now, on a
  born-digital page, both run and the text with fewer run-together words wins
  (lopdf's on a tie, as before); on a scanned page with an OCR text layer lopdf
  still reads first. Measured on 126 real PDFs against the previous release: 13
  more documents import (74 vs 61), 27% more text comes through, and
  run-together words drop from 0.27% to 0.21%; the reference books in `tests/`
  import byte-identically.

### Security
- **One crafted upload could take the whole web server down; now it is declined.**
  epublift parses a book's `container.xml`, package document and NCX with
  roxmltree, which recurses per nesting level: an EPUB whose package document
  nested 20,000 elements (1.2 MB) overflowed the stack, and in Rust that aborts
  the process — the `epublift-web` container exited, taking every conversion in
  flight with it. Found by epubveri, reproduced against the server. Every such
  parse (eight sites, in the CLI and the web service alike) now runs epubveri's
  `xmlguard::check` first, which declines nesting deeper than 256 levels, more
  than 256 attributes on one element (quadratic to parse), more than a million
  elements, or runaway entity expansion — with an ordinary error. No real book
  comes near: the deepest document on the 474-book test shelf nests 24 levels,
  and convert, kepub, `meta show` and repair produce identical output on all 474
  before and after. `epubveri` is therefore always linked now (the validator
  itself stays behind the `validate` feature); the binaries did not grow.
- **Dependencies refreshed to their latest compatible releases** (`cargo update`,
  135 lockfile changes). This clears two advisories — `rustls` 0.23.40
  (RUSTSEC-2026-0285, TLS 1.3 handshake messages accepted across encryption
  levels) and `crossbeam-epoch` 0.9.18 (RUSTSEC-2026-0204) — and the `anyhow`
  (unsound) and `spin` (yanked) warnings. `archmage`/`magetypes`/`archmage-macros` are held at 0.9.26: 0.9.27+ no longer
  compiles `jxl-encoder-simd` 0.3.0 (the JPEG XL encoder) on ARM64.
- **`quick-xml` 0.40 → 0.41**, clearing two advisories on the parser that reads
  every uploaded book's package, metadata and content: RUSTSEC-2026-0194
  (quadratic time on a start tag with many attributes) and RUSTSEC-2026-0195
  (unbounded namespace-declaration allocation). No code change was needed;
  convert, kepub, `meta show` and repair produce identical output on all 474
  books of the test shelf. 0.42 is a separate decision: it rewrites the API
  around `&str` and rejects non-UTF-8 input outright.
- **`lopdf` 0.34 → 0.45** (PDF import), clearing RUSTSEC-2026-0187 (stack
  overflow on deeply nested PDF objects) and picking up fixes for four crashes
  on crafted PDFs and a bound on object-graph recursion.
- **HTTPS client: the pure-Rust crypto provider now comes from the maintained
  code line.** `rustls-rustcrypto`'s only release (0.0.2-alpha, 2024) pulls
  `rustls-webpki` 0.102 with four advisories (RUSTSEC-2026-0049, -0098, -0099,
  -0104); its main branch no longer does, so it is now pinned to a reviewed
  commit until a release is cut. The HTTPS client stays pure Rust — no C
  toolchain — and still runs on every CPU we ship for, Raspberry Pi 4
  included. Handshakes to every host we talk to (Open Library, Google Books,
  Mistral, the OCR model store) measure the same as before. One advisory
  remains accepted, with its reason in `.cargo/audit.toml`: the `rsa` Marvin
  side channel concerns RSA private keys, and a TLS client verifying server
  signatures holds none.
- **Dependencies are now audited continuously.** A new `Audit` workflow checks
  `Cargo.lock` against the RustSec advisory database whenever the dependencies
  change and every Monday; the few accepted advisories are listed, each with
  its reason, in `.cargo/audit.toml`. Dependabot now proposes weekly updates
  for the Rust crates, the GitHub Actions and the Docker base image.
- **CI now builds and tests on ARM64 as well as x86-64**, since the SIMD image
  codecs compile different code per architecture. A `SECURITY.md` now says how
  to report a vulnerability privately and what counts as one, including for
  the hosted web service.

## [web-v1.17.0] - 2026-09-24

### Changed
- **Validate runs `epubveri` 0.17.5 in the browser (from 0.4.4)** — the same
  engine and the same findings as `epublift check` in cli-v2.0.0, verified
  identical on all 474 books of the test shelf. See cli-v2.0.0 for what the new
  engine fixes: fewer false positives (86 wrongly failing shelf books now pass,
  85 of them confirmed by epubcheck) and real errors it used to miss (29 books,
  all confirmed).
- **Web: the browser validator is now epubveri's own published build**
  (`@veripublica/epubveri-wasm` from npm, built by epubveri's CI from its
  release tag with a provenance attestation), vendored byte-for-byte beside a
  small loader instead of rebuilt locally. `epublift-web/static/vendor/VENDOR.md`
  records the version, digests and update steps. The module grew from about
  1 MB to 2 MB; it still loads only when the Validate tab is first used.
- **Web: the Validate report now shows all five severity levels.** Findings carry
  epubcheck's full vocabulary — `fatal`, `error`, `warning`, `info`, `usage` —
  instead of folding fatals into errors and usage notes into info. `fatal` is
  ranked above `error` with a tinted chip. Localized in all 13 UI languages.

### Fixed
- **Web: the Validate severity colours are legible again.** They were the light
  theme's values, but the result panel is dark — `INFO` sat at **1.86:1**
  contrast (invisible), and `ERROR`/`WARNING` at 3.3–3.6:1 both missed WCAG AA
  for body text. All five levels now use the veripublica family's measured dark
  ramp and clear AA (6.4:1 – 9.2:1) on that panel.
- **Validate: the result panel is inset like the rest of the results.** The
  counts line, the "Fix these issues" button and the findings table sat flush
  against the panel's left edge.
- **PDF import: text now comes from whichever extractor reads the page better.**
  Newer lopdf reads pages its `extract_text` used to give up on, but on some
  fonts it runs the words together ("Atyearend2022,Berkshirewas…") and on an
  unreadable composite font it returns the raw glyph codes as letters
  ("DXWKRUV" for "authors"). Our own extractor, which places spaces from the
  real glyph widths, used to take over only when lopdf found nothing. Now, on a
  born-digital page, both run and the text with fewer run-together words wins
  (lopdf's on a tie, as before); on a scanned page with an OCR text layer lopdf
  still reads first. Measured on 126 real PDFs against the previous release: 13
  more documents import (74 vs 61), 27% more text comes through, and
  run-together words drop from 0.27% to 0.21%; the reference books in `tests/`
  import byte-identically.

### Security
- **One crafted upload could take the whole web server down; now it is declined.**
  epublift parses a book's `container.xml`, package document and NCX with
  roxmltree, which recurses per nesting level: an EPUB whose package document
  nested 20,000 elements (1.2 MB) overflowed the stack, and in Rust that aborts
  the process — the `epublift-web` container exited, taking every conversion in
  flight with it. Found by epubveri, reproduced against the server. Every such
  parse (eight sites, in the CLI and the web service alike) now runs epubveri's
  `xmlguard::check` first, which declines nesting deeper than 256 levels, more
  than 256 attributes on one element (quadratic to parse), more than a million
  elements, or runaway entity expansion — with an ordinary error. No real book
  comes near: the deepest document on the 474-book test shelf nests 24 levels,
  and convert, kepub, `meta show` and repair produce identical output on all 474
  before and after. `epubveri` is therefore always linked now (the validator
  itself stays behind the `validate` feature); the binaries did not grow.
- **Docker: the runtime image is now based on Alpine 3.24 (was 3.20).** Alpine
  3.20 reached end of support on 2026-04-01 and no longer receives security
  fixes; 3.24 is supported until 2028-06. The server binary is fully static, so
  nothing else changes.
- **Every dependency fix of cli-v2.0.0 ships in the server too**: the `rustls`,
  `quick-xml` and `lopdf` advisories are cleared, and the pure-Rust HTTPS crypto
  provider moved to its maintained code line. See cli-v2.0.0 for the details.

## [cli-v1.13.0] - 2026-07-08

### Changed
- **Upgraded the validator engine (`epubveri` 0.1 → 0.4.4).** Validation is now
  materially more accurate — several common false positives are gone, so books
  that wrongly failed before now pass:
  - Legacy OPF2-style `<meta name="cover" content="…"/>` no longer flagged
    `RSC-005` ("property must not be empty").
  - Full-timestamp `dc:date` values (e.g. `2025-04-24T17:00:00Z`) no longer
    flagged `OPF-054` — a valid W3C-DTF timestamp is accepted.
  - `@media` / `@supports` / `@container` stylesheets no longer flooded with
    spurious `CSS-008` "syntax error" (common in Vellum-produced books).
  - `OPF-096` non-linear reachability now matches epubcheck's self-link rule
    (a nav that links to itself passes; a genuinely unreachable one is flagged).

### Added
- **`check` now reports the exact source position.** When the engine can pin
  one, a finding's location reads like a compiler diagnostic —
  `file:line:column` (e.g. `content.opf:103:5`) — making problems directly
  actionable. Checks with no single line to point at still show just the file.

## [web-v1.16.0] - 2026-07-08

### Changed
- **Re-vendored the client-side validator to `epubveri` 0.4.4** (WASM). The
  browser "Validate" mode now runs the same upgraded engine as the CLI, so it
  no longer reports the false positives fixed above (legacy `<meta name>`,
  full-timestamp dates, `@media` stylesheets, non-linear nav).

### Added
- **Validate report shows the exact `file:line:column`** in the location
  column, matching the CLI, when the engine pinned a position.

## [cli-v1.12.0] - 2026-07-06

### Added
- **Fix common EPUB issues (`epublift repair`).** New CLI subcommand that
  automatically fixes three specific structural defects in an EPUB's package
  document — nothing else, and no per-issue prompts, all applicable fixes are
  applied in one pass:
  - **Duplicate spine entries** — the same chapter listed twice in the
    reading order; the first occurrence is kept, later ones are dropped.
  - **Empty or legacy metadata fields** — blank `dc:title`, `dc:date`,
    `dc:publisher`, etc. are removed. Safety guard: the book's only
    title/identifier/language, or its unique-identifier anchor, is never
    removed even if empty.
  - **Dangling references** — a manifest entry pointing at a file that
    doesn't exist in the archive, or a spine entry pointing at a manifest
    entry that doesn't exist (including one just removed above).

  This is deliberately narrow — it doesn't touch content documents (chapter
  XHTML), and it's not a substitute for `check`/Validate, which still covers
  far more of the spec. Writes a new file; the input is never modified.
  `--dry-run` previews the fix without writing anything. Ships in the
  default build (no new dependencies). See [docs/repair.md](docs/repair.md).

## [web-v1.15.0] - 2026-07-06

### Added
- **"Repair" web mode.** A new tab, separate from Validate, that runs the same
  fix server-side (the three issue types described above) and offers the
  repaired file for download. A failing Validate result now shows a
  **"Fix these issues →"** link that hands the already-selected file to
  Repair without re-uploading. The result always notes that repair only
  covers those three issue types today — run Validate for the full picture.
  All 13 UI languages.
- **Mode tab bar reorganized.** Tabs now wrap onto 2 rows instead of shrinking
  into one cramped line as more are added, and are grouped logically: Optimize
  → Validate → Repair → Metadata → Archive → Restore → Import → Smart.

## [cli-v1.11.0] - 2026-07-04

### Added
- **Validate an EPUB against the spec (`epublift check`).** New subcommand that
  checks one or more EPUBs and reports problems with epubcheck-compatible
  message IDs (`RSC-005`, `OPF-053`, `PKG-016`, …). Powered by
  [epubveri](https://github.com/ePubLift/epubveri) — our own **pure-Rust,
  JVM-free** alternative to W3C `epubcheck` (no Java, no external process),
  consumed as the published crates.io crate. Grep-style exit code (`0` valid,
  `1` problems found) for CI gating; `--json` for tooling; `--quiet` to show
  only failing files; `--profile dict|edupub|idx|preview` for extension specs.
  Behind the opt-in `validate` build feature (shipped in the release binaries).
  epubveri is pre-1.0 (~98.8% message-ID recall vs epubcheck — not yet full
  parity), and `check` says so. See [docs/validate.md](docs/validate.md).

## [web-v1.14.0] - 2026-07-04

### Added
- **"Validate" mode — client-side EPUB validation (WASM).** The web UI gains a
  Validate tab that runs epubveri **entirely in the browser** as WebAssembly —
  the file is **never uploaded**, no server round-trip. Shows the pass/fail
  verdict and a table of spec problems with epubcheck-compatible message IDs.
  The `wasm-pack --target web` build is vendored and served same-origin; CSP adds
  `'wasm-unsafe-eval'` so the WASM can compile. Beta-labelled, honest about
  epubveri's pre-1.0 maturity. UI, verdict and **severity labels** (ERROR → HATA,
  エラー, …) are localized in all 13 languages; message IDs are universal
  (`RSC-005`) and the message text stays in English for now. See
  [docs/validate.md](docs/validate.md).

## [cli-v1.10.1] - 2026-06-30

### Fixed
- **macOS Finder zips no longer break Markdown import.** A `.zip` made with
  Finder's "Compress" carries a `__MACOSX/` tree of AppleDouble `._name`
  sidecars; the `._chapter.md` files looked like Markdown but aren't UTF-8, so
  the import failed with `could not import this file: failed to read … ._….md`.
  These (and anything under `__MACOSX/`) are now skipped.

## [web-v1.13.1] - 2026-06-30

### Fixed
- **macOS Finder zips no longer break Markdown import.** Uploading a `.zip`
  created with Finder's "Compress" failed because its `__MACOSX/` AppleDouble
  `._name` sidecars were mistaken for chapters. They're now ignored.

## [cli-v1.10.0] - 2026-06-30

### Added
- **Markdown import now builds a whole book from a folder or `.zip`.** Point
  `epublift import` at a **directory** of Markdown — or a **`.zip`** of one — and
  every `.md` / `.markdown` file is imported and **appended in filename order**
  (so `00_…`, `01_…` chapter prefixes order correctly), instead of just one file.
  Each file is still split at its own top-level `#` headings.
- **Cover image support.** A file named `cover.png` / `cover.jpg` / `cover.webp`
  in the folder/zip becomes the EPUB **cover** (a `cover-image` manifest entry,
  an EPUB2 `<meta name="cover">` fallback, and a cover page first in the spine).
  The cover is re-encoded to WebP when that comes out smaller — the same
  size-safe rule the optimizer uses — so a large source cover doesn't bloat the
  book. See [docs/markdown-import.md](docs/markdown-import.md).

### Fixed
- **Zip import no longer drops all but one chapter.** Previously a `.zip` of
  several `.md` files imported only the shallowest single file (and ignored any
  cover); a 10-chapter book came out as one. All files are now combined.

## [web-v1.13.0] - 2026-06-30

### Added
- **Import a whole multi-chapter book (with a cover) from one `.zip`.** Dropping
  a `.zip` of Markdown now combines **every `.md` inside** into a single EPUB, in
  filename order, and uses a `cover.png` / `cover.jpg` / `cover.webp` as the book
  **cover** (re-encoded to WebP when smaller). The UI text is updated in all 13
  languages.

### Fixed
- **Zip import no longer keeps only one chapter.** A `.zip` of several Markdown
  files previously imported just one of them and ignored the cover, so a
  multi-chapter book arrived as a single short chapter. Every file is now
  imported and the cover is embedded.

## [web-v1.12.1] - 2026-06-29

### Fixed
- **Download links no longer expire too soon.** A finished file is kept in memory
  for **5 minutes** (was 2) before its one-time download link is evicted, so a
  slow **Smart Import** followed by a moment's delay before clicking no longer
  returns a 404. Results are still RAM-only and never written to disk.

### Added
- **Optional file logging for self-host debugging.** In addition to stdout, the
  service writes **WARN and above** to a rolling daily file under
  `EPUBLIFT_LOG_DIR` (default `logs/`); set `RUST_LOG` to tune verbosity (e.g.
  `RUST_LOG=epublift_web=debug`). If the log directory can't be created it falls
  back to stdout only. No API keys or user content are logged. Smart Import start/
  finish, failures, and expired-download-link lookups are now logged.

## [web-v1.12.0] - 2026-06-27

### Added
- **[EXPERIMENTAL] Smart Import — AI OCR.** A new Import option turns a **PDF**
  (including scans and photos with no text layer) into an EPUB by sending it to
  an AI OCR provider (**Mistral OCR**), whose Markdown output the offline
  Markdown engine then builds into the book. It is **config-gated and
  bring-your-own-key**: the mode stays locked until a provider key (e.g.
  `MISTRAL_API_KEY`) is set in the server's environment, and the key never
  reaches the browser — the page only asks the server *whether* one is
  configured. This is the only mode that sends your file off the machine. Shipped
  in all 13 languages. See [docs/smart-import.md](docs/smart-import.md).

## [cli-v1.9.0] - 2026-06-27

### Added
- **Markdown → EPUB import.** `epublift import book.md` turns a CommonMark
  Markdown file into a reflowable EPUB. The `import` command now routes by file
  extension — `.md` / `.markdown` take this path, `.pdf` the existing PDF path.
  Pure-Rust and fully offline (behind the new opt-in `markdown` build feature).
  It renders Markdown to well-formed XHTML, splits chapters at top-level `#`
  headings, and **embeds local images** referenced by the Markdown (resolved
  relative to the file). Headings, emphasis, lists, blockquotes, tables, code
  blocks, links and horizontal rules are supported; raw HTML is dropped to keep
  the output valid. See [docs/markdown-import.md](docs/markdown-import.md).

## [web-v1.11.0] - 2026-06-27

### Added
- **Import now accepts Markdown.** The Import mode takes a `.md` / `.markdown`
  file, or a **`.zip` of Markdown plus its images folder** — e.g. a book you ran
  through an AI OCR tool. The zip is unpacked safely and the referenced images
  are embedded into the EPUB. Fully local; nothing is stored. The UI ships in all
  13 languages.

## [web-v1.10.0] - 2026-06-26

### Added
- **Web: WebP is now selectable on EPUB 3.4** (alongside AVIF / JPEG XL), so you
  can force WebP at either target version.

### Changed
- **Web UI: one image-format selector.** Optimize (and Restore) now choose the
  image format from a single pill row — `Keep original · WebP` on 3.3,
  `Keep original · AVIF · JPEG XL · WebP` on 3.4 — replacing the standalone "Keep
  original images" checkbox and the two stacked Kobo toggles. `.kepub` output is
  driven by the same pill, and its note follows the chosen format and the target
  version (`_v3.3` / `_v3.4`).

## [cli-v1.8.1] - 2026-06-26

### Fixed
- **Kobo `.kepub` output is now named `<name>_v3.3.kepub.epub`** (was
  `<name>.kepub.epub`) — keeps the version stamp so it's easy to tell apart from
  the original, while still ending in `.kepub.epub` so Kobo treats it as a kepub.

## [web-v1.9.1] - 2026-06-26

### Fixed
- Kobo `.kepub` downloads are now named `<name>_v3.3.kepub.epub` (was
  `<name>.kepub.epub`) — shared with the CLI fix above.
- **The "WebP images in .kepub" toggle now implies Kobo `.kepub` output.**
  Enabling it on its own previously produced a plain `_v3.3.epub`, which Kobo
  shows blank; the toggle now turns on `.kepub` and drives its image format
  (off = keep originals, on = WebP), and turning `.kepub` off clears it.

## [cli-v1.8.0] - 2026-06-26

### Added
- **Kobo WebP plugin** (`kobo-webp-plugin/`) — a community-built Qt image-format
  plugin that teaches Kobo e-ink readers to decode **WebP**, which stock firmware
  can't (Nickel's Qt 5.2.1 predates WebP support — it was added upstream only in
  Qt 5.3.0). Ships a prebuilt `libqwebp.so` + `KoboRoot.tgz`, a reproducible
  from-source build recipe, and LGPL/BSD license notes. Fixes the `.kepub.epub`
  path (covers + in-book images); plain `.epub` library thumbnails are out of
  reach (Kobo's separate non-Qt path). Verified on a Forma (fw 4.38.23697).
  Reported upstream as kobolabs/epub-spec#74.
- **`--kepub-webp`** — opt back into WebP images for `--kepub` output (on
  `convert` and `restore`), for Kobo devices that have the plugin above
  installed. Without it, those images show blank, so it's off by default.
- New **"Making WebP render on Kobo"** section in `docs/device-compatibility.md`
  (root cause + what the plugin does and doesn't fix).

### Changed
- **`--kepub` no longer forces `--keep-images`.** It still keeps the original
  JPEG/PNG **by default** (stock Kobo shows WebP as blank), but that is now a
  safe, overridable default (`--kepub-webp`) rather than a hard rule.

## [web-v1.9.0] - 2026-06-26

### Added
- **"WebP images in .kepub" toggle** — opt back into WebP for Kobo `.kepub`
  output when the device has the [Kobo WebP plugin](kobo-webp-plugin/) installed.
  Off by default (stock Kobo shows WebP blank); localized in all 13 UI languages.

### Changed
- Kobo `.kepub` output keeps original images by default but no longer forces it —
  the new toggle opts into WebP.

## [cli-v1.7.2] - 2026-06-25

### Added
- **[EXPERIMENTAL] OCR for scanned PDFs** (`pdf-ocr` build feature) — `epublift
  import` now converts pure scans (PDFs with no text layer) using a 100%
  pure-Rust OCR pipeline (ocrs on the rten tensor engine), with flat-field
  illumination correction for phone-photo scans. The ~12 MB models download on
  first use and cache (override with `EPUBLIFT_OCR_MODELS`); the downloader uses
  the same pure-Rust rustls/RustCrypto client as `meta enrich` (no C). OCR is
  best-effort: ~92% word accuracy on a clean prose scan, lower on
  skewed/low-contrast/photographed pages — it gets readable reflowable text out
  of an otherwise-unreadable image PDF, not a faithful reproduction. The web
  service does **not** OCR yet (long jobs need async handling); scanned uploads
  are still reported there. See `docs/pdf-import.md`.

## [cli-v1.7.1] - 2026-06-25

### Added
- **PDF import now carries over figures** — born-digital figures are embedded in
  the EPUB (JPEG verbatim, raw images re-encoded to PNG), placed per page after
  that page's text. JPEG2000 / CCITT / JBIG2 / CMYK figures are skipped (no
  EPUB-core or pure-Rust path). Text-only books are unaffected.

## [web-v1.8.2] - 2026-06-25

### Added
- **Import PDF carries over figures** — the web Import PDF mode now embeds
  born-digital figures in the output EPUB (shared with the CLI's `import`).

## [web-v1.8.1] - 2026-06-24

### Changed
- Landing-page **hero copy** now advertises the **Import PDF** feature — the
  kicker (`Modernize · Archive · Metadata · Import PDF`) and the lede gained a
  line about turning a PDF into a reflowable EPUB. Translated across all 13 UI
  languages.

## [cli-v1.7.0] - 2026-06-24

### Added
- **[EXPERIMENTAL] PDF → EPUB import** (`epublift import`) — turns a PDF into a
  reflowable EPUB. Handles PDFs that carry a text layer: born-digital books and
  already-searchable scans (archive.org / Google Books), including modern
  **Type0/CID** fonts decoded via the font's own `/ToUnicode` CMap. **Accurate
  word spacing** from real glyph widths (`/Widths`, `/W`) — a born-digital test
  book matched the publisher's own EPUB at ~99.8% word overlap. Structure
  recovery strips running heads/footers + page numbers, de-hyphenates line
  breaks, reassembles paragraphs, and detects chapter headings → spine + ToC.
  Scanned PDFs with no text layer are detected and report that OCR is coming in a
  later release (no broken output). Pure-Rust, behind the opt-in **`pdf`** build
  feature (the pre-built binary includes it). See `docs/pdf-import.md`.
- **Reader compatibility doc** (`docs/device-compatibility.md`) — which readers
  render which image formats, with an **Our recommendation** column mapping each
  reader to the right flags. A *Verified by us* table (first-hand: Kobo Forma/Sage
  WebP blank; Apple Books WebP OK) is kept separate from a *Reported* table
  (vendor-documented support for Kindle, PocketBook, Onyx Boox, and RMSDK-based
  readers — WebP generally not listed; AVIF/JXL nowhere). Plus the durable
  "reading appliance vs Android e-ink slate" split that explains why modern
  formats lag. Linked from the README.

## [web-v1.8.0] - 2026-06-24

### Added
- **[EXPERIMENTAL] Import PDF mode** — a new **Import PDF** tab converts a PDF
  into a reflowable EPUB via the `import` pipeline: born-digital books and
  already-searchable scans (incl. modern Type0/CID fonts), with scanned-only
  PDFs detected and reported as needing OCR (coming later). Shipped in all 13 UI
  languages; the **Book language** selector is localized to the current UI
  language with `Intl.DisplayNames`. Built with the `pdf` feature. See
  `docs/pdf-import.md`.

## [web-v1.7.2] - 2026-06-22

### Changed
- Landing-page copy refreshed to reflect the **Metadata** editor — the hero kicker
  and lede now mention fixing/auto-filling metadata alongside modernize and
  archive, and the page title was updated. Translated across all 13 UI languages.

## [cli-v1.6.1] - 2026-06-22

### Added
- **Google Books provider for `meta enrich`** — `--provider google` (alongside the
  default `openlibrary`). One request returns title/authors/publisher/date/
  categories, the ISBNs, and the edition language, so the same language-aware
  policy applies with no follow-up call. Anonymous Google Books requests share a
  small daily quota (HTTP 429 when exhausted); set `GOOGLE_BOOKS_API_KEY` to use
  your own key.

### Changed
- CLI errors now print the full cause chain (`{:#}`), so the root cause is visible
  (e.g. a provider's `rate limited (HTTP 429)`).

## [web-v1.7.1] - 2026-06-22

### Added
- **Google Books** in the Metadata editor — a provider dropdown (Open Library /
  Google Books) next to the ISBN field. The lookup runs server-side over the same
  pure-Rust TLS client. Set `GOOGLE_BOOKS_API_KEY` (e.g. via a `.env` file — see
  `.env.example`) for reliable Google Books use.

### Changed
- **Localized error messages.** Enrichment failures (rate-limited, ISBN not found,
  missing ISBN, server busy) are now shown in the UI language across all 13
  locales, instead of a raw English string; unexpected errors still show the
  English detail. The edition-language-mismatch advisory is now provider-neutral.

## [cli-v1.6.0] - 2026-06-22

### Added
- **Metadata editing & enrichment (`meta` subcommand).** Read, hand-edit, or
  auto-fill a book's Dublin Core metadata; the input is never modified (edits go
  to `<name>_meta.epub`).
  - `meta show` — print the current metadata (`--json` for machine output).
  - `meta set` — edit by hand (`--title`/`--subtitle`/`--author`×N/`--language`/
    `--publisher`/`--date`/`--description`/`--subject`×N/`--series Name:pos`/`--isbn`).
  - `meta enrich --isbn` — fill missing fields from **Open Library**. It is
    **language-aware**: it resolves the book's `dc:language` (or `--lang`), matches
    by ISBN-13, and skips fields whose language differs (e.g. English work-level
    subjects/description on a non-English book) unless `--allow-foreign-meta`.
    Fills gaps by default (`--overwrite` to replace), `--dry-run` to preview,
    `--include-description` to opt the description in.
- **Pure-Rust HTTPS for `enrich`** — `rustls` with the **RustCrypto** crypto
  provider + `webpki-roots` over a small hand-rolled HTTP/1.1 client. No
  `ring`/`aws-lc`, **no C toolchain**. Behind the opt-in **`metadata`** build
  feature, so the default build stays offline and C-free; `show`/`set` need no
  network and are always available.
- The ISBN is written as a **`dc:identifier`** (`urn:isbn:…`) so Calibre / Apple
  Books recognize it as the book's ISBN.

Design & full field map: [`docs/metadata.md`](docs/metadata.md).

## [web-v1.7.0] - 2026-06-22

### Added
- **Metadata mode** in `epublift-web`: drop an `.epub` to load an editable form,
  optionally **Fetch from Open Library** by ISBN (language-aware suggestions),
  then **Save & download**. Stateless/in-memory like the other modes; the lookup
  runs server-side over the pure-Rust TLS client. Fully translated in all **13**
  UI languages. Author shown First-Last; publication date shown locale-aware while
  stored as ISO 8601; the enrich status (field names + reasons) is localized.

## [cli-v1.5.2] - 2026-06-21

### Changed
- **TTF font media-type hygiene.** A `.ttf` manifest item with a legacy/non-core
  or missing media type (e.g. `application/x-font-ttf` — which was non-core before
  EPUB 3.4 — or `application/octet-stream`) is normalized to **`font/ttf`**, the
  modern core type valid in EPUB 3.3 *and* 3.4. Applied during all modernization
  (a 3.3 conformance fix, not 3.4-only); already-core types are left untouched.

### Added (experimental)
- **EPUB 3.4 XHTML-only guard.** EPUB 3.4 removed HTML syntax (content must be
  XHTML). Since the pipeline rewrites content as text, a `--target 3.4` run now
  **detects** content documents still in HTML syntax (the reliable signal: an HTML
  void element that isn't self-closed, e.g. a bare `<br>` or `<img>`) and flags
  them in the report and progress output. It does not auto-convert HTML→XHTML.
  3.3 still allows HTML syntax, so the check is 3.4-only.
- **EPUB 3.4 outdated-features report.** The audit report now lists EPUB 3.4
  "outdated"/deprecated features found in the source — manifest content
  `fallback` attributes, the outdated `rendition:flow`/`orientation`/`spread`/
  `align-x-center` properties, the `collection` element, and deprecated reserved
  prefixes (`xsd`/`msv`/`prism`) — in an "OUTDATED / DEPRECATED FEATURES" section.
  Informational only: the content is preserved, not stripped.
- **EPUB 3.4 `pageBreakSource` modernization.** When emitting `--target 3.4`,
  derive the new `<meta property="pageBreakSource">` from a legacy
  `<meta refines="#id" property="source-of">pagebreak</meta>` (resolving the
  `refines` to its `dc:source` value). The legacy `source-of` is kept for
  backward compatibility; nothing is added for a 3.3 target or when a
  `pageBreakSource` already exists.

## [web-v1.6.2] - 2026-06-21

Inherits the cli-v1.5.2 core changes (shared `convert()` engine).

### Added (web)
- **Build version in the footer.** The page footer now shows the running
  `epublift-web` version (linking to its GitHub release) and the short commit it
  was built from (linking to the commit) — handy for bug reports, self-hosters,
  and confirming a deploy. A machine-readable `GET /version` endpoint
  (`{"version","commit"}`) backs it and doubles as a deploy/monitoring check.
  No new attack surface: the source is already public (AGPL) and the real
  defenses don't rely on hiding the version.

## [cli-v1.5.1] - 2026-06-21

### Changed (experimental)
- **Non-linear (quadratic) AVIF/JXL quality calibration.** The WebP→AVIF quality
  mapping curves up steeply at high quality; refitting as a quadratic over a finer
  grid (40 JPEG-source images / 11 books) cuts the fit error ~20× and improves the
  matched-quality photo savings (e.g. a historical-photo book −11% → −13.4%).

### Fixed (experimental)
- The downloadable `.txt` audit report is now version/format-aware for EPUB 3.4
  ("EPUB 3.4 COMPLIANCE ACTIONS" / "re-encoded to AVIF", or a mix like "AVIF/WebP"
  for content-adaptive runs) instead of always saying 3.3 / WebP.

## [web-v1.6.1] - 2026-06-21

### Changed (experimental)
- **AVIF encoder speed.** The web service now encodes AVIF at speed 6 (vs the CLI's
  speed 4) so an interactive request stays well under the 120 s timeout on
  photo-heavy books (~8 s vs ~37 s on a 5.5 MB book). The CLI keeps speed 4 for
  best size; see [`docs/design/epub-3.4-image-codec-choice.md`](docs/design/epub-3.4-image-codec-choice.md).
  Inherits the quadratic quality calibration and the version/format-aware report
  from cli-v1.5.1 (shared core).

## [cli-v1.5.0] - 2026-06-21

### Added (experimental)
- **EPUB 3.4 image codecs — AVIF & JPEG XL.** `epublift -i book.epub --target 3.4`
  re-encodes images to the formats that become core media types in EPUB 3.4. The
  default is **content-adaptive**, picked per image from the source type:
  **JPEG → AVIF, PNG → WebP** — a free content-type signal, since (measured at
  equal perceptual quality with butteraugli) AVIF wins on photographs while WebP
  wins decisively on line-art/diagrams. `--image-format avif|jxl` forces one
  format for every image, and `--image-format best` encodes every candidate per
  image and keeps the smallest (at matched quality). `restore --target 3.4`
  re-targets `.eparc` archives to 3.4 too. Pure-Rust imazen codecs (`zenavif`,
  `zenjxl`) alongside the existing `zenwebp`; the size-safe "never grow a book"
  guard applies to all formats. `--quality` is **calibrated** to the WebP scale
  across codecs (equal quality ≈ equal perceptual quality), which realizes AVIF's
  size advantage on photos. The **released binaries now ship these codecs** (built
  with the `epub34` feature); the default `cargo build` from source stays 3.3/WebP
  unless `--features epub34` is passed. EPUB 3.4 is a W3C Working Draft —
  experimental; not all reading systems render AVIF/JXL yet. See
  [`docs/epub-3.4.md`](docs/epub-3.4.md) and
  [`docs/design/epub-3.4-image-codec-choice.md`](docs/design/epub-3.4-image-codec-choice.md).

## [web-v1.6.0] - 2026-06-21

### Added (experimental)
- **EPUB 3.4 in the browser.** The Optimize tab gains a **Target version** selector
  (EPUB 3.3 / 3.4 experimental); choosing 3.4 reveals an **AVIF / JPEG XL / Keep
  original** image-format choice with an explainer note. The image powering the
  service is now built with the `epub34` feature (pulls the pure-Rust AVIF encoder,
  so the Docker image grows from ~14 MB to ~19 MB). New UI strings are localized
  across all **13 languages**.

### Fixed (web)
- The in-page result report's summary headers are now version/format-aware
  (e.g. "Modernized for EPUB 3.4" / "re-encoded to AVIF") instead of always
  saying 3.3 / WebP.

## [web-v1.5.0] - 2026-06-19

### Added (web)
- **Archive & restore in the browser (`epublift-web`).** The web UI gains a
  three-way mode switch — **Optimize** (the existing convert flow), **Archive**,
  and **Restore** — bringing the CLI's `.eparc` archival to the hosted/self-hosted
  service. *Archive* packs an uploaded `.epub` into a compact, lossless `.eparc`
  (new `POST /archive`); *Restore* turns an `.eparc` back into a working `.epub`
  (new `POST /restore`) — **content-exact by default**, or with a **Modernize**
  toggle that re-runs the optimizer (EPUB 3.3, WebP, keep-images, `.kepub`). Like
  conversion, every request is processed **in memory and deleted immediately** —
  nothing is stored or logged in any mode. New strings are localized across all
  **13 languages**, and the hero copy now reflects all three capabilities.
- **ASCII output name for Archive.** The *ASCII filenames* toggle now also applies
  in Archive mode, transliterating the downloaded `.eparc` name (e.g. `Işık` →
  `Isik`) for older devices/filesystems; the archived bytes and the manifest's
  recorded source name are unchanged.

### Fixed (web)
- **Graceful shutdown on SIGINT/SIGTERM.** The server now stops cleanly on the
  first Ctrl-C and on `docker stop` (instead of being force-killed after the
  ~10 s timeout), so a foreground `docker run` no longer leaves an orphaned
  container holding port 8080.

## [cli-v1.4.1] - 2026-06-18

### Added
- **ARM64 Linux (Raspberry Pi) prebuilt binary** — a static
  `aarch64-unknown-linux-musl` archive, so the archival mode's headline target
  (Raspberry Pi 3/4/5 and arm64 NAS/servers on a 64-bit OS) is download-and-run,
  no longer build-from-source.
- **Debian / Ubuntu / Raspberry Pi OS `.deb` packages** (amd64 + arm64), built
  with `cargo-deb` and attached to the release — install with
  `sudo apt install ./epublift_1.4.1_arm64.deb`.
- **Fedora / RHEL / openSUSE `.rpm` packages** (x86_64 + aarch64), built with
  `cargo-generate-rpm` — install with `sudo dnf install ./epublift-1.4.1-1.x86_64.rpm`.

## [cli-v1.4.0] - 2026-06-18

### Added
- **Archival mode — `archive` / `restore` (`.eparc`).** Two new CLI subcommands
  shrink a personal EPUB library to save disk and bring any book back on demand.
  `epublift archive <epub|dir>` packs each book into a compact, **lossless**
  `.eparc` archive (recurses directories, one archive per book, prints a per-book
  and library-wide size summary); `epublift restore <eparc|dir>` returns it.
  The archive is a stored ZIP holding `manifest.json` + a single solid Zstandard
  stream (`data.zst`, level 19) of the compressible entries — text **and fonts** —
  plus already-compressed media (images, WOFF/WOFF2, audio, video) stored
  **verbatim**, so an archive **never grows a book** (text-heavy books shrink
  ~30%; image-heavy ones less). Integrity is a whole-file **SHA-256** plus a
  per-entry **CRC32** in the manifest. `restore` is **content-exact by default**
  (the original book, byte-for-byte per entry); the archive acts as a *canonical
  master* you can re-target on the way out — `--target 3.3` (only 3.3 today;
  EPUB 3.4 lands when that spec ships), `--modernize`, `--keep-images` (for
  non-WebP readers like Kobo), and `--kepub` all re-run the optimizer on the
  restored book. The existing `epublift -i book.epub` optimize behavior and all
  its flags are unchanged. Pure Rust (`structured-zstd`, `crc32fast`, `sha2`,
  `serde`/`serde_json`) — no C in any artifact. Ships by default; build with
  `--no-default-features` for a convert-only binary. See
  [`docs/design/eparc-format.md`](docs/design/eparc-format.md) and the codec
  rationale in [`docs/design/eparc-codec-choice.md`](docs/design/eparc-codec-choice.md).
- **Experimental Zstandard-OCF packaging (research track, opt-in).** A new
  default-off `zstd-experimental` build feature adds `--zstd` (plus
  `--zstd-level`, `--zstd-mode per-entry|shared-dict`, and `--zstd-decode` for
  the lossless round-trip), which packs the container with ZIP compression
  **method 93 (Zstandard)** instead of Deflate and writes a
  `*_zstd-experimental.epub`. This is **deliberately non-conformant** — it will
  not open in current reading systems — and exists only to *measure* what Zstd
  would save over Deflate for EPUB packaging, to back a future W3C `epub-specs`
  discussion. Two modes: **per-entry** (each entry independent — the
  conservative floor) and **shared-dict** (a dictionary trained from the book's
  own text entries, stored as `META-INF/zstd-dict.bin` — the cross-chapter win,
  explicitly non-standard). `shared-dict` is **size-safe**: it keeps the trained
  dictionary only when the result actually beats per-entry (mirroring the
  existing "never grow a book" image principle), so it is never larger than
  per-entry — capturing the win on large multi-chapter text books (up to ~−18%
  vs per-entry observed) and falling back otherwise. Pure Rust (`structured-zstd`,
  `crc32fast`) via a
  small self-contained ZIP writer; no C in any shipped artifact. A dev-only
  `zstd-bench` binary (and `zstd-c-bench` feature) compares the pure-Rust encoder
  against reference C `libzstd` for ratio and speed, reporting per-entry and
  shared-dict separately. Default builds and the hosted web service are
  unchanged. See
  [`docs/design/zstd-ocf-experimental.md`](docs/design/zstd-ocf-experimental.md).

## [web-v1.4.0] - 2026-06-17

### Added
- **Multi-language web UI (i18n).** The browser converter is now available in
  **13 languages** — English, Spanish, Turkish, German, French, Portuguese,
  Italian, Dutch, Polish, Russian, Japanese, Korean, and Chinese (Simplified).
  The interface **auto-detects the browser language** on first visit (falling
  back to English) and remembers your choice; a language selector sits in the
  top-right corner (a 文A glyph + the current language). Implemented CSP-safely in a
  same-origin `/i18n.js` (no inline scripts); adding a language is one dictionary
  block. Technical tokens (EPUB, WebP, Kobo, code snippets) stay in English.

## [1.3.0] - 2026-06-16

### Added
- **Keep original images (`--keep-images`).** Skips the JPEG/PNG → WebP step and
  leaves images untouched, while still upgrading the structure to EPUB 3.3. This
  exists because **Kobo e-ink readers do not render WebP** despite advertising
  EPUB 3.3 support (confirmed on Forma/Sage; the same WebP files render fine in
  Apple Books) — so a book converted with WebP shows blank images on Kobo.
  Available on the CLI (`--keep-images`) and as a "Keep original images" toggle
  in the web UI. **`--kepub` implies `--keep-images`**, since its whole purpose
  is Kobo.
- **Kobo `.kepub` output (`--kepub`).** A new opt-in target injects Kobo's
  `koboSpan` markup into the content documents — unlocking accurate page turns,
  reading statistics and dictionary lookup on Kobo devices — and names the
  output `<name>.kepub.epub`. The transform mirrors the open-source `kepubify`:
  sentence-level `koboSpan` wrapping (skipping `script`/`style`/`pre`/`audio`/
  `video`/`svg`/`math`), each image in its own paragraph span, the body wrapped
  in `div#book-columns > div#book-inner`, and a `kobostylehacks` style on
  `<head>`. It composes with the normal EPUB 3 upgrades, so a `.kepub.epub` is
  still a valid EPUB. Available on the CLI (`--kepub`) and as a "Kobo (.kepub)
  output" toggle in the web UI.

## [1.2.2] - 2026-06-15

### Fixed
- **Images no longer grow during conversion.** Re-encoding an already-compressed
  image to WebP could produce a *larger* file (common for low-quality charts and
  diagrams), inflating the whole book. Three changes fix this:
  1. **Keep the smaller file** — if the WebP isn't actually smaller than the
     source, the original image is kept untouched (no rewrite, no manifest or
     reference change). The output can never grow.
  2. **Never exceed the source quality** — for JPEG sources the WebP quality is
     capped at the JPEG's estimated quality, so a q43 chart is no longer
     re-encoded at q80 (which only added bytes, not detail).
  3. **Grayscale stays grayscale** — grayscale images are encoded as WebP `L8`
     instead of being expanded to RGB, dropping empty colour channels.

  Example: a chart-heavy book that previously grew 4.23 MB → 5.01 MB now shrinks
  to 3.67 MB with no visible quality change.

### Changed
- The text report's image table now reports per-image results as **converted**
  or **kept**, with a summary count, and the section is retitled *Image
  Optimization Breakdown*.
- Refreshed dependencies to their latest compatible versions, and bumped
  `tower-http` 0.6 → 0.7 (web service). No behaviour change for epublift —
  `zenwebp` is already at the latest 0.4.4.

## [1.2.1] - 2026-06-15

### Added
- **Content-Security-Policy on `epublift-web`.** Every response now carries a
  strict CSP (`default-src 'none'`, plus `base-uri`/`form-action`/`object-src`
  `'none'` and `frame-ancestors 'none'`). The front-end script was moved out of
  the page into its own `/app.js`, so scripts run under `script-src 'self'` with
  no inline JS; `'unsafe-inline'` is granted to styles only, and fonts are
  limited to Google Fonts.
- **Documented egress-blocking opt-in in `docker-compose.yml`.** The converter
  makes no outbound connections, so `docker-compose.yml` now documents (with
  ready-to-use config) how to put it on an `internal` Docker network to cut its
  internet access entirely — the reverse proxy joins that network and reaches
  the service by name. The default still publishes a port so `docker compose up`
  works out of the box.

## [1.2.0] - 2026-06-10

### Added
- **Hosted web service (`epublift-web`).** A new pure-Rust Axum service — a Cargo
  workspace member over the `convert()` library — that converts EPUBs in the
  browser: drag-and-drop upload, quality slider, ASCII toggle, an in-page result
  report, and a downloadable `.txt` audit report. Uploads are processed in memory
  and deleted immediately; nothing is stored or logged. Ships as a hardened,
  multi-arch Docker image on GHCR (`ghcr.io/epublift/epublift-web`) with a
  `docker-compose.yml` for one-command self-hosting. Hardened with per-IP rate
  limiting, body-size/time limits, a concurrency cap, locked-down CORS, and
  security headers.

### Changed
- **Input hardening (CLI + library).** Extraction now rejects zip-bombs (caps on
  entry count and total uncompressed size, enforced against bytes actually
  written), and image decoding enforces dimension/allocation limits against
  decode-bombs. These bounds sit far above any real e-book, so normal
  conversions are unaffected.

## [1.1.0] - 2026-06-10

Completes the **Distribution & foundation** milestone. No change to conversion
behavior since 1.0.3.

### Added
- **Integration test corpus** (`tests/convert.rs`): end-to-end tests that build
  legacy EPUB 2 fixtures and run them through the `convert()` API, asserting on
  the returned `Report` and the produced EPUB (image conversion, reference
  rewrites, `nav.xhtml` generation, OPF upgrade, DOCTYPE modernization, hybrid
  `toc.ncx` retention, and output naming).

### Notes
- This minor release rolls up the foundation work shipped across 1.0.1–1.0.3:
  cross-platform release binaries, the CI pipeline, and the extraction of the
  conversion pipeline into a public library. The library API added in 1.0.3
  (`convert`, `Options`, `Report`, `EpubVersion`) is the stable base for the
  planned desktop GUI.

## [1.0.3] - 2026-06-10

Foundation release. The conversion pipeline is now a reusable library; the CLI
is a thin front-end over it. CLI behavior is unchanged apart from one minor
output note below.

### Added
- **Public library API.** The crate now exposes `convert(input, &Options,
  progress) -> Report`, along with `Options`, `Report`, and an `EpubVersion`
  enum (with `LATEST` and a version tag that drives the `_v3.3` output name).
  This is the foundation for the planned desktop GUI and for richer end-to-end
  tests, and it lets other Rust programs embed ePubLift directly.

### Changed
- Extracted the pipeline from `main.rs` into `src/lib.rs`; the CLI now just
  builds `Options`, calls `convert`, and renders the returned `Report`. No
  change to the conversion result.
- The core library no longer writes to the console directly — progress and
  warnings are delivered through a caller-supplied callback. As a result, the
  few non-fatal warnings that previously went to **stderr** now render on the
  CLI's **stdout** alongside the rest of the progress output.

## [1.0.2] - 2026-06-10

Internal / tooling release. **No functional or user-facing changes** — the
binaries are functionally identical to 1.0.1.

### Added
- **Continuous integration.** A GitHub Actions CI workflow now runs
  `cargo fmt --check`, `cargo clippy -D warnings`, and the test suite on every
  pull request and push to `main`, complementing the tag-triggered release
  workflow.

### Changed
- Applied `rustfmt` and resolved all `clippy` lints across the codebase
  (collapsible let-chains, `is_multiple_of`, single-line `if`/`else`). Purely
  cosmetic; no behavior change, and the existing unit tests still pass.

## [1.0.1] - 2026-06-10

Distribution and documentation release. **No functional code changes** — the
binary is built from the same source as 1.0.0.

### Added
- **Cross-platform pre-built binaries.** A GitHub Actions release workflow now
  builds and publishes binaries on tag push for Linux (x86_64, static musl),
  Windows (x86_64), and macOS (Apple Silicon + Intel), each as an archive with a
  SHA256 checksum. Previously only a locally built macOS arm64 binary existed.
- **README install instructions** for downloading a pre-built binary, plus a
  first-run note covering the macOS Gatekeeper and Windows SmartScreen prompts
  that appear for the unsigned binaries.

### Notes
- The macOS and Windows binaries are **not yet code-signed or notarized**; see the
  README for the one-time steps to allow them. The Linux binary runs without any
  such prompt.

## [1.0.0] - 2026-06-09

First stable release. epublift upgrades EPUB files to **EPUB 3.3** while staying
backward-compatible with older EPUB 2 readers, and converts raster images to WebP
to shrink file size.

### Added
- **EPUB 3.3 modernization**: generates an EPUB 3.3 `nav.xhtml` navigation
  document while retaining the legacy `toc.ncx` and OPF guide pointers, producing
  a hybrid file that opens on both vintage EPUB 2 and modern EPUB 3.3 readers.
- **WebP image conversion**: JPEG/PNG manifest images are re-encoded to WebP at a
  configurable quality (`-q`, 1–100, default 80), with manifest media types and
  all document references rewritten to match.
- **Version-stamped output names**: optimized files are saved as
  `<input_name>_v3.3.epub` so the target EPUB spec version is visible at a glance
  (helps distinguish from future v3.4 output that older readers may not open).
- **`--ascii` flag**: optionally transliterates auto-generated output/report
  names to ASCII (e.g. `Işık Doğudan Yükselir` → `Isik_Dogudan_Yukselir`) for
  shell- and FAT32-friendly filenames. Off by default; original Unicode names are
  preserved otherwise.
- **Audit report**: per-image and total size savings are written to a report file
  (`-r`, default `<input_name>_report.txt`).
- **`gen-sample` companion binary**: builds a legacy EPUB 2.0 file with test
  images and outdated structures for safe end-to-end evaluation.

### Changed
- WebP encoding now uses the pure-Rust [`zenwebp`](https://crates.io/crates/zenwebp)
  crate instead of the C `libwebp` bindings, making epublift a **fully pure-Rust
  build** with no C compiler or system libraries required.

### Notes
- Built and tested with Rust 1.94+ (MSRV).
- Pure-Rust dependency stack: `zenwebp` (WebP), `zip`/`zlib-rs` (packaging),
  `quick-xml` + `roxmltree` (OPF/NCX), `image` (JPEG/PNG decode), `any_ascii`
  (transliteration).

[1.2.0]: https://github.com/ePubLift/epublift/releases/tag/v1.2.0
[1.1.0]: https://github.com/ePubLift/epublift/releases/tag/v1.1.0
[1.0.3]: https://github.com/ePubLift/epublift/releases/tag/v1.0.3
[1.0.2]: https://github.com/ePubLift/epublift/releases/tag/v1.0.2
[1.0.1]: https://github.com/ePubLift/epublift/releases/tag/v1.0.1
[1.0.0]: https://github.com/ePubLift/epublift/releases/tag/v1.0.0
