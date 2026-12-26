# ePubLift Desktop — Deutsch. Gleiche IDs wie en.ftl.

app-title = ePubLift

## Modi
mode-validate = Prüfen
mode-library = Bibliothek
mode-repair = Reparieren
mode-metadata = Metadaten
mode-optimize = Optimieren
mode-ereader = E-Reader
mode-archive = Archiv
mode-restore = Wiederherstellen
mode-import = EPUB erstellen
nav-modes = Modi
nav-settings = Einstellungen
coming-soon = Kommt in einer späteren Version

## Prüfen
choose-folder = Ordner wählen…
validate = Prüfen
stop = Anhalten
no-folder = Kein Ordner
lib-hint = { $n ->
    [one] · { $n } Buch · Ordner hier ablegen
   *[other] · { $n } Bücher · Ordner hier ablegen
}
check-all = Alle prüfen
lib-start = Wählen Sie den Ordner Ihrer Bücher
lib-start-hint = Ihre Bibliothek ist ein Ordner mit EPUB-Büchern. ePubLift merkt sie sich und prüft nur erneut, was sich ändert. Die Bücher bleiben, wo sie sind.
tile-ready = Fertig
tile-problems = Probleme
tile-repair = Reparatur
repair-auto = Auto
repair-manual = Manuell
repair-auto-tip = Reparieren kann in diesen Büchern etwas beheben.
next-by-hand = Manuell beheben
by-hand-tip = Keine automatische Korrektur: Das muss ein Mensch entscheiden. „Alle Befunde“ zeigt, was nicht stimmt.
col-author = Autor
col-lang = Sprache
col-next = Nächster Schritt
col-done = Erledigt
done-repaired = Repariert
done-optimized = Optimiert
done-metadata = Bearbeitet
tile-books = Bücher
tile-warnings = Warnungen
tile-errors = Fehler
progress-ready = Bereit
progress-checking = Prüfe { $done } von { $total }
progress-done = { $total ->
    [one] Fertig · { $total } Buch in { $secs } s
   *[other] Fertig · { $total } Bücher in { $secs } s
}
col-title = Titel
col-format = Format
col-size = Größe
status-valid = Gültig
status-warnings = Warnungen
status-errors = Fehler
status-unreadable = Unlesbar
status-checking = Wird geprüft
status-not-checked = Nicht geprüft
sev-fatal = FATAL
sev-error = FEHLER
sev-warning = WARNUNG
detail-counts = · { $errors ->
    [one] { $errors } Fehler
   *[other] { $errors } Fehler
}, { $warnings ->
    [one] { $warnings } Warnung
   *[other] { $warnings } Warnungen
} · { $ms } ms
detail-none = Keine Befunde.
detail-empty = Wählen Sie ein Buch, um seine Befunde zu sehen.
open-in-repair = In Reparieren öffnen
size-mb = { $mb } MB
val-empty = Öffnen Sie ein Buch oder legen Sie es hier ab
val-hint = · ein anderes Buch ablegen, um stattdessen dieses zu prüfen
val-start-hint = Prüfen prüft ein Buch und behält nichts. Um Bücher zu behalten und ihre Probleme jederzeit zu sehen, legen Sie sie in Ihre Bibliothek.
val-many = { $n ->
    [one] { $n } Element abgelegt: Prüfen prüft ein Buch nach dem anderen.
   *[other] { $n } Elemente abgelegt: Prüfen prüft ein Buch nach dem anderen.
}
val-next = Nächster Schritt: { $mode }
open-in-library = In Bibliothek öffnen
check-first = Das erste prüfen
tile-epub = EPUB
tile-missing = Fehlende Metadaten
copy-to-library = In Bibliothek kopieren
in-library = In der Bibliothek
choose-library = Bibliotheksordner wählen…
copied-to-library = In die Bibliothek kopiert als { $file }
library-note = Bücher in Ihrer Bibliothek werden erneut geprüft, sobald sie sich ändern.

