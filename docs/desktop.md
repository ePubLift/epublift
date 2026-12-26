# Desktop app guide — ePubLift for macOS, Windows and Linux

The desktop app does what the command line and the web app do, on your own
computer and offline: your books are never uploaded. It is a test build (0.x):
it works on real books, and it is the version to report problems with.

For the command line, see the [Usage guide](usage.md); for the web app, the
[Web service guide](web-service.md).

## Install

Download the file for your computer from the
[releases page](https://github.com/ePubLift/epublift/releases) (the `gui-v`
releases; test builds are marked *Pre-release*):

| Computer | File |
|---|---|
| macOS 11 or later (Apple Silicon and Intel) | `ePubLift-<version>-macos.dmg` (or the same app as `ePubLift-<version>-macos-universal.zip`) |
| Windows 10 or 11 (64-bit) | `ePubLift-<version>-windows-x64.zip` |
| Linux on x86-64 (X11 or Wayland) | `ePubLift-<version>-linux-x64.tar.gz` |
| Linux on ARM64 (X11 or Wayland) | `ePubLift-<version>-linux-arm64.tar.gz` |

The app is not signed with an Apple or Microsoft certificate, so the system
asks once before the first start:

- **macOS**: open the `.dmg` and drag `ePubLift` onto **Applications** (or
  unzip the `.zip` and move `ePubLift.app` there). Right-click it and choose
  **Open**. On macOS 15 and later, open it once, then choose **Open Anyway** in
  **System Settings › Privacy & Security**. Keep it in Applications: started
  from Downloads, macOS runs a read-only copy that cannot update itself.
- **Windows**: unzip and start `ePubLift.exe`. If SmartScreen says "Windows
  protected your PC", choose **More info › Run anyway**.
- **Linux**: unpack and start `epublift-gui`. It needs a desktop session (X11
  or Wayland) and a GPU driver with Vulkan or OpenGL, as any recent desktop
  has. To have it in the applications menu with its icon, run
  `./add-to-menu.sh` in the unpacked folder (your user only, no root; run it
  again after moving the folder, `--remove` takes it out).

Each file has a `.sha256` beside it (`shasum -a 256 -c <file>.sha256` on
macOS, `sha256sum -c` on Linux) and a
`.sig`, the signature the app's update check verifies (see [Updates](#updates)).

## Your books are safe

