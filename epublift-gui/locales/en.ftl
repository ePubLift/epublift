# ePubLift desktop — English (source language).
# Every other file has exactly these message ids (a test checks it).
# Technical tokens (EPUB, ISBN, OCR, API, Open Library, Google Books) stay as they are.

app-title = ePubLift

## Modes (same words as the web app)
mode-validate = Validate
mode-library = Library
mode-repair = Repair
mode-metadata = Metadata
mode-optimize = Optimize
mode-ereader = eReader
mode-archive = Archive
mode-restore = Restore
mode-import = Create EPUB
nav-modes = Modes
nav-settings = Settings
coming-soon = Coming in a later version

## Validate
choose-folder = Choose folder…
validate = Validate
stop = Stop
no-folder = No folder
lib-hint = { $n ->
    [one] · { $n } book · drop a folder here
   *[other] · { $n } books · drop a folder here
}
check-all = Check all
lib-start = Choose your books folder
lib-start-hint = Your library is a folder of EPUB books. ePubLift remembers them and checks again only what changes. The books stay where they are.
tile-ready = Ready
tile-problems = Problems
tile-repair = Repair
repair-auto = Auto
repair-manual = Manual
repair-auto-tip = Repair can fix something in these books.
next-by-hand = Manual fix
by-hand-tip = No automatic fix: a person has to decide. All findings lists what is wrong.
col-author = Author
col-lang = Lang
col-next = Next step
col-done = Done
done-repaired = Repaired
done-optimized = Optimized
done-metadata = Edited
tile-books = Books
tile-warnings = Warnings
tile-errors = Errors
progress-ready = Ready
progress-checking = Checking { $done } of { $total }
progress-done = { $total ->
    [one] Done · { $total } book in { $secs } s
   *[other] Done · { $total } books in { $secs } s
}
col-title = Title
col-format = Format
col-size = Size
status-valid = Valid
status-warnings = Warnings
status-errors = Errors
status-unreadable = Unreadable
status-checking = Checking
status-not-checked = Not checked
sev-fatal = FATAL
sev-error = ERROR
sev-warning = WARNING
detail-counts = · { $errors ->
    [one] { $errors } error
   *[other] { $errors } errors
}, { $warnings ->
    [one] { $warnings } warning
   *[other] { $warnings } warnings
} · { $ms } ms
detail-none = No findings.
detail-empty = Select a book to see its findings.
open-in-repair = Open in Repair
size-mb = { $mb } MB
val-empty = Open a book, or drop one here
val-hint = · drop another book to check it instead
val-start-hint = Validate checks one book and keeps nothing. To keep books and see their problems any time, put them in your library.
val-many = { $n ->
    [one] { $n } item dropped: Validate checks one book at a time.
   *[other] { $n } items dropped: Validate checks one book at a time.
}
val-next = Next step: { $mode }
open-in-library = Open in Library
check-first = Check the first
tile-epub = EPUB
tile-missing = Missing metadata
copy-to-library = Copy to library
in-library = In library
choose-library = Choose library folder…
copied-to-library = Copied to the library as { $file }
library-note = Books in your library are checked again whenever they change.

## Metadata
open-book = Open book…
prev-book = Previous book
next-book = Next book
step-unsaved = Changes not saved yet: Save or Revert first
meta-empty = Open a book, or select one in the Library
meta-drop = Drop an EPUB here
meta-pick-validate = Choose in Library
meta-start-hint = Or, in the Library, right-click a book and choose Open in Metadata. Switching to Metadata opens the book selected there.
meta-file = · EPUB { $version } · { $mb } MB
no-cover = No cover
replace-cover = Replace cover…
f-title = Title
f-subtitle = Subtitle
subtitle-epub3 = EPUB 3 only
f-author = Author
f-translator = Translator
f-editor = Editor
f-illustrator = Illustrator
f-sort-as = Sort as
f-language = Language
blang-none = Not set
blang-use = Use “{ $tag }”
f-published = Published
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = January February March April May June July August September October November December
cal-months-day = { cal-months }
cal-weekdays = Mo Tu We Th Fr Sa Su
date-day = { $d } { $month } { $y }
date-month = { $month } { $y }
date-none = Not set
date-year = Year only
date-month-only = Month only
date-clear = Clear
f-publisher = Publisher
f-series = Series
f-isbn = ISBN
f-identifier = Identifier
f-subjects = Subjects
f-description = Description
desc-rich-note = Shown as plain text: italic, bold and links are removed if you edit it
fill-gaps = Fill gaps from Open Library
fill-gaps-google = Fill gaps from Google Books
enrich-busy = Looking up ISBN { $isbn }…
enrich-no-isbn = Enter a valid ISBN first: the lookup goes by ISBN
enrich-isbn-digit = The ISBN's last digit does not match the others: with these digits it should end in { $digit }
enrich-off = Open Library and Google Books are both off in Settings
enrich-done = Filled from { $provider }: { $fields }. Check them, then Save.
enrich-nothing = { $provider }: nothing for the empty fields
enrich-lang = some fields left out: the edition found is in another language
enrich-failed = Lookup failed: { $reason }
missing = { $n ->
    [one] { $n } field missing
   *[other] { $n } fields missing
}
revert = Revert
save = Save