## Metadaten
open-book = Buch öffnen…
prev-book = Vorheriges Buch
next-book = Nächstes Buch
step-unsaved = Änderungen noch nicht gespeichert: zuerst speichern oder zurücksetzen
meta-empty = Öffnen Sie ein Buch oder wählen Sie eines in der Bibliothek
meta-drop = EPUB hierher ziehen
meta-pick-validate = In Bibliothek wählen
meta-start-hint = Oder in der Bibliothek ein Buch rechts anklicken und „In Metadaten öffnen“ wählen. Das dort gewählte Buch öffnet sich beim Wechsel zu Metadaten.
meta-file = · EPUB { $version } · { $mb } MB
no-cover = Kein Cover
replace-cover = Cover ersetzen…
f-title = Titel
f-subtitle = Untertitel
subtitle-epub3 = Nur EPUB 3
f-author = Autor
f-translator = Übersetzung
f-editor = Herausgabe
f-illustrator = Illustration
f-sort-as = Sortieren als
f-language = Sprache
blang-none = Nicht angegeben
blang-use = „{ $tag }“ verwenden
f-published = Erschienen
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = Januar Februar März April Mai Juni Juli August September Oktober November Dezember
cal-months-day = { cal-months }
cal-weekdays = Mo Di Mi Do Fr Sa So
date-day = { $d }. { $month } { $y }
date-month = { $month } { $y }
date-none = Nicht angegeben
date-year = Nur Jahr
date-month-only = Nur Monat
date-clear = Leeren
f-publisher = Verlag
f-series = Reihe
f-isbn = ISBN
f-identifier = Kennung
f-subjects = Schlagwörter
f-description = Beschreibung
desc-rich-note = Als reiner Text gezeigt: beim Bearbeiten fallen Kursiv, Fett und Links weg
fill-gaps = Lücken aus Open Library füllen
fill-gaps-google = Lücken aus Google Books füllen
enrich-busy = ISBN { $isbn } wird gesucht…
enrich-no-isbn = Zuerst eine gültige ISBN eingeben: gesucht wird per ISBN
enrich-isbn-digit = Die letzte Ziffer der ISBN passt nicht zu den anderen: Mit diesen Ziffern müsste sie auf { $digit } enden
enrich-off = Open Library und Google Books sind in den Einstellungen aus
enrich-done = Aus { $provider } gefüllt: { $fields }. Prüfen, dann speichern.
enrich-nothing = { $provider }: nichts für die leeren Felder
enrich-lang = einige Felder ausgelassen: die gefundene Ausgabe ist in einer anderen Sprache
enrich-failed = Suche fehlgeschlagen: { $reason }
missing = { $n ->
    [one] { $n } Feld fehlt
   *[other] { $n } Felder fehlen
}
revert = Zurücksetzen
save = Speichern

