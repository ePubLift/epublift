# ePubLift desktop — Svenska.
# Every other file has exactly these message ids (a test checks it).
# Technical tokens (EPUB, ISBN, OCR, API, Open Library, Google Books) stay as they are.

app-title = ePubLift

## Modes (same words as the web app)
mode-validate = Validera
mode-library = Bibliotek
mode-repair = Reparera
mode-metadata = Metadata
mode-optimize = Optimera
mode-ereader = Läsplatta
mode-archive = Arkivera
mode-restore = Återställ
mode-import = Skapa EPUB
nav-modes = Lägen
nav-settings = Inställningar
coming-soon = Kommer i en senare version

## Validate
choose-folder = Välj mapp…
validate = Validera
stop = Stoppa
no-folder = Ingen mapp
lib-hint = { $n ->
    [one] · { $n } bok · släpp en mapp här
   *[other] · { $n } böcker · släpp en mapp här
}
check-all = Kontrollera alla
lib-start = Välj din boksmapp
lib-start-hint = Ditt bibliotek är en mapp med EPUB-böcker. ePubLift minns dem och kontrollerar bara det som ändras igen. Böckerna ligger kvar där de är.
tile-ready = Klara
tile-problems = Problem
tile-repair = Reparation
repair-auto = Auto
repair-manual = Manuellt
repair-auto-tip = Reparera kan rätta något i de här böckerna.
next-by-hand = Manuell rättning
by-hand-tip = Ingen automatisk rättning: en människa måste avgöra. Listan över anmärkningar visar vad som är fel.
col-author = Författare
col-lang = Språk
col-next = Nästa steg
col-done = Gjort
done-repaired = Reparerad
done-optimized = Optimerad
done-metadata = Redigerad
tile-books = Böcker
tile-warnings = Varningar
tile-errors = Fel
progress-ready = Klar
progress-checking = Kontrollerar { $done } av { $total }
progress-done = { $total ->
    [one] Klart · { $total } bok på { $secs } s
   *[other] Klart · { $total } böcker på { $secs } s
}
col-title = Titel
col-format = Format
col-size = Storlek
status-valid = Giltig
status-warnings = Varningar
status-errors = Fel
status-unreadable = Oläsbar
status-checking = Kontrollerar
status-not-checked = Ej kontrollerad
sev-fatal = KRITISKT
sev-error = FEL
sev-warning = VARNING
detail-counts = · { $errors } fel, { $warnings ->
    [one] { $warnings } varning
   *[other] { $warnings } varningar
} · { $ms } ms
detail-none = Inga anmärkningar.
detail-empty = Välj en bok för att se dess anmärkningar.
open-in-repair = Öppna i Reparera
size-mb = { $mb } MB
val-empty = Öppna en bok, eller släpp en här
val-hint = · släpp en annan bok för att kontrollera den i stället
val-start-hint = Validera kontrollerar en bok och sparar ingenting. Lägg böckerna i ditt bibliotek för att behålla dem och när som helst se deras problem.
val-many = { $n } objekt släppta: Validera kontrollerar en bok åt gången.
val-next = Nästa steg: { $mode }
open-in-library = Öppna i Bibliotek
check-first = Kontrollera den första
tile-epub = EPUB
tile-missing = Metadata saknas
copy-to-library = Kopiera till biblioteket
in-library = I biblioteket
choose-library = Välj biblioteksmapp…
copied-to-library = Kopierad till biblioteket som { $file }
library-note = Böcker i ditt bibliotek kontrolleras igen när de ändras.

