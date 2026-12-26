# ePubLift desktop app: privacy

Last updated: 2026-12-26

This page covers the ePubLift desktop app for Windows, macOS and Linux, made
by Baris Kayadelen. It does not cover the web app.

**In short:** ePubLift works on your computer. Your books are never uploaded.
There is no account, no advertising and no tracking, and I receive nothing
from the app.

## What goes online

**Fill gaps (Metadata).** When you press it, the app sends the book's ISBN to
[Open Library](https://openlibrary.org), a service of the Internet Archive, to
look up missing details such as the publisher. Like any website, Open Library
sees your IP address; the request also names the app and its version. The
book's file, title and text are not sent. You can turn this lookup off in
Settings › Metadata. The
[Internet Archive's terms and privacy policy](https://archive.org/about/terms)
apply to what it receives.

**Updates.** Installed from the Microsoft Store, the app never checks for
updates; the Store installs them. The version downloaded from GitHub reads the
release list on github.com, daily unless you change it, and downloads a new
version when you ask. GitHub sees your IP address and the app's name and
version. You can turn the check off in Settings › Updates.
[GitHub's privacy statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement)
applies.

**Links.** Source code, support and similar links open in your browser. The
app itself sends nothing to those sites and handles no payments.

All of these connections are encrypted (HTTPS).

## What you may choose to send

**Report a problem** shows you the whole report first. Nothing leaves your
computer until you press a key: one opens a GitHub issue in your browser,
filled in for you to submit; the other copies the text. A GitHub issue is
**public**. The report holds the app's version, your system, some settings,
the findings about the open book and recent error messages. It leaves out the
book's text, title and author; the file name is added only if you tick it.
Read it before you send it.

## What stays on your computer

- your settings, and the size and place of the window;
- for the folders you open in the Library: where each book is, its title,
  authors and language, the check's results, and what the app has done to it;
- after a crash, a file with the technical details. The next start shows it to
  you and deletes it.

These files are not encrypted; anyone who can use your computer account can
read them. They stay until you remove them:

- **Microsoft Store:** uninstalling the app removes them. Books the app has
  saved stay where they are.
- **Version from GitHub:** delete the ePubLift folder in `%APPDATA%`
  (Windows), `~/Library/Application Support` (macOS) or `~/.config/epublift`
  (Linux).

## What Microsoft collects

If you install from the Microsoft Store, Microsoft handles the download under
its own [privacy statement](https://privacy.microsoft.com/privacystatement).
It gives developers summary figures, such as the number of installs, and
crash reports. That comes from Microsoft and Windows, not from the app.

## Your choices

I hold no data about you from the app, so there is nothing for me to show,
correct or delete. If you opened a GitHub issue, you can edit it there, or ask
me in the issue to delete it.

## Changes and questions

If the app starts to send or keep something else, this page changes with that
version. Its earlier versions stay visible on GitHub.

Questions: [baris@kayadelen.com](mailto:baris@kayadelen.com), or, in public,
[GitHub issues](https://github.com/ePubLift/epublift/issues).