## Einstellungen
settings = Einstellungen
restore-defaults = Standard wiederherstellen
apply-at-once = Änderungen gelten sofort
sec-appearance = Darstellung
s-theme = Design
theme-system = System
theme-light = Hell
theme-dark = Dunkel
theme-rosegold = Rosé
theme-gold = Gold
s-text-size = Schriftgröße
size-small = Klein
size-normal = Normal
size-large = Groß
s-language = Sprache
lang-system = System ({ $name })
sec-updates = Updates
s-check = Prüfen
upd-launch = Beim Start
upd-daily = Täglich
upd-weekly = Wöchentlich
upd-never = Nie
upd-note = Liest die Versionsliste auf github.com; sendet nichts über Sie oder Ihre Bücher. Eine neue Version wird nur auf Ihren Wunsch installiert und nur, wenn ihre Signatur stimmt: Aktualisieren und neu starten setzt sie an die Stelle der App; wo der Ordner der App nicht beschreibbar ist, legt Herunterladen sie in Downloads ab. Nach dieser Version: eine Testversion folgt Beta, eine Veröffentlichung folgt Stabil.
upd-store = Diese App stammt aus dem Microsoft Store; der Store installiert Updates. ePubLift sucht nicht selbst danach.
s-channel = Kanal
upd-ch-build = Nach dieser Version
upd-ch-stable = Stabil
upd-ch-beta = Beta
upd-check-now = Jetzt prüfen
upd-checking = Wird geprüft …
upd-newest = { $version } ist die neueste Version.
upd-failed = Prüfung fehlgeschlagen: { $reason }
upd-available = ePubLift { $version } ist da
upd-beta = Beta
upd-notes = Neuerungen
upd-download = Herunterladen
upd-install = Aktualisieren und neu starten
upd-installing = Wird aktualisiert…
upd-install-failed = Die App konnte nicht ersetzt werden ({ $reason }); in Downloads gespeichert: { $file }
upd-restart = ePubLift wurde aktualisiert. Beenden Sie es und öffnen Sie es erneut.
upd-move-app = Verschieben Sie ePubLift in den Ordner Programme, um es an Ort und Stelle zu aktualisieren.
upd-page = Versionsseite
upd-later = Später
upd-skip = Diese Version überspringen
upd-close = Schließen
upd-downloading = Wird heruntergeladen …
upd-downloaded = Heruntergeladen: { $file }
upd-dl-failed = Download fehlgeschlagen: { $reason }
upd-bad-sig = Die Signatur des Downloads stimmt nicht; er wurde nicht gespeichert.
upd-no-file = Für diesen Computer gibt es noch keine signierte Datei dieser Version; die Versionsseite hat sie.
upd-replace = Beenden Sie ePubLift und ersetzen Sie es durch das neue.
upd-no-notes = Diese Version hat keine Notizen.
sec-processing = Verarbeitung
s-cores = Kerne
cores-note = Stapelarbeit nutzt standardmäßig alle Kerne bis auf zwei.
sec-output = Ausgabe
s-save-to = Speichern in
save-next = Neben dem Buch
save-folder = Diesem Ordner
s-folder = Ordner
s-file-name = Dateiname
name-keep = Wie die Datei
name-title-author = Titel - Autor
name-author-title = Autor - Titel
name-isbn = Am Ende des Namens
s-ascii = ASCII-Namen
name-example = Beispiel: { $file }
choose = Auswählen…
s-target = Ziel
s-image-format = Bildformat
s-quality = Bildqualität
s-compression = Komprimierung
comp-balanced = Ausgewogen
comp-smallest = Am kleinsten (langsam)
comp-smallest-note = Die kleinsten Dateien, bei viel längerer Kodierung: für AVIF etwa siebenmal so lang, Minuten bei einem Buch mit vielen Bildern. Die Bildqualität bleibt gleich. Optimieren zeigt den Fortschritt, und Stopp beendet es, ohne etwas zu schreiben.
s-fonts = Schriften
fonts-cut = Aufs Buch kürzen
fonts-cut-note = Jede eingebettete Schrift behält nur die Zeichen, die das Buch verwendet. Eine Schrift, die das Buch anders darstellen würde oder deren Lizenz es verbietet, bleibt unverändert. Manche Schriftlizenzen verbieten Änderungen an der Schrift.
img-keep = Unverändert lassen
opt-34-note = EPUB 3.4 ist ein Entwurf: experimentell, noch nicht jeder Reader unterstützt es.
sec-metadata = Metadaten
s-on-save = Beim Speichern
msave-keep = Original behalten
msave-over = Original überschreiben
s-open-library = Open Library
s-google-books = Google Books
look-up = Fehlende Felder nachschlagen
s-api-key = API-Schlüssel
api-key-hint = Optional, für mehr Anfragen
sec-ocr = Texterkennung (OCR)
s-models = Modelle
models-ready = Heruntergeladen · { $mb } MB
delete-models = Modelle löschen

## Save
save-done = Gespeichert als { $file }
save-updated = { $file } aktualisiert
save-over-note = Speichern überschreibt das Original
save-over-name = Speichern überschreibt das Original, neuer Name: { $file }
save-renamed = Umbenannt: { $file }
save-nothing = Nichts zu speichern: kein Feld wurde geändert
save-required = { $field } darf nicht leer sein: EPUB verlangt die Angabe
save-removes = Speichern entfernt aus dem Buch: { $fields }
save-bad-isbn = Nicht gespeichert: die ISBN ist ungültig
save-isbn-digit = Nicht gespeichert: Die letzte Ziffer der ISBN passt nicht zu den anderen; mit diesen Ziffern müsste sie auf { $digit } enden
save-isbn-uid = Nicht gespeichert: Die ISBN ist zugleich die Kennung des Buchs. Wählen Sie eine andere Kennung, speichern Sie und leeren Sie dann die ISBN.
save-bad-series = Nicht gespeichert: die Bandnummer muss eine Zahl sein (4, 2.5, 1-6) und braucht einen Reihennamen
save-bad-cover = Nicht gespeichert: das Cover muss ein JPEG oder PNG bis 10 MB sein
save-worse = Nicht gespeichert: das Ergebnis hatte mehr Fehler als das Buch
save-failed = Nicht gespeichert: { $reason }
cover-new = Neues Cover: { $file } · { $kb } KB
folder-none = Kein Ordner gewählt