## Metadata
open-book = Öppna bok…
prev-book = Föregående bok
next-book = Nästa bok
step-unsaved = Ändringarna är inte sparade: Spara eller Ångra först
meta-empty = Öppna en bok, eller välj en i Bibliotek
meta-drop = Släpp en EPUB här
meta-pick-validate = Välj i Bibliotek
meta-start-hint = Eller högerklicka på en bok i Bibliotek och välj Öppna i Metadata. Byter du till Metadata öppnas boken som är vald där.
meta-file = · EPUB { $version } · { $mb } MB
no-cover = Inget omslag
replace-cover = Byt omslag…
f-title = Titel
f-subtitle = Undertitel
subtitle-epub3 = Bara EPUB 3
f-author = Författare
f-translator = Översättare
f-editor = Redaktör
f-illustrator = Illustratör
f-sort-as = Sortera som
f-language = Språk
blang-none = Inte angivet
blang-use = Använd ”{ $tag }”
f-published = Utgiven
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = januari februari mars april maj juni juli augusti september oktober november december
cal-months-day = { cal-months }
cal-weekdays = må ti on to fr lö sö
date-day = { $d } { $month } { $y }
date-month = { $month } { $y }
date-none = Inte angivet
date-year = Bara år
date-month-only = Bara månad
date-clear = Rensa
f-publisher = Förlag
f-series = Serie
f-isbn = ISBN
f-identifier = Identifierare
f-subjects = Ämnen
f-description = Beskrivning
desc-rich-note = Visas som ren text: kursiv, fetstil och länkar tas bort om du redigerar den
fill-gaps = Fyll i från Open Library
fill-gaps-google = Fyll i från Google Books
enrich-busy = Söker ISBN { $isbn }…
enrich-no-isbn = Ange ett giltigt ISBN först: sökningen sker på ISBN
enrich-isbn-digit = ISBN:ets sista siffra stämmer inte med de andra: med de här siffrorna borde det sluta på { $digit }
enrich-off = Open Library och Google Books är båda avstängda i Inställningar
enrich-done = Ifyllt från { $provider }: { $fields }. Kontrollera och spara sedan.
enrich-nothing = { $provider }: inget för de tomma fälten
enrich-lang = vissa fält utelämnade: den hittade utgåvan är på ett annat språk
enrich-failed = Sökningen misslyckades: { $reason }
missing = { $n ->
    [one] { $n } fält saknas
   *[other] { $n } fält saknas
}
revert = Ångra
save = Spara

## Settings
settings = Inställningar
restore-defaults = Återställ standard
apply-at-once = Ändringar gäller direkt
sec-appearance = Utseende
s-theme = Tema
theme-system = System
theme-light = Ljust
theme-dark = Mörkt
theme-rosegold = Rosa
theme-gold = Guld
s-text-size = Textstorlek
size-small = Liten
size-normal = Normal
size-large = Stor
s-language = Språk
lang-system = System ({ $name })
sec-updates = Uppdateringar
s-check = Kontrollera
upd-launch = Vid start
upd-daily = Dagligen
upd-weekly = Varje vecka
upd-never = Aldrig
upd-note = Läser versionslistan på github.com; skickar inget om dig eller dina böcker. En nyare version installeras bara när du ber om det, och bara om dess signatur håller: Uppdatera och starta om sätter den i appens ställe; där appens mapp inte går att skriva i sparar Ladda ner den i Hämtade filer. Enligt den här versionen: en testversion följer Beta, en utgåva följer Stable.
upd-store = Den här appen kommer från Microsoft Store, som installerar dess uppdateringar. ePubLift söker inte efter dem själv.
s-channel = Kanal
upd-ch-build = Enligt den här versionen
upd-ch-stable = Stable
upd-ch-beta = Beta
upd-check-now = Kontrollera nu
upd-checking = Kontrollerar…
upd-newest = { $version } är den senaste versionen.
upd-failed = Kunde inte kontrollera: { $reason }
upd-available = ePubLift { $version } har kommit
upd-beta = beta
upd-notes = Nyheter
upd-download = Ladda ner
upd-install = Uppdatera och starta om
upd-installing = Uppdaterar…
upd-install-failed = Kunde inte ersätta appen ({ $reason }); sparad i Hämtade filer: { $file }
upd-restart = ePubLift har uppdaterats. Avsluta och öppna den igen.
upd-move-app = Flytta ePubLift till Program för att uppdatera den på plats.
upd-page = Versionssida
upd-later = Senare
upd-skip = Hoppa över den här versionen
upd-close = Stäng
upd-downloading = Laddar ner…
upd-downloaded = Nedladdad: { $file }
upd-dl-failed = Kunde inte ladda ner: { $reason }
upd-bad-sig = Nedladdningens signatur håller inte; den sparades inte.
upd-no-file = Den här versionen har ännu ingen signerad fil för den här datorn; versionssidan har den.
upd-replace = Avsluta ePubLift och ersätt den med den nya.
upd-no-notes = Den här versionen har inga anteckningar.
sec-processing = Bearbetning
s-cores = Kärnor
cores-note = Massarbete använder som standard alla kärnor utom två.
sec-output = Utdata
s-save-to = Spara i
save-next = Bredvid boken
save-folder = Den här mappen
s-folder = Mapp
s-file-name = Filnamn
name-keep = Som filen
name-title-author = Titel - Författare
name-author-title = Författare - Titel
name-isbn = Sist i namnet
s-ascii = ASCII-namn
name-example = Exempel: { $file }
choose = Välj…
s-target = Mål
s-image-format = Bildformat
s-quality = Bildkvalitet
s-compression = Komprimering
comp-balanced = Balanserad
comp-smallest = Minst (långsam)
comp-smallest-note = De minsta filerna, med en mycket längre kodning: för AVIF ungefär sju gånger så lång, minuter för en bok med många bilder. Bildkvaliteten är densamma. Optimera visar hur långt det har kommit, och Stoppa avslutar utan att skriva något.
s-fonts = Typsnitt
fonts-cut = Beskär efter boken
fonts-cut-note = Varje inbäddat typsnitt behåller bara de tecken boken använder. Ett typsnitt som skulle rita boken annorlunda, eller vars licens förbjuder det, lämnas som det är. Vissa typsnittslicenser förbjuder att typsnittet ändras.
img-keep = Behåll som de är
opt-34-note = EPUB 3.4 är ett utkast: experimentellt, och inte alla läsare stöder det ännu.
sec-metadata = Metadata
s-on-save = Vid sparande
msave-keep = Behåll originalet
msave-over = Skriv över originalet
s-open-library = Open Library
s-google-books = Google Books
look-up = Sök saknade fält
s-api-key = API-nyckel
api-key-hint = Valfri, för fler förfrågningar
sec-ocr = Textigenkänning (OCR)
s-models = Modeller
models-ready = Nedladdade · { $mb } MB
delete-models = Ta bort modeller