## Settings
settings = Settings
restore-defaults = Restore defaults
apply-at-once = Changes apply at once
sec-appearance = Appearance
s-theme = Theme
theme-system = System
theme-light = Light
theme-dark = Dark
theme-rosegold = Rose
theme-gold = Gold
s-text-size = Text size
size-small = Small
size-normal = Normal
size-large = Large
s-language = Language
lang-system = System ({ $name })
sec-updates = Updates
s-check = Check
upd-launch = At launch
upd-daily = Daily
upd-weekly = Weekly
upd-never = Never
upd-note = Reads the release list on github.com; sends nothing about you or your books. A newer version is installed only when you ask, and only once its signature holds: Update and restart puts it in place of the app; where the app’s folder cannot be written to, Download saves it to Downloads. By this version: a test build follows Beta, a release follows Stable.
upd-store = This app came from the Microsoft Store, and the Store installs its updates. ePubLift does not look for them itself.
s-channel = Channel
upd-ch-build = By this version
upd-ch-stable = Stable
upd-ch-beta = Beta
upd-check-now = Check now
upd-checking = Checking…
upd-newest = { $version } is the newest version.
upd-failed = Could not check: { $reason }
upd-available = ePubLift { $version } is out
upd-beta = beta
upd-notes = What’s new
upd-download = Download
upd-install = Update and restart
upd-installing = Updating…
upd-install-failed = Could not replace the app ({ $reason }); saved to Downloads: { $file }
upd-restart = ePubLift was updated. Quit it and open it again.
upd-move-app = Move ePubLift to Applications to update it in place.
upd-page = Release page
upd-later = Later
upd-skip = Skip this version
upd-close = Close
upd-downloading = Downloading…
upd-downloaded = Downloaded: { $file }
upd-dl-failed = Could not download: { $reason }
upd-bad-sig = The download’s signature does not hold; it was not saved.
upd-no-file = This version has no signed file for this computer yet; the release page has it.
upd-replace = Quit ePubLift and replace it with the new one.
upd-no-notes = This release has no notes.
sec-processing = Processing
s-cores = Cores
cores-note = Batch work uses all cores but two by default.
sec-output = Output
s-save-to = Save to
save-next = Next to the book
save-folder = This folder
s-folder = Folder
s-file-name = File name
name-keep = As the file
name-title-author = Title - Author
name-author-title = Author - Title
name-isbn = At the end of the name
s-ascii = ASCII names
name-example = Example: { $file }
choose = Choose…
s-target = Target
s-image-format = Image format
s-quality = Image quality
s-compression = Compression
comp-balanced = Balanced
comp-smallest = Smallest (slow)
comp-smallest-note = The smallest files, at a much longer encode: for AVIF about seven times as long, minutes for a book with many pictures. The image quality stays the same. Optimize shows how far it is, and Stop ends it without writing anything.
s-fonts = Fonts
fonts-cut = Cut to the book
fonts-cut-note = Each embedded font keeps only the characters the book uses. A font that would draw the book differently, or whose licence forbids it, stays as it is. Some font licences forbid changing the font.
img-keep = Keep as they are
opt-34-note = EPUB 3.4 is a draft: experimental, and not every reader supports it yet.
sec-metadata = Metadata
s-on-save = On save
msave-keep = Keep original
msave-over = Overwrite original
s-open-library = Open Library
s-google-books = Google Books
look-up = Look up missing fields
s-api-key = API key
api-key-hint = Optional, for more requests
sec-ocr = Text recognition (OCR)
s-models = Models
models-ready = Downloaded · { $mb } MB
delete-models = Delete models