## Report
all-findings = Alle Befunde ({ $n })
save-report = Bericht speichern…
filter-all = Alle
filter-errors = Fehler
filter-warnings = Warnungen
report-saved = Bericht gespeichert als { $file }
more-kinds = { $n ->
    [one] + { $n } weitere Art
   *[other] + { $n } weitere Arten
}

## Table
search-hint = Suchen
search-clear = Suche leeren
shown = { $shown } von { $total } angezeigt

## Book actions
reveal-finder = Im Finder zeigen
reveal-folder = Im Ordner zeigen
revalidate = Erneut prüfen
move-to-trash = In den Papierkorb legen
move-to-bin = In den Papierkorb verschieben
trashed = { $file } in den Papierkorb gelegt
binned = { $file } in den Papierkorb verschoben
undo = Rückgängig
trash-failed = Nicht verschoben: { $reason }
put-back-failed = Nicht zurückgelegt: { $reason }
open-in-metadata = In Metadaten öffnen

## Validation profile
sec-validation = Prüfung
s-profile = Profil
profile-none = Standard
profile-dict = Wörterbuch
profile-edupub = EDUPUB
profile-idx = Register
profile-preview = Vorschau
profile-note = Prüft auch Bücher, die nach einer EPUB-Erweiterungsspezifikation geschrieben sind. Für die meisten Bücher genügt Standard.
profile-on = Profil: { $name }

## Next step
go-repair = Weiter in Reparieren
missing-fields = Fehlt: { $fields }

## Unique identifier
uid-none = Keine
uid-new-isbn = Neue aus der ISBN erzeugen
uid-new-short = Neu:
uid-new-random = Neue zufällige erzeugen (beim Speichern)

## Library
summary-checked = { $new } neue und { $changed } geänderte geprüft
summary-moved = { $n } verschoben
summary-gone = { $n } nicht mehr da
up-to-date = Aktuell · { $total } Bücher
rules-changed = Regeln geändert (epubveri { $version }): alle { $n } Bücher erneut prüfen? Etwa { $secs } s
recheck-all = Erneut prüfen
later = Später

## Repair (texts shared with the web page)
rep-working = Arbeite…
rep-h-nothing = Nichts automatisch zu beheben
rep-h-nothing-valid = Nichts zu reparieren
rep-nothing = Dieses Buch hat Probleme, aber für keines gibt es eine sicher richtige Korrektur — hier muss ein Mensch entscheiden. Führen Sie Prüfen aus, um sie zu sehen.
rep-nothing-valid = Diese EPUB besteht die Prüfung bereits. ✓
rep-plan = Verfügbare Korrekturen: { $n } — sicher: { $s }, Ihre Wahl: { $d }.
rep-select-all = Alle auswählen
rep-select-safe = Nur sichere
rep-apply = Ausgewählte anwenden ({ $n })
rep-tier-safe = Sicher
rep-tier-decide = Ihre Wahl
rep-out-applied = Behoben
rep-out-skipped = Übersprungen
rep-out-reverted = Zurückgenommen
rep-reverted-for = Automatisch zurückgenommen: sie fügte einen { $f }-Befund hinzu.
rep-none-applied = Keine Korrektur wurde angewendet, das Buch ist unverändert.
rep-valid = Das reparierte Buch besteht die Prüfung.
rep-revealed = Befunde, die schon immer im Buch waren, sind aufgetaucht: { $n }. Eine Korrektur hat den Validator einen Teil erstmals prüfen lassen.
rep-again = Weitere Korrekturen suchen →
tile-fatal = Fatal
rep-planning = Suche nach Korrekturen…
rep-not-valid = Es bleiben Probleme, über die ein Mensch entscheiden muss: Prüfen listet sie auf.
rep-start-hint = Oder in der Bibliothek ein Buch mit Fehlern wählen und zu Reparieren wechseln.