## Save
save-done = Sparad som { $file }
save-updated = Uppdaterade { $file }
save-over-note = Spara skriver över originalet
save-over-name = Spara skriver över originalet och döper det till { $file }
save-renamed = Omdöpt: { $file }
save-nothing = Inget att spara: inget fält har ändrats
save-required = { $field } får inte vara tomt: EPUB kräver det
save-removes = Spara tar bort ur boken: { $fields }
save-bad-isbn = Inte sparad: ISBN är inte giltigt
save-isbn-digit = Inte sparat: ISBN:ets sista siffra stämmer inte med de andra; med de här siffrorna borde det sluta på { $digit }
save-isbn-uid = Inte sparad: ISBN är också bokens identifierare. Välj en annan Identifierare och spara, rensa sedan ISBN.
save-bad-series = Inte sparad: seriens nummer måste vara ett tal (4, 2.5, 1-6) och behöver ett serienamn
save-bad-cover = Inte sparad: omslaget måste vara JPEG eller PNG på högst 10 MB
save-worse = Inte sparad: resultatet hade fler fel än boken
save-failed = Inte sparad: { $reason }
cover-new = Nytt omslag: { $file } · { $kb } KB
folder-none = Ingen mapp vald

## Report
all-findings = Alla anmärkningar ({ $n })
save-report = Spara rapport…
filter-all = Alla
filter-errors = Fel
filter-warnings = Varningar
report-saved = Rapporten sparad som { $file }
more-kinds = { $n ->
    [one] + { $n } sort till
   *[other] + { $n } sorter till
}

## Table
search-hint = Sök
search-clear = Rensa sökningen
shown = { $shown } av { $total } visas

## Book actions
reveal-finder = Visa i Finder
reveal-folder = Visa i mapp
revalidate = Validera igen
move-to-trash = Flytta till papperskorgen
move-to-bin = Flytta till papperskorgen
trashed = { $file } flyttad till papperskorgen
binned = { $file } flyttad till papperskorgen
undo = Ångra
trash-failed = Inte flyttad: { $reason }
put-back-failed = Inte återlagd: { $reason }
open-in-metadata = Öppna i Metadata

## Validation profile
sec-validation = Validering
s-profile = Profil
profile-none = Standard
profile-dict = Ordbok
profile-edupub = EDUPUB
profile-idx = Register
profile-preview = Förhandsvisning
profile-note = Kontrollerar även böcker skrivna enligt en tilläggsspecifikation till EPUB. De flesta böcker behöver Standard.
profile-on = Profil: { $name }