## Save
save-done = Saved as { $file }
save-updated = Updated { $file }
save-over-note = Save writes over the original
save-over-name = Save writes over the original and names it { $file }
save-renamed = Renamed: { $file }
save-nothing = Nothing to save: no field has changed
save-required = { $field } cannot be empty: EPUB requires it
save-removes = Save removes from the book: { $fields }
save-bad-isbn = Not saved: the ISBN is not valid
save-isbn-digit = Not saved: the ISBN's last digit does not match the others; with these digits it should end in { $digit }
save-isbn-uid = Not saved: the ISBN is also the book’s identifier. Choose another Identifier and save, then clear the ISBN.
save-bad-series = Not saved: the series number must be a number (4, 2.5, 1-6) and needs a series name
save-bad-cover = Not saved: the cover must be a JPEG or PNG up to 10 MB
save-worse = Not saved: the result had more errors than the book
save-failed = Not saved: { $reason }
cover-new = New cover: { $file } · { $kb } KB
folder-none = No folder chosen

## Report
all-findings = All findings ({ $n })
save-report = Save report…
filter-all = All
filter-errors = Errors
filter-warnings = Warnings
report-saved = Report saved as { $file }
more-kinds = { $n ->
    [one] + { $n } more kind
   *[other] + { $n } more kinds
}

## Table
search-hint = Search
search-clear = Clear the search
shown = { $shown } of { $total } shown

## Book actions
reveal-finder = Show in Finder
reveal-folder = Show in folder
revalidate = Validate again
move-to-trash = Move to Trash
move-to-bin = Move to Recycle Bin
trashed = { $file } moved to the Trash
binned = { $file } moved to the Recycle Bin
undo = Undo
trash-failed = Not moved: { $reason }
put-back-failed = Not put back: { $reason }
open-in-metadata = Open in Metadata

## Validation profile
sec-validation = Validation
s-profile = Profile
profile-none = Standard
profile-dict = Dictionary
profile-edupub = EDUPUB
profile-idx = Index
profile-preview = Preview
profile-note = Checks books written to an EPUB extension specification as well. Most books need Standard.
profile-on = Profile: { $name }

## Next step
go-repair = Continue in Repair
missing-fields = Missing: { $fields }

## Unique identifier
uid-none = None
uid-new-isbn = Make a new one from the ISBN
uid-new-short = New:
uid-new-random = Make a new random one (on save)

## Library
summary-checked = { $n ->
    [one] Checked { $new } new and { $changed } changed book
   *[other] Checked { $new } new and { $changed } changed books
}
summary-moved = { $n } moved
summary-gone = { $n } no longer here
up-to-date = { $total ->
    [one] Up to date · { $total } book
   *[other] Up to date · { $total } books
}
rules-changed = Rules changed (epubveri { $version }): check all { $n } books again? About { $secs } s
recheck-all = Check again
later = Later

## Repair (texts shared with the web page)
rep-working = Working…
rep-h-nothing = Nothing to fix automatically
rep-h-nothing-valid = Nothing to repair
rep-nothing = This book has problems, but none has a fix that is certain to be right — they need a person to decide. Run Validate to see them.
rep-nothing-valid = This EPUB already passes validation. ✓
rep-plan = Fixes available: { $n } — safe: { $s }, your call: { $d }.
rep-select-all = Select all
rep-select-safe = Safe only
rep-apply = Apply selected fixes ({ $n })
rep-tier-safe = Safe
rep-tier-decide = Your call
rep-out-applied = Fixed
rep-out-skipped = Skipped
rep-out-reverted = Undone
rep-reverted-for = Undone automatically: it added a { $f } finding.
rep-none-applied = No fix was applied, so the book is unchanged.
rep-valid = The repaired book passes validation.
rep-revealed = Findings that were always in the book appeared: { $n }. A fix let the validator check part of it for the first time.
rep-again = Find more fixes →
tile-fatal = Fatal
rep-planning = Looking for fixes…
rep-not-valid = Some problems remain that need a person to decide: Validate lists them.
rep-start-hint = Or, in the Library, select a book with errors and switch to Repair.