## Optimize
open-in-optimize = In Optimieren öffnen
open-in-ereader = In E-Reader öffnen
go-optimize = Weiter in Optimieren
go-metadata = Weiter in Metadaten
tile-size = Größe
tile-size-after = Danach
tile-change = Änderung
opt-blocked-h = Noch nicht optimierbar
opt-blocked-repair = Dieses Buch hat { $n } Fehler. Ein Buch mit Fehlern wird nicht optimiert: die Umwandlung kann es verschlimmern. Reparieren Sie es zuerst.
opt-blocked-meta = Dieses Buch hat { $n } Fehler und unvollständige Kernmetadaten. Ergänzen Sie zuerst die Metadaten und reparieren Sie es dann: ein Buch mit Fehlern wird nicht optimiert, die Umwandlung kann es verschlimmern.
opt-copy-note = Bis zum Speichern wird nichts geschrieben; dann als neue Datei, das Original bleibt.
opt-over-note = Bis zum Speichern wird nichts geschrieben; dann über das Original.
opt-warnings = Es hat { $n } Warnungen; sie verhindern das Optimieren nicht.
opt-missing = Fehlende Metadaten: { $fields }. Optimieren kann sie nicht ergänzen, Metadaten schon.
opt-settings = In Einstellungen ändern
opt-checking = Buch wird geprüft…
opt-working = Wird optimiert…
opt-images = { $n } von { $total } Bildern umgewandelt
opt-stop = Stopp
opt-stopped = Gestoppt. Es wurde nichts geschrieben.
opt-images-progress = Bilder: { $n } von { $total }
opt-warnings-after = { $n } Warnungen bleiben
opt-worse = Nicht gespeichert: das optimierte Buch hätte { $n } Fehler gehabt.
opt-start-hint = Oder in der Bibliothek ein gültiges Buch wählen und zu Optimieren wechseln.
why-h = Warum sich die Größe geändert hat
why-images = Bilder: { $n } von { $total } umgewandelt
why-images-kept = Bilder: unverändert, neu verpackt
why-added = Von EPUB 3 verlangte Dateien: { $files }
why-removed = Nicht mehr benötigte Dateien: { $files }
why-changed = An EPUB 3 angepasste Text-, Stil- und Paketdateien
why-changed-kobo = Textdateien mit Kobos Seiten- und Statistikmarkierungen, an EPUB 3 angepasst
why-packaging = Unveränderte Dateien, neu komprimiert
save-copy = Als Kopie speichern
cancel = Verwerfen
preview-ready = Noch nicht gespeichert: speichern oder verwerfen
opt-nothing-h = Dieses Buch ist bereits optimiert
opt-nothing = Mit den aktuellen Einstellungen würde sich darin nichts ändern; es gibt nichts zu speichern.

## About
about = Über
about-back = Zurück
rp-title = Problem melden
rp-intro = Beschreiben Sie, was Sie getan haben und was schiefging. Darunter steht alles, was mit Ihrer Notiz geht: die App-Version, Ihr System, die Einstellungen, die das Ergebnis bestimmen, der Aufbau des geöffneten Buchs (nie sein Text) und die Fehler seit dem Start der App. Nichts verlässt Ihren Computer, bevor Sie es auf GitHub öffnen oder kopieren.
rp-crash = ePubLift wurde beim letzten Mal unerwartet beendet. Eine Meldung hilft uns, das zu beheben; die Details zum Absturz stehen unten.
rp-note = Ihre Notiz
rp-note-hint = Was haben Sie getan, und was ist passiert?
rp-with-name = Dateinamen des Buchs einfügen
rp-sent = Was gesendet wird
rp-github = Auf GitHub öffnen
rp-copy = Kopieren
rp-copied = Kopiert. Fügen Sie es bei MobileRead oder in eine E-Mail ein.
rp-public = Eine Meldung auf GitHub ist öffentlich.
about-desktop = Desktop
about-what = Ein in Rust geschriebener EPUB-Werkzeugkasten für Lesende und Verlage: Bücher prüfen, Metadaten ergänzen, reparieren und optimieren.
about-license = ePubLift ist freie Software: Sie können sie unter den Bedingungen der GNU Affero General Public License, Version 3 oder (nach Ihrer Wahl) jeder späteren Version, weitergeben und/oder verändern. Sie wird OHNE JEDE GEWÄHRLEISTUNG bereitgestellt.
about-license-text = Lizenztext
about-third-party = Lizenzen von Drittanbietern
about-third-party-n = Lizenzen von Drittanbietern ({ $n })
about-source = Quellcode
about-privacy-h = Datenschutz
about-privacy = ePubLift arbeitet auf diesem Computer; Ihre Bücher werden nie hochgeladen. Nur zwei Dinge gehen ins Netz: die Updateprüfung fragt github.com nach einer neueren Version; Lücken füllen sendet auf Wunsch die ISBN eines Buches an Open Library oder Google Books. Keines davon sendet Ihre Bücher.
about-privacy-store = ePubLift arbeitet auf diesem Computer; Ihre Bücher werden nie hochgeladen. Nur eines geht ins Netz: Lücken füllen sendet auf Wunsch die ISBN eines Buches an Open Library oder Google Books. Ihre Bücher sendet es nicht. Die App aktualisiert der Microsoft Store.
about-support-h = ePubLift unterstützen
about-support = ePubLift ist kostenlos und bleibt es, ohne Werbung und ohne Tracking. Wenn es Ihnen hilft, können Sie die Entwicklung unterstützen.