## Next step
go-repair = Fortsätt i Reparera
missing-fields = Saknas: { $fields }

## Unique identifier
uid-none = Ingen
uid-new-isbn = Skapa en ny från ISBN
uid-new-short = Ny:
uid-new-random = Skapa en ny slumpmässig (vid sparande)

## Library
summary-checked = { $n ->
    [one] Kontrollerade { $new } ny och { $changed } ändrad bok
   *[other] Kontrollerade { $new } nya och { $changed } ändrade böcker
}
summary-moved = { $n } flyttade
summary-gone = { $n } finns inte längre här
up-to-date = { $total ->
    [one] Aktuellt · { $total } bok
   *[other] Aktuellt · { $total } böcker
}
rules-changed = Reglerna har ändrats (epubveri { $version }): kontrollera alla { $n } böcker igen? Cirka { $secs } s
recheck-all = Kontrollera igen
later = Senare

## Repair (texts shared with the web page)
rep-working = Arbetar…
rep-h-nothing = Inget att reparera automatiskt
rep-h-nothing-valid = Inget att reparera
rep-nothing = Den här boken har problem, men inget har en lösning som säkert är rätt — en människa måste avgöra. Kör Validera för att se dem.
rep-nothing-valid = Den här EPUB:en klarar redan valideringen. ✓
rep-plan = Tillgängliga lagningar: { $n } — säkra: { $s }, ditt val: { $d }.
rep-select-all = Välj alla
rep-select-safe = Bara säkra
rep-apply = Tillämpa valda lagningar ({ $n })
rep-tier-safe = Säker
rep-tier-decide = Ditt val
rep-out-applied = Lagad
rep-out-skipped = Överhoppad
rep-out-reverted = Ångrad
rep-reverted-for = Ångrades automatiskt: den lade till en anmärkning { $f }.
rep-none-applied = Ingen lagning tillämpades, så boken är oförändrad.
rep-valid = Den reparerade boken klarar valideringen.
rep-revealed = Anmärkningar som alltid fanns i boken dök upp: { $n }. En lagning lät validatorn kontrollera en del av den för första gången.
rep-again = Hitta fler lagningar →
tile-fatal = Kritiska
rep-planning = Letar efter lagningar…
rep-not-valid = Det finns kvar problem som en människa måste avgöra: Validera listar dem.
rep-start-hint = Eller välj en bok med fel i Bibliotek och byt till Reparera.

## Optimize
open-in-optimize = Öppna i Optimera
open-in-ereader = Öppna i Läsplatta
go-optimize = Fortsätt i Optimera
go-metadata = Fortsätt i Metadata
tile-size = Storlek
tile-size-after = Efter
tile-change = Ändring
opt-blocked-h = Inte optimerad än
opt-blocked-repair = Den här boken har { $n } fel. En bok med fel optimeras inte: konverteringen kan göra den sämre. Reparera den först.
opt-blocked-meta = Den här boken har { $n } fel och dess grundläggande metadata är ofullständiga. Komplettera metadata först och reparera den sedan: en bok med fel optimeras inte, eftersom konverteringen kan göra den sämre.
opt-copy-note = Inget skrivs förrän du sparar; då som en ny fil, och originalet behålls.
opt-over-note = Inget skrivs förrän du sparar; då över originalet.
opt-warnings = Den har { $n } varningar: de hindrar inte optimeringen.
opt-missing = Metadata saknas: { $fields }. Optimera kan inte lägga till dem; Metadata kan.
opt-settings = Ändra i Inställningar
opt-checking = Kontrollerar boken…
opt-working = Optimerar…
opt-images = { $n } av { $total } bilder konverterade
opt-stop = Stoppa
opt-stopped = Stoppat. Inget skrevs.
opt-images-progress = bilder: { $n } av { $total }
opt-warnings-after = { $n } varningar kvar
opt-worse = Inte sparad: den optimerade boken skulle ha haft { $n } fel.
opt-start-hint = Eller välj en giltig bok i Bibliotek och välj Optimera.
why-h = Varför storleken ändrades
why-images = Bilder: { $n } av { $total } konverterade
why-images-kept = Bilder, behållna som de är och packade igen
why-added = Filer som EPUB 3 kräver: { $files }
why-removed = Filer som inte längre behövs: { $files }
why-changed = Text-, stil- och paketfiler uppgraderade till EPUB 3
why-changed-kobo = Textfiler med Kobos sid- och statistikmärkning, uppgraderade till EPUB 3
why-packaging = Oförändrade filer, komprimerade igen
save-copy = Spara som kopia
cancel = Avbryt
preview-ready = Inte sparad än: spara eller avbryt
opt-nothing-h = Den här boken är redan optimerad
opt-nothing = Med de nuvarande inställningarna skulle inget i den ändras; det finns inget att spara.