## Optimize
open-in-optimize = Open in Optimize
open-in-ereader = Open in eReader
go-optimize = Continue in Optimize
go-metadata = Continue in Metadata
tile-size = Size
tile-size-after = After
tile-change = Change
opt-blocked-h = Not optimized yet
opt-blocked-repair = This book has { $n } errors. A book with errors is not optimized: converting it can make it worse. Repair it first.
opt-blocked-meta = This book has { $n } errors and its core metadata is incomplete. Complete the metadata first, then repair it: a book with errors is not optimized, as converting it can make it worse.
opt-copy-note = Nothing is written until you save; then as a new file, the original kept.
opt-over-note = Nothing is written until you save; then over the original.
opt-warnings = It has { $n } warnings: they do not stop optimizing.
opt-missing = Missing metadata: { $fields }. Optimize cannot add it; Metadata can.
opt-settings = Change in Settings
opt-checking = Checking the book…
opt-working = Optimizing…
opt-images = { $n } of { $total } images converted
opt-stop = Stop
opt-stopped = Stopped. Nothing was written.
opt-images-progress = images { $n } of { $total }
opt-warnings-after = { $n } warnings remain
opt-worse = Not saved: the optimized book would have had { $n } errors.
opt-start-hint = Or, in the Library, select a valid book and choose Optimize.
why-h = Why the size changed
why-images = Images: { $n } of { $total } converted
why-images-kept = Images, kept as they are and packed again
why-added = Files EPUB 3 requires: { $files }
why-removed = Files no longer needed: { $files }
why-changed = Text, style and package files brought up to EPUB 3
why-changed-kobo = Text files with Kobo’s page and statistics markup, brought up to EPUB 3
why-packaging = Unchanged files, compressed again
save-copy = Save as a copy
cancel = Cancel
preview-ready = Not saved yet: save it or cancel
opt-nothing-h = This book is already optimized
opt-nothing = With the current settings nothing in it would change, so there is nothing to save.

## About
about = About
about-back = Back
rp-title = Report a problem
rp-intro = Tell us what you were doing and what went wrong. Below it is everything that goes with your note: the app version, your system, the settings that shape a result, the shape of the open book (never its text), and the errors shown since the app started. Nothing leaves your computer until you open it on GitHub or copy it.
rp-crash = ePubLift closed unexpectedly last time. Reporting it helps us fix it; the crash details are below.
rp-note = Your note
rp-note-hint = What did you do, and what happened?
rp-with-name = Include the book's file name
rp-sent = What is sent
rp-github = Open on GitHub
rp-copy = Copy
rp-copied = Copied. Paste it on MobileRead or in an email.
rp-public = A report on GitHub is public.
about-desktop = Desktop
about-what = An EPUB toolbox for readers and publishers, written in Rust: validate, complete the metadata, repair and optimize your books.
about-license = ePubLift is free software: you can redistribute it and/or modify it under the terms of the GNU Affero General Public License, version 3 or (at your option) any later version. It comes with ABSOLUTELY NO WARRANTY.
about-license-text = License text
about-third-party = Third-party licenses
about-third-party-n = Third-party licenses ({ $n })
about-source = Source code
about-privacy-h = Privacy
about-privacy = ePubLift works on this computer; your books are never uploaded. Only two things go online: the update check asks github.com whether a newer version exists; Fill gaps sends a book’s ISBN to Open Library or Google Books when you ask. Neither sends your books.
about-privacy-store = ePubLift works on this computer; your books are never uploaded. Only one thing goes online: Fill gaps sends a book’s ISBN to Open Library or Google Books when you ask. It does not send your books. The Microsoft Store updates the app.
about-support-h = Support ePubLift
about-support = ePubLift is free and stays free, without ads or tracking. If it helps you, you can support its development.