## eReader
ere-run = Für Kobo vorbereiten
ere-note = Erstellt eine Kobo-Kopie (.kepub.epub) mit Kobos Seiten- und Lesestatistik-Markierungen; das Buch selbst bleibt erhalten. Bis zum Speichern wird nichts geschrieben.
ere-blocked-h = Noch nicht für einen E-Reader bereit
ere-blocked-repair = Dieses Buch hat { $n } Fehler. Ein Buch mit Fehlern wird nicht für einen E-Reader umgewandelt: das kann es verschlimmern. Reparieren Sie es zuerst.
ere-blocked-meta = Dieses Buch hat { $n } Fehler und unvollständige Kernmetadaten. Ergänzen Sie zuerst die Metadaten, dann reparieren Sie es: ein Buch mit Fehlern wird nicht für einen E-Reader umgewandelt.
ere-missing = Fehlende Metadaten: { $fields }. In der Bibliothek des Readers bleibt das leer; Metadaten kann es ergänzen.
ere-worse = Nicht gespeichert: die Kobo-Kopie hätte { $n } Fehler gehabt.
ere-working = Kobo-Kopie wird vorbereitet…
kobo-webp-note = Kobo zeigt WebP-Bilder nur mit installiertem WebP-Plugin; ohne bleiben sie leer. Lassen Sie sie unverändert, wenn Ihr Kobo es nicht hat.
s-book-styles = Buchstile
kobo-styles-kept = Erhalten
kobo-styles-kepubify = Wie kepubify
img-jpeg-note = WebP-, AVIF- und JPEG-XL-Bilder werden zu JPEG (PNG, wenn verlustfrei oder transparent); JPEG- und PNG-Bilder bleiben, wie sie sind. Das Buch kann größer werden.
ere-start-hint = Oder in der Bibliothek ein gültiges Buch wählen und zu E-Reader wechseln.
opt-errors-stay = Dieses Buch hat { $n } Fehler, die Reparieren nicht beheben kann, nur ein Mensch. Optimieren behebt sie nicht, sie bleiben im Buch; gespeichert wird nur, wenn keine Fehlerart zunimmt.
ere-errors-stay = Dieses Buch hat { $n } Fehler, die Reparieren nicht beheben kann, nur ein Mensch. Die Kobo-Kopie behält sie; gespeichert wird nur, wenn keine Fehlerart zunimmt.
opt-run-anyway = Trotzdem optimieren
ere-run-anyway = Trotzdem für Kobo vorbereiten
opt-errors-left = { $n } Fehler bleiben, alle schon im Buch
opt-alt-revealed = EPUB 3 verlangt bei { $n } Bildern einen Alt-Text, den EPUB 2 nicht prüfte
opt-rose = Nicht gespeichert: Optimieren hätte Fehler dieser Arten hinzugefügt: { $kinds }
ere-rose = Nicht gespeichert: die Kobo-Kopie hätte Fehler dieser Arten hinzugefügt: { $kinds }
arc-archive = Archivieren
open-archive = Archiv öffnen…
arc-empty-restore = Öffnen Sie ein .eparc-Archiv
arc-start-hint-archive = Das Buch wird in ein kleineres .eparc-Archiv gepackt; das Buch selbst bleibt unverändert.
arc-start-hint-restore = Das Buch in einem .eparc-Archiv wird als EPUB zurückgegeben, jede Datei gegen das Archiv geprüft.
arc-note-archive = Bis zum Speichern wird nichts geschrieben. Bevor das Archiv angeboten wird, wird es hier wieder entpackt und jede Datei mit der des Buchs verglichen.
arc-note-restore = Bis zum Speichern wird nichts geschrieben. Jede Datei wird gegen die im Archiv gespeicherte Prüfsumme geprüft.
arc-verified-archive = Zur Prüfung wieder entpackt: alle { $n } Dateien des Buchs kamen Byte für Byte zurück.
arc-verified-restore = Alle { $n } Dateien stimmen mit den Prüfsummen des Archivs überein.
arc-content-exact = Der Inhalt ist gleich; der .epub-Container wird neu geschrieben, die Datei als Ganzes kann daher abweichen.
arc-restored-valid = Das wiederhergestellte Buch besteht die Prüfung.
arc-restored-errors = Das wiederhergestellte Buch hat { $n } Fehler; es hatte sie schon beim Archivieren.
arc-working-archive = Wird archiviert und geprüft…
arc-working-restore = Wird wiederhergestellt…
open-in-archive = Im Archiv öffnen
arc-drop-restore = Ein .eparc-Archiv hier ablegen
about-engines-h = Engines
eng-epubveri = Prüfer: prüft das Buch gegen die EPUB-Spezifikation
eng-epubsana = Reparierer: schlägt Korrekturen vor und wendet die gewählten an
eng-imagoverto = Bilder: wandelt sie um und behält das Original, wenn es besser ist
eng-kepubverto = Kobo: erstellt die E-Reader-Kopie (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Abbrechen
ok = OK
bat-key = { $n ->
    [one] Dieses Buch reparieren
   *[other] Diese { $n } Bücher reparieren
}
bat-ask = { $n ->
    [one] 1 Buch an Ort und Stelle reparieren? Das Original kommt nach { $folder }
   *[other] { $n } Bücher an Ort und Stelle reparieren? Die Originale kommen nach { $folder }
}
bat-go = Sichere Korrekturen
bat-go-all = Alle Korrekturen
bat-running = Repariere { $done } von { $total }…
bat-repaired = { $n ->
    [one] 1 Buch repariert
   *[other] { $n } Bücher repariert
}
bat-left = { $n ->
    [one] 1 hat noch Fehler
   *[other] { $n } haben noch Fehler
}
bat-untouched = { $n ->
    [one] 1 braucht eine Entscheidung in Reparieren
   *[other] { $n } brauchen eine Entscheidung in Reparieren
}
bat-unchanged = { $n ->
    [one] 1 ohne etwas zu korrigieren
   *[other] { $n } ohne etwas zu korrigieren
}
bat-failed = { $n } fehlgeschlagen: { $reason }
bat-stopped = angehalten
bat-show = Originale zeigen
bat-undone = { $n ->
    [one] 1 Original zurückgelegt
   *[other] { $n } Originale zurückgelegt
}
organize = Nach Autor ordnen
org-reading = Autoren werden gelesen: { $done } von { $total }
org-plan = { $n ->
    [one] 1 Buch
   *[other] { $n } Bücher
} in { $folders ->
    [one] 1 Autorenordner
   *[other] { $folders } Autorenordner
}
org-in-place = { $n } schon am Platz
org-no-author = { $n ->
    [one] 1 ohne Autor bleibt
   *[other] { $n } ohne Autor bleiben
}
org-nothing = Jedes Buch liegt im Ordner seines Autors
org-go = { $n ->
    [one] 1 Buch verschieben
   *[other] { $n } Bücher verschieben
}
org-moving = Bücher werden verschoben…
org-moved = { $n ->
    [one] 1 Buch verschoben
   *[other] { $n } Bücher verschoben
}
org-failed = { $n } nicht verschoben: { $reason }
org-undone = { $n ->
    [one] 1 Buch zurückverschoben
   *[other] { $n } Bücher zurückverschoben
}
org-style-name = Vorname Nachname
org-style-sort = Nachname, Vorname
col-folder = Ordner
col-file = Datei
col-now-in = Jetzt in

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Umbenennen
bulk-edit-key = Metadaten bearbeiten
bulk-scope-chosen = { $n ->
    [one] Das ausgewählte Buch
   *[other] Die { $n } ausgewählten Bücher
}
bulk-scope-shown = { $n ->
    [one] Das angezeigte Buch
   *[other] Die { $n } angezeigten Bücher
}
bulk-scope-all = Nichts ausgewählt: alle { $n } angezeigten Bücher
tick-row = Dieses Buch auswählen; mit Umschalt auch die dazwischen
tick-all = Alle angezeigten Bücher auswählen
tick-none = Auswahl aufheben
chosen-count = { $n } ausgewählt
bulk-rename-menu = { $n ->
    [one] Umbenennen…
   *[other] { $n } Bücher umbenennen…
}
bulk-edit-menu = { $n ->
    [one] Metadaten von 1 Buch bearbeiten…
   *[other] Metadaten von { $n } Büchern bearbeiten…
}
bulk-reading = Metadaten werden gelesen: { $done } von { $total }
bulk-by-title = Titel - Autor
bulk-by-author = Autor - Titel
bulk-rename-plan = { $n ->
    [one] 1 neuer Name
   *[other] { $n } neue Namen
}
bulk-same-name = { $n } bereits so benannt
bulk-no-title = { $n ->
    [one] 1 ohne Titel behält seinen Namen
   *[other] { $n } ohne Titel behalten ihren Namen
}
bulk-unreadable = { $n } nicht lesbar
bulk-rename-nothing = Jedes Buch ist bereits so benannt
bulk-rename-go = { $n ->
    [one] 1 Buch umbenennen
   *[other] { $n } Bücher umbenennen
}
bulk-form = { $n ->
    [one] 1 Buch bearbeiten
   *[other] { $n } Bücher bearbeiten
}
bulk-form-hint = { $n ->
    [one] Diese Felder in diesem Buch ändern. Ein Feld auf Behalten bleibt, wie es ist.
   *[other] Diese Felder in allen { $n } Büchern ändern. Ein Feld auf Behalten bleibt, wie es jedes Buch hat.
}
bulk-keep = Behalten
bulk-set = Setzen auf
bulk-clear = Leeren
bulk-number = Nummerieren ab
bulk-add = Hinzufügen
bulk-remove = Entfernen
bulk-replace = Ersetzen durch
f-series-number = Nummer in der Reihe
bulk-hint-list = Mit ; trennen
bulk-hint-language = z. B. en, tr, pt-BR
bulk-rename-too = Dateien auch umbenennen
bulk-preview = Vorschau
bulk-back = Zurück
bulk-empty = Ein Feld, das gesetzt wird, braucht einen Wert
bulk-bad-number = Die erste Nummer der Reihe muss eine ganze Zahl sein
bulk-bad-language = Die Sprache ist kein Sprachkürzel (en, tr, pt-BR)
bulk-nothing-chosen = Wählen Sie ein Feld zum Ändern oder Dateien auch umbenennen
bulk-file-name = Dateiname
bulk-change = { $n ->
    [one] 1 Buch ändert sich
   *[other] { $n } Bücher ändern sich
}
bulk-same = { $n } haben diese Werte schon
bulk-refused-n = { $n } übersprungen
bulk-refused = übersprungen
bulk-refused-required = übersprungen: ein Buch braucht Titel und Sprache
bulk-refused-series = übersprungen: eine Nummer braucht einen Reihennamen
bulk-nothing = Nichts zu ändern
bulk-backup = die Originale kommen nach { $folder }
bulk-save = { $n ->
    [one] 1 Buch speichern
   *[other] { $n } Bücher speichern
}
bulk-saving = Speichern: { $done } von { $total }…
bulk-saved = { $n ->
    [one] 1 Buch gespeichert
   *[other] { $n } Bücher gespeichert
}
bulk-renamed = { $n } umbenannt
bulk-worse = { $n } unverändert: Speichern brächte Fehler hinzu
bulk-undone = { $n ->
    [one] 1 Buch zurückgelegt
   *[other] { $n } Bücher zurückgelegt
}
col-new-name = Neuer Name
col-now = Jetzt
col-book = Buch
col-field = Feld
col-new = Neu