## About
about = Om
about-back = Tillbaka
rp-title = Rapportera ett problem
rp-intro = Berätta vad du gjorde och vad som gick fel. Därunder finns allt som följer med din anteckning: appens version, ditt system, inställningarna som påverkar resultatet, den öppna bokens uppbyggnad (aldrig dess text) och felen som visats sedan appen startade. Inget lämnar din dator förrän du öppnar det på GitHub eller kopierar det.
rp-crash = ePubLift stängdes oväntat förra gången. En rapport hjälper oss att rätta det; detaljerna om kraschen finns nedan.
rp-note = Din anteckning
rp-note-hint = Vad gjorde du, och vad hände?
rp-with-name = Ta med bokens filnamn
rp-sent = Det här skickas
rp-github = Öppna på GitHub
rp-copy = Kopiera
rp-copied = Kopierat. Klistra in det på MobileRead eller i ett mejl.
rp-public = En rapport på GitHub är offentlig.
about-desktop = Skrivbord
about-what = En EPUB-verktygslåda för läsare och förlag, skriven i Rust: validera, komplettera metadata, reparera och optimera dina böcker.
about-license = ePubLift är fri programvara: du får sprida den och/eller ändra den enligt villkoren i GNU Affero General Public License, version 3 eller (om du så vill) någon senare version. Den levereras HELT UTAN GARANTI.
about-license-text = Licenstext
about-third-party = Tredjepartslicenser
about-third-party-n = Tredjepartslicenser ({ $n })
about-source = Källkod
about-privacy-h = Integritet
about-privacy = ePubLift arbetar på den här datorn; dina böcker laddas aldrig upp. Bara två saker går ut på nätet: uppdateringskontrollen frågar github.com om det finns en nyare version; Fyll i skickar en boks ISBN till Open Library eller Google Books när du ber om det. Ingen av dem skickar dina böcker.
about-privacy-store = ePubLift arbetar på den här datorn; dina böcker laddas aldrig upp. Bara en sak går ut på nätet: Fyll i skickar en boks ISBN till Open Library eller Google Books när du ber om det. Dina böcker skickas inte. Microsoft Store uppdaterar appen.
about-support-h = Stöd ePubLift
about-support = ePubLift är gratis och förblir gratis, utan reklam eller spårning. Om den hjälper dig kan du stödja utvecklingen.