- Nothing leaves the computer except the two things under
  [Privacy](#privacy).
- A book is never changed in place unless you ask for it: every mode writes a
  new file beside the book (or into the folder set in **Settings › Output**).
  Metadata, Repair and Optimize each have a **Settings** choice to write over
  the original instead; it is off until you turn it on.
- The app deletes a book only when you ask, and then into the system's Trash
  (Recycle Bin on Windows), from where **Undo** or the system puts it back.
- Repair, Optimize, eReader and Archive show the result first and write it only
  when you press **Save**. Metadata and Optimize refuse a result with more
  errors than the book.

## The modes

The menu follows the order a book usually goes through: keep it in the
Library (or check it alone in Validate), fill its metadata, repair it, then
optimize it.

| Mode | What it does | What it writes |
|---|---|---|
| **Library** | Your folder of books, checked against the EPUB specification (the [epubveri](https://github.com/veripublica/epubveri) validator) on all cores but two. Remembers the folder and checks only what changed, by itself, when the app opens or comes back to the front; **Check all** checks every book again. Each book shows its author, language, format (EPUB or KEPUB, with the EPUB version; a KEPUB is a Kobo book, `.kepub.epub`), next step (Metadata, then Repair; a key that opens the book there; **Manual fix** for a book whose problems have no automatic fix, found in the background after the check) and what the app has done to it (**Done**: repaired, optimized, edited). The counters filter the table: **Ready**, **Problems** (every book with errors or warnings), **Metadata** (fill its gaps first) and **Repair**, whose two lines count up after the check: **Auto** (Repair has a fix) and **Manual** (only a person can decide). The detail below the table names the selected book's file, which tells two copies apart. **Move to Trash** (a row's menu, or ⌘⌫ on macOS and Delete elsewhere) moves a book to the system's Trash; the status line offers **Undo** for a minute (or ⌘Z on macOS, Ctrl+Z elsewhere), and the next book is selected. **Repair all**: with the Repair counter's Auto line chosen, the status line offers to repair the books shown, in place: **Safe fixes** applies only the fixes that need no decision, **All fixes** also takes the repairer's own choice where one is needed (as `epublift repair -y`). A book is written over only when a fix applied and no error was added; its original goes to the hidden `.epublift-backup/<date_time>/` folder inside the library (same path as in the library), and **Undo** (or ⌘Z) puts every original back. **Organize by author** moves each book into a folder named after its first author (`Jane Austen/`, or `Austen, Jane/`): it shows every move first, then moves; spellings of one author share a folder ("J.R.R. Tolkien" and "Tolkien, J. R. R."), books without an author stay, a taken name gets "-2", and a KOReader `.sdr` folder moves with its book. **Undo** (or ⌘Z) moves them back. **Several books at once**: the tick left of each row adds it to the selection or takes it away (with Shift, every row from the last one), and the tick over the table selects every row shown, or none once they all are; ⌘-click (Ctrl-click elsewhere) and Shift-click on a row do the same, ⌘A (Ctrl+A) selects every row shown, Escape clears it, and the status line counts the selected books. A plain click on a row shows that book below and leaves the selection as it is. **Rename** and **Edit metadata** take the selected books, even one, or every book shown when none is selected; the key's tooltip says how many (in a narrow window these keys and Organize by author are in the **⋯** key's menu), and the preview's line then opens with "No selection: all N books shown". **Rename** names each book from its metadata, Title - Author or Author - Title, with Settings › Output's ISBN and ASCII choices; a book stays in its folder, keeps `.kepub.epub`, a taken name gets "-2", a book without a title keeps its name, and a KOReader `.sdr` folder follows its book. **Edit metadata** sets author, sort name, series, number in series (1, 2, 3 … in the table's order, from a number you choose), publisher, language, subjects (add, remove or replace), translators, editors and illustrators alike in every book; each field is Keep, Set to or Clear. Title, ISBN, date, description and cover stay one book at a time, in Metadata. **Preview** lists every value that changes, book by book; **Rename files too** adds the new names. Each book is written over only when its result has no more errors than before, its original goes to `.epublift-backup/<date_time>/` as in Repair all, and **Undo** (or ⌘Z) puts back the names and the originals; a book changed since is left alone. Otherwise the books stay where they are. | Repair all and Edit metadata: the books, over themselves (originals in `.epublift-backup/`); Organize and Rename: the books, moved or renamed |
| **Validate** | Checks one book on its own and keeps nothing: drop it or **Open book…**; a new book replaces it. Shows its EPUB version, errors, warnings and missing metadata, and its full report, which saves as JSON or text. **Copy to library** copies the book into the Library's folder (the original stays where it is). Several files or a folder dropped here: **Open in Library** or **Check the first**. | a copy in the library folder (when asked); reports when you save one |
| **Metadata** | Shows and edits title, subtitle (EPUB 3), authors, translators, editors, illustrators, series, language, date, ISBN, identifier, publisher, subjects, description and cover. Emptying a field (its **×**, or deleting the text) takes it out of the book; the line beside **Save** names what will go (title and language must stay). **‹ ›** step through the books as the Library's table shows them. **Fill gaps** looks up missing fields by the book's ISBN on Open Library (Google Books follows once it is tested here). | `<name>_meta.epub` |
| **Repair** | Lists what the [epubsana](https://github.com/veripublica/epubsana) repairer can fix, then fixes it. Says when nothing is left to fix. | `<name>_repaired.epub` |
| **Optimize** | Converts to EPUB 3.3 (or 3.4), packs it smaller and can convert images (WebP; JPEG XL or AVIF for 3.4; for 3.3, JPEG turns WebP, AVIF and JPEG XL images back into JPEG, or PNG when lossless or transparent, for readers that show none of them). Settings › Optimize › **Fonts** › *Cut to the book* cuts each embedded font to the characters the book uses, as [`--subset-fonts`](usage.md#fonts-cut-with---subset-fonts) (off by default). Settings › Optimize › **Compression** (when images are converted to WebP, AVIF or JPEG XL): *Balanced* (the default) or *Smallest*, which gives smaller files at a much longer encode (AVIF about seven times as long; minutes for a book with many pictures) without lowering the quality, as `--image-compression smaller`. While Optimize runs, the status line counts the images done, and **Stop** ends it at once without writing anything. A valid book only, or one whose errors Repair cannot fix as long as none gets worse. | `<name>_v3.3.epub` |
| **eReader** | Optimize for a Kobo: a `.kepub.epub` that Kobo's own reader shows with page numbers and statistics. Settings › eReader › **Book styles**: *Kept working* (the default) adds CSS so the book's own rules keep their effect inside Kobo's wrapper; *As kepubify* leaves the CSS as kepubify does. Keeps images as they are unless you pick WebP (Kobo shows WebP only with a plugin) or JPEG, which turns WebP, AVIF and JPEG XL images back into JPEG (PNG when lossless or transparent), so a stock Kobo shows them. | `<name>_v3.3.kepub.epub` |
| **Archive** | Packs one book into a compact `.eparc`, or a `.eparc` back into its book. An archive is offered only after it has been restored again and every file in the book came back byte for byte. | `<name>.eparc` / `<name>.epub` |

A name that is taken gets `-2`, `-3` …; nothing is written over another file.

`<name>` is the book's file name, or its title and author: **Settings › Output ›
File name** offers *Title - Author* and *Author - Title*, with the ISBN at the
end if you like. With several authors the first one is used; a book without a
title keeps its file name; characters a system refuses (`: / ?` …) are taken
out and long names shortened. **ASCII names** writes plain letters (`Işık` →
`Isik`) for readers that need them. A book
written over (**On save › Overwrite original**) is renamed too, without an
ending, so there is one file; in Metadata, **Save** does that even when no field
changed. Archives keep the book's name.

**Settings** holds the theme (light, dark, rose gold, gold, or the system's),
text size, language (20 languages), updates, cores (how many books the
Library checks at once, and how many images Optimize and eReader convert at
once; all but two by default), where output goes, how new
books are named, and each mode's choices. **About** shows the version, the
engines it runs on and the licenses. **Report a problem** writes a report for us
([Reporting a problem](#reporting-a-problem)).

## Updates

The app tells you in the title bar when a newer version is out: **What's new**
shows the release notes, **Later** hides the notice until the next check,
**Skip this version** until a newer one.

- **Update and restart** downloads the new version, checks its signature,
  puts it in place of the app and starts it again, on macOS, Windows and
  Linux. Keep the app in a folder that is yours to write to (Applications on
  macOS; on Windows and Linux, the folder you unpacked it into).
- **Download** is offered instead when the app cannot replace itself: on
  macOS it runs from Downloads, or its folder is not yours to write (on
  Windows, `C:\Program Files` is not). It saves the file for your computer
  to Downloads and shows it there; quit the app and replace it with the new
  one. When an update could not replace the app, the file goes there too and
  the notice says why.

- **Settings › Updates › Check**: at launch, daily (the default), weekly or
  never. **Check now** checks at once and shows a skipped version again.
- **Channel**: *Stable* offers releases only; *Beta* offers test builds too;
  *By this version* (the default) follows Beta in a test build and Stable in a
  release. A tester needs to set nothing.
- Nothing is installed or saved unless its signature holds against the key
  built into the app; a file that does not verify is thrown away. The app is
  signed for macOS by ePubLift only (no Apple Developer ID yet), so macOS may
  ask again for access it gave the old version.

## Privacy

The full text is in [Privacy](privacy.md); in short:

ePubLift works on this computer. Only two things go online:

- the update check reads the release list on github.com (GitHub sees the
  request's IP address; nothing about you or your books is sent), and
  downloads a new version when you ask;
- Metadata's **Fill gaps** sends a book's ISBN to Open Library when you
  press it.

**Report a problem** sends nothing by itself: it opens a GitHub page in your
browser, or copies the text, when you press its keys.

## Where its files are

Settings are kept in `settings.toml`, and the Library's remembered folders
(results and what was done to each book) in `library/` beside it; after a
crash, `crash.txt` waits there until the next launch offers it to Report a
problem (it is deleted either way):

| System | Folder |
|---|---|
| macOS | `~/Library/Application Support/ePubLift/` |
| Windows | `%APPDATA%\ePubLift\` |
| Linux | `$XDG_CONFIG_HOME/epublift/` (usually `~/.config/epublift/`) |

Deleting the folder resets the app. Results waiting for **Save** live in the
system's temporary folder and are deleted when the app quits.

## Not there yet

- **Create EPUB** (PDF and Markdown import) is in the command line and the
  web app; it returns to the desktop when PDF import is good enough.
- eReader has Kobo only; other readers follow once their support is known.
- Repair, Optimize, eReader and Archive take one book at a time.

## Reporting a problem

**Settings › Report a problem** opens a page with a box for your note and,
below it, the whole text that will go with it. You see every word before it
leaves, and nothing leaves until you press a key:

- **Open on GitHub** opens a new issue on
  [github.com/ePubLift/epublift](https://github.com/ePubLift/epublift/issues)
  in your browser, filled in; you send it there (a GitHub account is needed,
  and the issue is public). A very long report is shortened to fit; **Copy**
  always has all of it.
- **Copy** puts the text on the clipboard, for the
  [MobileRead thread](https://www.mobileread.com/forums/showthread.php?t=376607)
  or an email.

What the text holds:

- the app's version, your system (for example macOS 15.2, Windows 11, Ubuntu
  24.04) and processor type, and the app's language;
- the mode you were in, and the settings that shape a result (EPUB version,
  image format and quality, fonts, where results are saved, Kobo images and book styles,
  cores, profile, update channel);
- the book open in that mode, by its shape only: its size, EPUB version, how
  many files of each type it holds, and its findings by code (`OPF-014 ×3`).
  Never its text, title or author; its file name only if you tick **Include
  the book's file name**;
- the errors the app showed since it started (the last ten, kept in memory
  only), with folder names taken out: the book becomes `[book]`, your
  library `[library]`, your home folder `~`, and any other path its last
  part.

If the app closes unexpectedly, the crash details are written to `crash.txt`
(see [Where its files are](#where-its-files-are)); at the next launch the app
opens Report a problem with them, and deletes the file whether you send it
or not.

Attach the book itself only if it is yours to share.