## eReader
ere-run = Prepare for Kobo
ere-note = Makes a Kobo copy (.kepub.epub) with Kobo’s page and reading-statistics markup; the book itself is kept. Nothing is written until you save.
ere-blocked-h = Not ready for an eReader yet
ere-blocked-repair = This book has { $n } errors. A book with errors is not converted for an eReader: converting it can make it worse. Repair it first.
ere-blocked-meta = This book has { $n } errors and its core metadata is incomplete. Complete the metadata first, then repair it: a book with errors is not converted for an eReader.
ere-missing = Missing metadata: { $fields }. It shows as blank in the reader’s library; Metadata can add it.
ere-worse = Not saved: the Kobo copy would have had { $n } errors.
ere-working = Preparing the Kobo copy…
kobo-webp-note = Kobo shows WebP images only with the WebP plugin installed; without it they are blank. Keep as they are unless your Kobo has it.
s-book-styles = Book styles
kobo-styles-kept = Kept working
kobo-styles-kepubify = As kepubify
img-jpeg-note = WebP, AVIF and JPEG XL images become JPEG (PNG when lossless or transparent); JPEG and PNG images stay as they are. The book can grow.
ere-start-hint = Or, in the Library, select a valid book and choose eReader.
opt-errors-stay = This book has { $n } errors that Repair cannot fix: only a person can. Optimize does not fix them and they stay in the book; the result is saved only if no kind of error grows.
ere-errors-stay = This book has { $n } errors that Repair cannot fix: only a person can. The Kobo copy keeps them; it is saved only if no kind of error grows.
opt-run-anyway = Optimize anyway
ere-run-anyway = Prepare for Kobo anyway
opt-errors-left = { $n } errors remain, all already in the book
opt-alt-revealed = EPUB 3 asks for an alt text on { $n } images, which EPUB 2 did not check
opt-rose = Not saved: optimizing would have added errors of these kinds: { $kinds }
ere-rose = Not saved: the Kobo copy would have added errors of these kinds: { $kinds }
arc-archive = Archive
open-archive = Open archive…
arc-empty-restore = Open a .eparc archive
arc-start-hint-archive = The book is packed into a smaller .eparc archive; the book itself is not touched.
arc-start-hint-restore = The book in a .eparc archive is given back as an EPUB, every file checked against the archive.
arc-note-archive = Nothing is written until you save. Before it is offered, the archive is opened again here and each file is compared with the book’s.
arc-note-restore = Nothing is written until you save. Each file is checked against the checksum the archive recorded.
arc-verified-archive = Opened again to check: all { $n } files of the book came back byte for byte.
arc-verified-restore = All { $n } files matched the archive’s checksums.
arc-content-exact = The content is the same; the .epub container is written anew, so the file as a whole may not be identical.
arc-restored-valid = The restored book passes validation.
arc-restored-errors = The restored book has { $n } errors; it had them when it was archived.
arc-working-archive = Archiving and checking…
arc-working-restore = Restoring…
open-in-archive = Open in Archive
arc-drop-restore = Drop a .eparc archive here
about-engines-h = Engines
eng-epubveri = Validator: checks the book against the EPUB specification
eng-epubsana = Repairer: proposes fixes and applies the ones you choose
eng-imagoverto = Images: converts them, keeping the original when it is better
eng-kepubverto = Kobo: prepares the eReader copy (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Cancel
ok = OK
bat-key = { $n ->
    [one] Repair this book
   *[other] Repair these { $n } books
}
bat-ask = { $n ->
    [one] Repair 1 book in place? The original goes to { $folder }
   *[other] Repair { $n } books in place? The originals go to { $folder }
}
bat-go = Safe fixes
bat-go-all = All fixes
bat-running = Repairing { $done } of { $total }…
bat-repaired = { $n ->
    [one] 1 book repaired
   *[other] { $n } books repaired
}
bat-left = { $n ->
    [one] 1 still has errors
   *[other] { $n } still have errors
}
bat-untouched = { $n ->
    [one] 1 needs a decision in Repair
   *[other] { $n } need a decision in Repair
}
bat-unchanged = { $n ->
    [one] 1 had nothing to fix
   *[other] { $n } had nothing to fix
}
bat-failed = { $n } failed: { $reason }
bat-stopped = stopped
bat-show = Show originals
bat-undone = { $n ->
    [one] 1 original put back
   *[other] { $n } originals put back
}
organize = Organize by author
org-reading = Reading authors: { $done } of { $total }
org-plan = { $n ->
    [one] 1 book
   *[other] { $n } books
} into { $folders ->
    [one] 1 author folder
   *[other] { $folders } author folders
}
org-in-place = { $n } already in place
org-no-author = { $n ->
    [one] 1 without an author stays
   *[other] { $n } without an author stay
}
org-nothing = Every book is in its author’s folder
org-go = { $n ->
    [one] Move 1 book
   *[other] Move { $n } books
}
org-moving = Moving books…
org-moved = { $n ->
    [one] 1 book moved
   *[other] { $n } books moved
}
org-failed = { $n } not moved: { $reason }
org-undone = { $n ->
    [one] 1 book moved back
   *[other] { $n } books moved back
}
org-style-name = Name Surname
org-style-sort = Surname, Name
col-folder = Folder
col-file = File
col-now-in = Now in

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Rename
bulk-edit-key = Edit metadata
bulk-scope-chosen = { $n ->
    [one] The selected book
   *[other] The { $n } selected books
}
bulk-scope-shown = { $n ->
    [one] The book shown
   *[other] The { $n } books shown
}
bulk-scope-all = No selection: all { $n } books shown
tick-row = Select this book; with Shift, the books in between too
tick-all = Select every book shown
tick-none = Clear the selection
chosen-count = { $n ->
    [one] 1 selected
   *[other] { $n } selected
}
bulk-rename-menu = { $n ->
    [one] Rename…
   *[other] Rename { $n } books…
}
bulk-edit-menu = { $n ->
    [one] Edit metadata of 1 book…
   *[other] Edit metadata of { $n } books…
}
bulk-reading = Reading metadata: { $done } of { $total }
bulk-by-title = Title - Author
bulk-by-author = Author - Title
bulk-rename-plan = { $n ->
    [one] 1 new name
   *[other] { $n } new names
}
bulk-same-name = { $n } already named this way
bulk-no-title = { $n ->
    [one] 1 without a title keeps its name
   *[other] { $n } without a title keep their names
}
bulk-unreadable = { $n } could not be read
bulk-rename-nothing = Every book is already named this way
bulk-rename-go = { $n ->
    [one] Rename 1 book
   *[other] Rename { $n } books
}
bulk-form = { $n ->
    [one] Edit 1 book
   *[other] Edit { $n } books
}
bulk-form-hint = { $n ->
    [one] Change these fields in this book. A field left on Keep stays as it is.
   *[other] Change these fields in all { $n } books. A field left on Keep stays as each book has it.
}
bulk-keep = Keep
bulk-set = Set to
bulk-clear = Clear
bulk-number = Number from
bulk-add = Add
bulk-remove = Remove
bulk-replace = Replace with
f-series-number = Series number
bulk-hint-list = Separate with ;
bulk-hint-language = e.g. en, tr, pt-BR
bulk-rename-too = Rename files too
bulk-preview = Preview
bulk-back = Back
bulk-empty = A field set to a value needs one
bulk-bad-number = The series number to start from must be a whole number
bulk-bad-language = The language is not a language tag (en, tr, pt-BR)
bulk-nothing-chosen = Choose a field to change, or Rename files too
bulk-file-name = File name
bulk-change = { $n ->
    [one] 1 book changes
   *[other] { $n } books change
}
bulk-same = { $n } already have these values
bulk-refused-n = { $n } skipped
bulk-refused = skipped
bulk-refused-required = skipped: a book needs a title and a language
bulk-refused-series = skipped: a number needs a series name
bulk-nothing = Nothing to change
bulk-backup = the originals go to { $folder }
bulk-save = { $n ->
    [one] Save 1 book
   *[other] Save { $n } books
}
bulk-saving = Saving { $done } of { $total }…
bulk-saved = { $n ->
    [one] 1 book saved
   *[other] { $n } books saved
}
bulk-renamed = { $n ->
    [one] 1 renamed
   *[other] { $n } renamed
}
bulk-worse = { $n } kept as they were: saving would add errors
bulk-undone = { $n ->
    [one] 1 book put back
   *[other] { $n } books put back
}
col-new-name = New name
col-now = Now
col-book = Book
col-field = Field
col-new = New
