# Desktop: batch metadata and renaming

Status: approved 2026-12-10 (multiple selection; batch metadata in place
with a backup; the field list below; series numbers in table order). Desktop only (`epublift-gui`); the
CLI and the web service do not change.

## What the user gets

Two Library jobs next to Repair all and Organize by author:

- **Rename files**: every chosen book gets a file name made from its
  metadata, such as "Title - Author.epub".
- **Edit metadata of N books**: set the same value in a few fields of many
  books at once, such as one series name for six books or a corrected author
  name.

Both follow the shape Organize already has. The user picks, sees every change
in a preview, applies it, and can undo it as one step.

## Which books

Today the Library selects one row at a time, so these jobs need multiple
selection:

- ⌘-click (Ctrl-click) adds or removes a row. Shift-click selects a range.
  ⌘A selects every row the search shows.
- A job takes the selected rows. With one row or none selected, it takes
  every row the search shows, and the button says how many: "Rename 312
  books…".
- The row menu (right click) gets "Rename…" and "Edit metadata…", and they
  act on the selection.
- The one-book modes (Metadata, Repair, …) open the row that was clicked
  last, as they do now.

## Rename files

The name comes from Settings › Output (title - author, author - title, ISBN
at the end, ASCII only), through `naming::Naming::over_of`, the same code
that Metadata uses when it overwrites a book. The preview repeats these
choices, and changing one there redraws the table. A book stays in its own
folder: moving it between folders is Organize's job.

Preview table: **Now** → **New name**, only for books whose name changes. A
count line underneath: "212 renamed, 96 already named this way, 4 without a
title (kept)".

Edge cases, each with a test:

- **Two books get the same name.** The second gets "-2", as Organize
  already does. The preview shows it, so the user sees the clash before it
  happens.
- **A name differs only in letter case** ("the hobbit" → "The Hobbit"). On
  macOS and Windows the folder treats these as the same name, so the book
  goes through a temporary name in two steps.
- **The file is a Kobo book** (`.kepub.epub`). Its double extension is kept.
- **The name is too long or has forbidden characters.** `naming::cut` and
  `naming::clean` handle these, as they do today.
- **The book cannot be read.** Its name is kept, and the count line says so.

Apply runs the renames in the background with Organize's
`batch::apply(moves)`. Undo uses `batch::undo`: every book goes back to its
old name if that name is free, and the status line counts the ones that
could not go back. The Library's records follow each renamed book (as
`org_moved` does), so nothing is checked again.

## Edit metadata of N books

A form with the fields that make sense across books. Each field has a choice:
**Keep** (the default), **Set to**, or **Clear**.

| Field | Choices | Notes |
|---|---|---|
| Author | Keep / Set to | the first author; sort name (`file-as`) recomputed unless also set |
| Sort as | Keep / Set to | |
| Series | Keep / Set to / Clear | |
| Number in series | Keep / Number 1, 2, 3 … / Clear | in the table's current order; the start number can be changed |
| Publisher | Keep / Set to / Clear | |
| Language | Keep / Set to | picked from Metadata's list; a well-formed tag only |
| Subjects | Keep / Add / Remove / Replace with | "; "-separated, like the one-book form |
| Translators, Editors, Illustrators | Keep / Set to / Clear | |

Title, subtitle, ISBN, the unique identifier, date, description and cover
stay one book at a time. They are each book's own, and setting one value for
many books would be wrong.

The preview lists Book / Field / Now → New, only for values that change, and
a count line: "41 books change, 3 already have these values". A book whose
version cannot hold a field (EPUB 2 has no subtitle; nothing in the table
needs EPUB 3 yet) is listed as skipped, with the reason.

Each book is saved with `engine::save_form` in `Replace` mode, the code
Metadata uses. It refuses a result with more errors than the book had
(`Worse`), and that book is left unchanged and listed. The original moves to
`.epublift-backup/<time>/`, as in Repair all (`batch::backup_root`,
`put_back`). Undo puts the originals back, but only for books that have not
changed since; a book edited afterwards is left alone and counted.

Writing in place is the right default for a batch: 40 copies named
`_meta.epub` would fill the library. The Settings choice Copy / Overwrite
stays for the one-book form. The confirm line before Apply says where the
originals go.

An option on the form, **Rename files too**, runs Rename on the same books
after saving, with the new values. The preview shows both changes, and Undo
reverses both.

## Shared rules

- A job runs on worker threads (Settings › cores), the bar shows progress,
  and Stop leaves the books done so far changed and the rest untouched.
  Undo then covers the ones done.
- One job at a time, as with Repair all and Organize.
- Undo stays offered until the next job or until the app quits. ⌘Z works
  as it does for Move to Trash. The backups stay in `.epublift-backup/`
  until the user removes them, as Repair all's do.
- Every new string goes into all 13 languages. `docs/desktop.md` gets a
  "Many books at once" section in the same commit.

## Order of work

1. Multiple selection in the Library (needed by both jobs).
2. Rename files: small, and it reuses Organize's moves and undo.
3. Edit metadata of N books, then its "Rename files too" option.
4. Docs, all 13 languages, screenshots with the `SPIKE_*` hooks, then
   gui-v0.6.0.

## Not in this round

- Fill missing fields from Open Library / Google Books for many books:
  measured enrich yield on the shelf was close to zero (survey
  2026-10-16).
- Find and replace inside titles, and patterns such as `{series} {n} -
  {title}`. A pattern language is a bigger thing to design and explain.
  Settings' three naming choices come first.
- A CLI command for either job. `meta set` stays one book; a batch form
  would be a conventions question (NAMES.md).