## eReader
ere-run = Förbered för Kobo
ere-note = Gör en Kobo-kopia (.kepub.epub) med Kobos sid- och lässtatistikmärkning; själva boken behålls. Inget skrivs förrän du sparar.
ere-blocked-h = Inte redo för en läsplatta än
ere-blocked-repair = Den här boken har { $n } fel. En bok med fel konverteras inte för en läsplatta: konverteringen kan göra den sämre. Reparera den först.
ere-blocked-meta = Den här boken har { $n } fel och dess grundläggande metadata är ofullständiga. Komplettera metadata först och reparera den sedan: en bok med fel konverteras inte för en läsplatta.
ere-missing = Metadata saknas: { $fields }. Det visas tomt i läsarens bibliotek; Metadata kan lägga till det.
ere-worse = Inte sparad: Kobo-kopian skulle ha haft { $n } fel.
ere-working = Förbereder Kobo-kopian…
kobo-webp-note = Kobo visar WebP-bilder bara med WebP-tillägget installerat; utan det är de tomma. Behåll dem som de är om inte din Kobo har det.
s-book-styles = Bokens stilar
kobo-styles-kept = Bevarade
kobo-styles-kepubify = Som kepubify
img-jpeg-note = WebP-, AVIF- och JPEG XL-bilder blir JPEG (PNG om förlustfria eller genomskinliga); JPEG- och PNG-bilder behålls som de är. Boken kan bli större.
ere-start-hint = Eller välj en giltig bok i Bibliotek och välj Läsplatta.
opt-errors-stay = Den här boken har { $n } fel som Reparera inte kan rätta: bara en människa kan. Optimera rättar dem inte och de blir kvar i boken; resultatet sparas bara om ingen sorts fel ökar.
ere-errors-stay = Den här boken har { $n } fel som Reparera inte kan rätta: bara en människa kan. Kobo-kopian behåller dem; den sparas bara om ingen sorts fel ökar.
opt-run-anyway = Optimera ändå
ere-run-anyway = Förbered för Kobo ändå
opt-errors-left = { $n } fel kvar, alla fanns redan i boken
opt-alt-revealed = EPUB 3 kräver en alternativtext på { $n } bilder, något EPUB 2 inte kontrollerade
opt-rose = Inte sparad: optimeringen skulle ha lagt till fel av dessa sorter: { $kinds }
ere-rose = Inte sparad: Kobo-kopian skulle ha lagt till fel av dessa sorter: { $kinds }
arc-archive = Arkivera
open-archive = Öppna arkiv…
arc-empty-restore = Öppna ett .eparc-arkiv
arc-start-hint-archive = Boken packas i ett mindre .eparc-arkiv; själva boken rörs inte.
arc-start-hint-restore = Boken i ett .eparc-arkiv lämnas tillbaka som EPUB, och varje fil kontrolleras mot arkivet.
arc-note-archive = Inget skrivs förrän du sparar. Innan arkivet erbjuds öppnas det igen här och varje fil jämförs med bokens.
arc-note-restore = Inget skrivs förrän du sparar. Varje fil kontrolleras mot kontrollsumman som arkivet sparade.
arc-verified-archive = Öppnat igen för kontroll: alla { $n } filer i boken kom tillbaka byte för byte.
arc-verified-restore = Alla { $n } filer stämde med arkivets kontrollsummor.
arc-content-exact = Innehållet är detsamma; .epub-behållaren skrivs på nytt, så filen som helhet är kanske inte identisk.
arc-restored-valid = Den återställda boken klarar valideringen.
arc-restored-errors = Den återställda boken har { $n } fel; den hade dem när den arkiverades.
arc-working-archive = Arkiverar och kontrollerar…
arc-working-restore = Återställer…
open-in-archive = Öppna i Arkivera
arc-drop-restore = Släpp ett .eparc-arkiv här
about-engines-h = Motorer
eng-epubveri = Validator: kontrollerar boken mot EPUB-specifikationen
eng-epubsana = Reparatör: föreslår lagningar och tillämpar dem du väljer
eng-imagoverto = Bilder: konverterar dem och behåller originalet när det är bättre
eng-kepubverto = Kobo: förbereder läsplattekopian (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Avbryt
ok = OK
bat-key = { $n ->
    [one] Reparera den här boken
   *[other] Reparera de här { $n } böckerna
}
bat-ask = { $n ->
    [one] Reparera 1 bok på plats? Originalet flyttas till { $folder }
   *[other] Reparera { $n } böcker på plats? Originalen flyttas till { $folder }
}
bat-go = Säkra lagningar
bat-go-all = Alla lagningar
bat-running = Reparerar { $done } av { $total }…
bat-repaired = { $n ->
    [one] 1 bok reparerad
   *[other] { $n } böcker reparerade
}
bat-left = { $n } har fortfarande fel
bat-untouched = { $n } behöver ett beslut i Reparera
bat-unchanged = { $n } hade inget att laga
bat-failed = { $n } misslyckades: { $reason }
bat-stopped = stoppad
bat-show = Visa originalen
bat-undone = { $n ->
    [one] 1 original återlagt
   *[other] { $n } original återlagda
}
organize = Ordna efter författare
org-reading = Läser författare: { $done } av { $total }
org-plan = { $n ->
    [one] 1 bok
   *[other] { $n } böcker
} i { $folders ->
    [one] 1 författarmapp
   *[other] { $folders } författarmappar
}
org-in-place = { $n } redan på plats
org-no-author = { $n } utan författare stannar kvar
org-nothing = Varje bok ligger i sin författares mapp
org-go = { $n ->
    [one] Flytta 1 bok
   *[other] Flytta { $n } böcker
}
org-moving = Flyttar böcker…
org-moved = { $n ->
    [one] 1 bok flyttad
   *[other] { $n } böcker flyttade
}
org-failed = { $n } inte flyttade: { $reason }
org-undone = { $n ->
    [one] 1 bok flyttad tillbaka
   *[other] { $n } böcker flyttade tillbaka
}
org-style-name = Förnamn Efternamn
org-style-sort = Efternamn, Förnamn
col-folder = Mapp
col-file = Fil
col-now-in = Nu i

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Byt namn
bulk-edit-key = Redigera metadata
bulk-scope-chosen = { $n ->
    [one] Den valda boken
   *[other] De { $n } valda böckerna
}
bulk-scope-shown = { $n ->
    [one] Boken som visas
   *[other] De { $n } böckerna som visas
}
bulk-scope-all = Inget valt: alla { $n } böcker som visas
tick-row = Välj den här boken; med Skift även böckerna däremellan
tick-all = Välj varje bok som visas
tick-none = Rensa valet
chosen-count = { $n } valda
bulk-rename-menu = { $n ->
    [one] Byt namn…
   *[other] Byt namn på { $n } böcker…
}
bulk-edit-menu = { $n ->
    [one] Redigera metadata för 1 bok…
   *[other] Redigera metadata för { $n } böcker…
}
bulk-reading = Läser metadata: { $done } av { $total }
bulk-by-title = Titel - Författare
bulk-by-author = Författare - Titel
bulk-rename-plan = { $n ->
    [one] 1 nytt namn
   *[other] { $n } nya namn
}
bulk-same-name = { $n } heter redan så
bulk-no-title = { $n } utan titel behåller sina namn
bulk-unreadable = { $n } gick inte att läsa
bulk-rename-nothing = Varje bok heter redan så
bulk-rename-go = { $n ->
    [one] Byt namn på 1 bok
   *[other] Byt namn på { $n } böcker
}
bulk-form = { $n ->
    [one] Redigera 1 bok
   *[other] Redigera { $n } böcker
}
bulk-form-hint = { $n ->
    [one] Ändra de här fälten i boken. Ett fält som står på Behåll förblir som det är.
   *[other] Ändra de här fälten i alla { $n } böcker. Ett fält som står på Behåll förblir som varje bok har det.
}
bulk-keep = Behåll
bulk-set = Sätt till
bulk-clear = Rensa
bulk-number = Numrera från
bulk-add = Lägg till
bulk-remove = Ta bort
bulk-replace = Ersätt med
f-series-number = Nummer i serien
bulk-hint-list = Skilj med ;
bulk-hint-language = t.ex. en, sv, pt-BR
bulk-rename-too = Byt även filnamn
bulk-preview = Förhandsvisa
bulk-back = Tillbaka
bulk-empty = Ett fält som sätts till ett värde behöver ett
bulk-bad-number = Seriens startnummer måste vara ett heltal
bulk-bad-language = Språket är ingen språktagg (en, sv, pt-BR)
bulk-nothing-chosen = Välj ett fält att ändra, eller Byt även filnamn
bulk-file-name = Filnamn
bulk-change = { $n ->
    [one] 1 bok ändras
   *[other] { $n } böcker ändras
}
bulk-same = { $n } har redan de här värdena
bulk-refused-n = { $n } överhoppade
bulk-refused = överhoppad
bulk-refused-required = överhoppad: en bok behöver titel och språk
bulk-refused-series = överhoppad: ett nummer behöver ett serienamn
bulk-nothing = Inget att ändra
bulk-backup = originalen flyttas till { $folder }
bulk-save = { $n ->
    [one] Spara 1 bok
   *[other] Spara { $n } böcker
}
bulk-saving = Sparar { $done } av { $total }…
bulk-saved = { $n ->
    [one] 1 bok sparad
   *[other] { $n } böcker sparade
}
bulk-renamed = { $n } omdöpta
bulk-worse = { $n } behölls som de var: sparande skulle lägga till fel
bulk-undone = { $n ->
    [one] 1 bok återlagd
   *[other] { $n } böcker återlagda
}
col-new-name = Nytt namn
col-now = Nu
col-book = Bok
col-field = Fält
col-new = Nytt
