# ePubLift desktop — Nederlands. Zelfde id's als en.ftl.
# Let op: "Repareren" (Repair) en "Herstellen" (Restore) zijn twee modi.

app-title = ePubLift

## Modi
mode-validate = Valideren
mode-library = Bibliotheek
mode-repair = Repareren
mode-metadata = Metadata
mode-optimize = Optimaliseren
mode-ereader = E-reader
mode-archive = Archief
mode-restore = Herstellen
mode-import = EPUB maken
nav-modes = Modi
nav-settings = Instellingen
coming-soon = Komt in een latere versie

## Valideren
choose-folder = Map kiezen…
validate = Valideren
stop = Stoppen
no-folder = Geen map
lib-hint = { $n ->
    [one] · { $n } boek · sleep hier een map neer
   *[other] · { $n } boeken · sleep hier een map neer
}
check-all = Alles controleren
lib-start = Kies de map met je boeken
lib-start-hint = Je bibliotheek is een map met EPUB-boeken. ePubLift onthoudt ze en controleert alleen opnieuw wat verandert. De boeken blijven waar ze zijn.
tile-ready = Klaar
tile-problems = Problemen
tile-repair = Reparatie
repair-auto = Auto
repair-manual = Handmatig
repair-auto-tip = Repareren kan in deze boeken iets herstellen.
next-by-hand = Handmatig herstel
by-hand-tip = Geen automatische correctie: een mens moet beslissen. De lijst met bevindingen toont wat er mis is.
col-author = Auteur
col-lang = Taal
col-next = Volgende stap
col-done = Gedaan
done-repaired = Gerepareerd
done-optimized = Geoptimaliseerd
done-metadata = Bewerkt
tile-books = Boeken
tile-warnings = Waarschuwingen
tile-errors = Fouten
progress-ready = Gereed
progress-checking = Controleren: { $done } van { $total }
progress-done = { $total ->
    [one] Klaar · { $total } boek in { $secs } s
   *[other] Klaar · { $total } boeken in { $secs } s
}
col-title = Titel
col-format = Formaat
col-size = Grootte
status-valid = Geldig
status-warnings = Waarschuwingen
status-errors = Fouten
status-unreadable = Onleesbaar
status-checking = Controleren
status-not-checked = Niet gecontroleerd
sev-fatal = FATAAL
sev-error = FOUT
sev-warning = WAARSCH.
detail-counts = · { $errors ->
    [one] { $errors } fout
   *[other] { $errors } fouten
}, { $warnings ->
    [one] { $warnings } waarschuwing
   *[other] { $warnings } waarschuwingen
} · { $ms } ms
detail-none = Geen bevindingen.
detail-empty = Kies een boek om de bevindingen te zien.
open-in-repair = Openen in Repareren
size-mb = { $mb } MB
val-empty = Open een boek of sleep het hierheen
val-hint = · sleep een ander boek hierheen om dat te controleren
val-start-hint = Valideren controleert één boek en bewaart niets. Wil je boeken bewaren en hun problemen altijd kunnen zien, zet ze dan in je bibliotheek.
val-many = { $n ->
    [one] { $n } item neergezet: Valideren controleert één boek tegelijk.
   *[other] { $n } items neergezet: Valideren controleert één boek tegelijk.
}
val-next = Volgende stap: { $mode }
open-in-library = Openen in Bibliotheek
check-first = Het eerste controleren
tile-epub = EPUB
tile-missing = Ontbrekende metadata
copy-to-library = Naar bibliotheek kopiëren
in-library = In bibliotheek
choose-library = Bibliotheekmap kiezen…
copied-to-library = Naar de bibliotheek gekopieerd als { $file }
library-note = Boeken in je bibliotheek worden opnieuw gecontroleerd zodra ze veranderen.

## Metadata
open-book = Boek openen…
prev-book = Vorig boek
next-book = Volgend boek
step-unsaved = Wijzigingen nog niet opgeslagen: sla ze eerst op of zet ze terug
meta-empty = Open een boek of kies er een in Bibliotheek
meta-drop = Sleep hier een EPUB
meta-pick-validate = Kiezen in Bibliotheek
meta-start-hint = Of klik in Bibliotheek met rechts op een boek en kies Openen in Metadata. Het daar gekozen boek opent als je naar Metadata gaat.
meta-file = · EPUB { $version } · { $mb } MB
no-cover = Geen omslag
replace-cover = Omslag vervangen…
f-title = Titel
f-subtitle = Ondertitel
subtitle-epub3 = Alleen EPUB 3
f-author = Auteur
f-translator = Vertaling
f-editor = Redactie
f-illustrator = Illustraties
f-sort-as = Sorteren als
f-language = Taal
blang-none = Niet opgegeven
blang-use = „{ $tag }” gebruiken
f-published = Verschenen
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = januari februari maart april mei juni juli augustus september oktober november december
cal-months-day = { cal-months }
cal-weekdays = ma di wo do vr za zo
date-day = { $d } { $month } { $y }
date-month = { $month } { $y }
date-none = Niet opgegeven
date-year = Alleen jaar
date-month-only = Alleen maand
date-clear = Wissen
f-publisher = Uitgever
f-series = Reeks
f-isbn = ISBN
f-identifier = Identificatie
f-subjects = Onderwerpen
f-description = Beschrijving
desc-rich-note = Getoond als platte tekst: bij bewerken verdwijnen cursief, vet en links
fill-gaps = Aanvullen uit Open Library
fill-gaps-google = Lege velden vullen uit Google Books
enrich-busy = ISBN { $isbn } wordt opgezocht…
enrich-no-isbn = Voer eerst een geldig ISBN in: er wordt op ISBN gezocht
enrich-isbn-digit = Het laatste cijfer van het ISBN past niet bij de andere: met deze cijfers zou het op { $digit } moeten eindigen
enrich-off = Open Library en Google Books staan uit in Instellingen
enrich-done = Gevuld uit { $provider }: { $fields }. Controleer en sla op.
enrich-nothing = { $provider }: niets voor de lege velden
enrich-lang = enkele velden overgeslagen: de gevonden editie is in een andere taal
enrich-failed = Opzoeken mislukt: { $reason }
missing = { $n ->
    [one] { $n } veld ontbreekt
   *[other] { $n } velden ontbreken
}
revert = Terugzetten
save = Opslaan

## Instellingen
settings = Instellingen
restore-defaults = Standaard herstellen
apply-at-once = Wijzigingen gelden direct
sec-appearance = Weergave
s-theme = Thema
theme-system = Systeem
theme-light = Licht
theme-dark = Donker
theme-rosegold = Rosé
theme-gold = Goud
s-text-size = Tekstgrootte
size-small = Klein
size-normal = Normaal
size-large = Groot
s-language = Taal
lang-system = Systeem ({ $name })
sec-updates = Updates
s-check = Controleren
upd-launch = Bij opstarten
upd-daily = Dagelijks
upd-weekly = Wekelijks
upd-never = Nooit
upd-note = Leest de versielijst op github.com; stuurt niets over u of uw boeken. Een nieuwe versie wordt alleen geïnstalleerd als u erom vraagt, en alleen als de handtekening klopt: Bijwerken en herstarten zet hem op de plaats van de app; als de map van de app niet beschrijfbaar is, zet Downloaden hem in Downloads. Volgens deze versie: een testversie volgt Bèta, een uitgave volgt Stabiel.
upd-store = Deze app komt uit de Microsoft Store, die de updates installeert. ePubLift zoekt er zelf niet naar.
s-channel = Kanaal
upd-ch-build = Volgens deze versie
upd-ch-stable = Stabiel
upd-ch-beta = Bèta
upd-check-now = Nu controleren
upd-checking = Controleren…
upd-newest = { $version } is de nieuwste versie.
upd-failed = Controleren mislukt: { $reason }
upd-available = ePubLift { $version } is uit
upd-beta = bèta
upd-notes = Wat is er nieuw
upd-download = Downloaden
upd-install = Bijwerken en herstarten
upd-installing = Bijwerken…
upd-install-failed = De app kon niet worden vervangen ({ $reason }); bewaard in Downloads: { $file }
upd-restart = ePubLift is bijgewerkt. Sluit het af en open het opnieuw.
upd-move-app = Zet ePubLift in Programma's om het ter plekke bij te werken.
upd-page = Versiepagina
upd-later = Later
upd-skip = Deze versie overslaan
upd-close = Sluiten
upd-downloading = Downloaden…
upd-downloaded = Gedownload: { $file }
upd-dl-failed = Downloaden mislukt: { $reason }
upd-bad-sig = De handtekening van de download klopt niet; hij is niet bewaard.
upd-no-file = Deze versie heeft nog geen ondertekend bestand voor deze computer; de versiepagina heeft het.
upd-replace = Sluit ePubLift af en vervang het door de nieuwe.
upd-no-notes = Deze versie heeft geen notities.
sec-processing = Verwerking
s-cores = Kernen
cores-note = Werk in bulk gebruikt standaard alle kernen op twee na.
sec-output = Uitvoer
s-save-to = Opslaan in
save-next = Naast het boek
save-folder = Deze map
s-folder = Map
s-file-name = Bestandsnaam
name-keep = Zoals het bestand
name-title-author = Titel - Auteur
name-author-title = Auteur - Titel
name-isbn = Aan het eind van de naam
s-ascii = ASCII-namen
name-example = Voorbeeld: { $file }
choose = Kiezen…
s-target = Doel
s-image-format = Beeldformaat
s-quality = Beeldkwaliteit
s-compression = Compressie
comp-balanced = Gebalanceerd
comp-smallest = Kleinst (traag)
comp-smallest-note = De kleinste bestanden, met een veel langere codering: voor AVIF ongeveer zeven keer zo lang, minuten voor een boek met veel afbeeldingen. De beeldkwaliteit blijft gelijk. Optimaliseren toont de voortgang, en Stoppen beëindigt het zonder iets te schrijven.
s-fonts = Lettertypen
fonts-cut = Inkorten tot het boek
fonts-cut-note = Elk ingesloten lettertype houdt alleen de tekens die het boek gebruikt. Een lettertype dat het boek anders zou weergeven, of waarvan de licentie het verbiedt, blijft zoals het is. Sommige lettertypelicenties verbieden het wijzigen van het lettertype.
img-keep = Ongewijzigd laten
opt-34-note = EPUB 3.4 is een concept: experimenteel, nog niet elke lezer ondersteunt het.
sec-metadata = Metadata
s-on-save = Bij opslaan
msave-keep = Origineel behouden
msave-over = Origineel overschrijven
s-open-library = Open Library
s-google-books = Google Books
look-up = Ontbrekende velden opzoeken
s-api-key = API-sleutel
api-key-hint = Optioneel, voor meer verzoeken
sec-ocr = Tekstherkenning (OCR)
s-models = Modellen
models-ready = Gedownload · { $mb } MB
delete-models = Modellen verwijderen

## Save
save-done = Opgeslagen als { $file }
save-updated = { $file } bijgewerkt
save-over-note = Opslaan overschrijft het origineel
save-over-name = Opslaan overschrijft het origineel, nieuwe naam: { $file }
save-renamed = Hernoemd: { $file }
save-nothing = Niets op te slaan: er is geen veld gewijzigd
save-required = { $field } mag niet leeg zijn: EPUB vereist dit
save-removes = Opslaan verwijdert uit het boek: { $fields }
save-bad-isbn = Niet opgeslagen: het ISBN is ongeldig
save-isbn-digit = Niet opgeslagen: het laatste cijfer van het ISBN past niet bij de andere; met deze cijfers zou het op { $digit } moeten eindigen
save-isbn-uid = Niet opgeslagen: het ISBN is ook de identificatie van het boek. Kies een andere identificatie, sla op en wis daarna het ISBN.
save-bad-series = Niet opgeslagen: het reeksnummer moet een getal zijn (4, 2.5, 1-6) en vraagt een reeksnaam
save-bad-cover = Niet opgeslagen: de omslag moet een JPEG of PNG van hoogstens 10 MB zijn
save-worse = Niet opgeslagen: het resultaat had meer fouten dan het boek
save-failed = Niet opgeslagen: { $reason }
cover-new = Nieuwe omslag: { $file } · { $kb } KB
folder-none = Geen map gekozen

## Report
all-findings = Alle bevindingen ({ $n })
save-report = Rapport opslaan…
filter-all = Alles
filter-errors = Fouten
filter-warnings = Waarschuwingen
report-saved = Rapport opgeslagen als { $file }
more-kinds = { $n ->
    [one] + nog { $n } soort
   *[other] + nog { $n } soorten
}

## Table
search-hint = Zoeken
search-clear = Zoekveld wissen
shown = { $shown } van { $total } getoond

## Book actions
reveal-finder = Toon in Finder
reveal-folder = Toon in map
revalidate = Opnieuw valideren
move-to-trash = Verplaats naar prullenmand
move-to-bin = Verplaatsen naar Prullenbak
trashed = { $file } naar de prullenmand verplaatst
binned = { $file } naar de Prullenbak verplaatst
undo = Ongedaan maken
trash-failed = Niet verplaatst: { $reason }
put-back-failed = Niet teruggezet: { $reason }
open-in-metadata = Openen in Metadata

## Validation profile
sec-validation = Validatie
s-profile = Profiel
profile-none = Standaard
profile-dict = Woordenboek
profile-edupub = EDUPUB
profile-idx = Register
profile-preview = Voorbeeld
profile-note = Controleert ook boeken die volgens een EPUB-uitbreidingsspecificatie zijn gemaakt. De meeste boeken hebben Standaard nodig.
profile-on = Profiel: { $name }

## Next step
go-repair = Verder in Repareren
missing-fields = Ontbreekt: { $fields }

## Unique identifier
uid-none = Geen
uid-new-isbn = Nieuwe maken uit het ISBN
uid-new-short = Nieuw:
uid-new-random = Nieuwe willekeurige maken (bij opslaan)

## Library
summary-checked = { $new } nieuwe en { $changed } gewijzigde gecontroleerd
summary-moved = { $n } verplaatst
summary-gone = { $n } niet meer aanwezig
up-to-date = Bijgewerkt · { $total } boeken
rules-changed = Regels gewijzigd (epubveri { $version }): alle { $n } boeken opnieuw controleren? Ongeveer { $secs } s
recheck-all = Opnieuw controleren
later = Later

## Repair (texts shared with the web page)
rep-working = Bezig…
rep-h-nothing = Niets automatisch te repareren
rep-h-nothing-valid = Niets te repareren
rep-nothing = Dit boek heeft problemen, maar voor geen enkel is er een correctie die zeker juist is — een mens moet beslissen. Voer Valideren uit om ze te zien.
rep-nothing-valid = Deze EPUB slaagt al voor de validatie. ✓
rep-plan = Beschikbare correcties: { $n } — veilig: { $s }, jouw keuze: { $d }.
rep-select-all = Alles selecteren
rep-select-safe = Alleen veilige
rep-apply = Geselecteerde toepassen ({ $n })
rep-tier-safe = Veilig
rep-tier-decide = Jouw keuze
rep-out-applied = Gerepareerd
rep-out-skipped = Overgeslagen
rep-out-reverted = Teruggedraaid
rep-reverted-for = Automatisch teruggedraaid: ze voegde een { $f }-melding toe.
rep-none-applied = Er is geen correctie toegepast; het boek is ongewijzigd.
rep-valid = Het gerepareerde boek slaagt voor de validatie.
rep-revealed = Er verschenen meldingen die altijd al in het boek zaten: { $n }. Een correctie liet de validator een deel voor het eerst controleren.
rep-again = Meer correcties zoeken →
tile-fatal = Fataal
rep-planning = Reparaties zoeken…
rep-not-valid = Er blijven problemen over waarover een mens moet beslissen: Valideren toont ze.
rep-start-hint = Of kies in Bibliotheek een boek met fouten en ga naar Repareren.

## Optimize
open-in-optimize = Openen in Optimaliseren
open-in-ereader = Openen in E-reader
go-optimize = Verder in Optimaliseren
go-metadata = Verder in Metadata
tile-size = Grootte
tile-size-after = Na
tile-change = Verschil
opt-blocked-h = Nog niet te optimaliseren
opt-blocked-repair = Dit boek heeft { $n } fouten. Een boek met fouten wordt niet geoptimaliseerd: omzetten kan het erger maken. Repareer het eerst.
opt-blocked-meta = Dit boek heeft { $n } fouten en de kernmetadata zijn onvolledig. Vul eerst de metadata aan en repareer het dan: een boek met fouten wordt niet geoptimaliseerd, omzetten kan het erger maken.
opt-copy-note = Er wordt niets geschreven tot je opslaat; dan als nieuw bestand, het origineel blijft.
opt-over-note = Er wordt niets geschreven tot je opslaat; dan over het origineel.
opt-warnings = Het heeft { $n } waarschuwingen; die houden optimaliseren niet tegen.
opt-missing = Ontbrekende metadata: { $fields }. Optimaliseren kan ze niet toevoegen; Metadata wel.
opt-settings = Wijzigen in Instellingen
opt-checking = Boek wordt gecontroleerd…
opt-working = Bezig met optimaliseren…
opt-images = { $n } van { $total } afbeeldingen omgezet
opt-stop = Stoppen
opt-stopped = Gestopt. Er is niets geschreven.
opt-images-progress = afbeeldingen: { $n } van { $total }
opt-warnings-after = { $n } waarschuwingen blijven
opt-worse = Niet opgeslagen: het geoptimaliseerde boek zou { $n } fouten hebben gehad.
opt-start-hint = Of kies in Bibliotheek een geldig boek en ga naar Optimaliseren.
why-h = Waarom de grootte veranderde
why-images = Afbeeldingen: { $n } van { $total } omgezet
why-images-kept = Afbeeldingen: ongewijzigd, opnieuw verpakt
why-added = Bestanden die EPUB 3 vereist: { $files }
why-removed = Niet meer nodige bestanden: { $files }
why-changed = Tekst-, stijl- en pakketbestanden bijgewerkt naar EPUB 3
why-changed-kobo = Tekstbestanden met Kobo’s pagina- en statistiekmarkering, bijgewerkt naar EPUB 3
why-packaging = Ongewijzigde bestanden, opnieuw gecomprimeerd
save-copy = Opslaan als kopie
cancel = Verwerpen
preview-ready = Nog niet opgeslagen: opslaan of verwerpen
opt-nothing-h = Dit boek is al geoptimaliseerd
opt-nothing = Met de huidige instellingen zou er niets in veranderen; er is niets om op te slaan.

## About
about = Over
about-back = Terug
rp-title = Probleem melden
rp-intro = Vertel wat je aan het doen was en wat er misging. Daaronder staat alles wat met je notitie meegaat: de app-versie, je systeem, de instellingen die het resultaat bepalen, de opbouw van het geopende boek (nooit de tekst) en de fouten die sinds het openen van de app zijn getoond. Er verlaat niets je computer tot je het op GitHub opent of kopieert.
rp-crash = ePubLift sloot de vorige keer onverwacht af. Een melding helpt ons het op te lossen; de details van de crash staan hieronder.
rp-note = Je notitie
rp-note-hint = Wat deed je, en wat gebeurde er?
rp-with-name = Bestandsnaam van het boek toevoegen
rp-sent = Wat er wordt verstuurd
rp-github = Openen op GitHub
rp-copy = Kopiëren
rp-copied = Gekopieerd. Plak het op MobileRead of in een e-mail.
rp-public = Een melding op GitHub is openbaar.
about-desktop = Desktop
about-what = Een EPUB-gereedschapskist voor lezers en uitgevers, geschreven in Rust: valideer, vul metadata aan, repareer en optimaliseer je boeken.
about-license = ePubLift is vrije software: je mag het verder verspreiden en/of aanpassen onder de voorwaarden van de GNU Affero General Public License, versie 3 of (naar keuze) een latere versie. Het wordt geleverd ZONDER ENIGE GARANTIE.
about-license-text = Licentietekst
about-third-party = Licenties van derden
about-third-party-n = Licenties van derden ({ $n })
about-source = Broncode
about-privacy-h = Privacy
about-privacy = ePubLift werkt op deze computer; je boeken worden nooit geüpload. Slechts twee dingen gaan online: de updatecontrole vraagt github.com of er een nieuwere versie is; Lege velden vullen stuurt op verzoek het ISBN van een boek naar Open Library of Google Books. Geen van beide verstuurt je boeken.
about-privacy-store = ePubLift werkt op deze computer; je boeken worden nooit geüpload. Slechts één ding gaat online: Lege velden vullen stuurt op verzoek het ISBN van een boek naar Open Library of Google Books. Je boeken worden niet verstuurd. De Microsoft Store werkt de app bij.
about-support-h = Steun ePubLift
about-support = ePubLift is gratis en blijft dat, zonder advertenties of tracking. Heb je er iets aan, dan kun je de ontwikkeling steunen.

## eReader
ere-run = Voorbereiden voor Kobo
ere-note = Maakt een Kobo-kopie (.kepub.epub) met Kobo’s pagina- en leesstatistiekmarkering; het boek zelf blijft. Er wordt niets geschreven tot je opslaat.
ere-blocked-h = Nog niet klaar voor een e-reader
ere-blocked-repair = Dit boek heeft { $n } fouten. Een boek met fouten wordt niet omgezet voor een e-reader: dat kan het erger maken. Repareer het eerst.
ere-blocked-meta = Dit boek heeft { $n } fouten en de kernmetadata zijn onvolledig. Vul eerst de metadata aan en repareer het dan: een boek met fouten wordt niet omgezet voor een e-reader.
ere-missing = Ontbrekende metadata: { $fields }. Die blijven leeg in de bibliotheek van de lezer; Metadata kan ze toevoegen.
ere-worse = Niet opgeslagen: de Kobo-kopie zou { $n } fouten hebben gehad.
ere-working = Kobo-kopie wordt voorbereid…
kobo-webp-note = Kobo toont WebP-afbeeldingen alleen met de WebP-plug-in; zonder blijven ze leeg. Laat ze ongewijzigd als je Kobo die niet heeft.
s-book-styles = Boekstijlen
kobo-styles-kept = Behouden
kobo-styles-kepubify = Zoals kepubify
img-jpeg-note = WebP-, AVIF- en JPEG XL-afbeeldingen worden JPEG (PNG als ze verliesvrij of transparant zijn); JPEG- en PNG-afbeeldingen blijven zoals ze zijn. Het boek kan groter worden.
ere-start-hint = Of kies in Bibliotheek een geldig boek en ga naar E-reader.
opt-errors-stay = Dit boek heeft { $n } fouten die Repareren niet kan oplossen, alleen een mens. Optimaliseren lost ze niet op en ze blijven; het resultaat wordt alleen bewaard als geen soort fout toeneemt.
ere-errors-stay = Dit boek heeft { $n } fouten die Repareren niet kan oplossen, alleen een mens. De Kobo-kopie houdt ze; die wordt alleen bewaard als geen soort fout toeneemt.
opt-run-anyway = Toch optimaliseren
ere-run-anyway = Toch voorbereiden voor Kobo
opt-errors-left = { $n } fouten blijven, alle al in het boek
opt-alt-revealed = EPUB 3 vraagt een alt-tekst bij { $n } afbeeldingen, wat EPUB 2 niet controleerde
opt-rose = Niet opgeslagen: optimaliseren zou fouten van deze soorten hebben toegevoegd: { $kinds }
ere-rose = Niet opgeslagen: de Kobo-kopie zou fouten van deze soorten hebben toegevoegd: { $kinds }
arc-archive = Archiveren
open-archive = Archief openen…
arc-empty-restore = Open een .eparc-archief
arc-start-hint-archive = Het boek wordt in een kleiner .eparc-archief verpakt; het boek zelf blijft onaangeroerd.
arc-start-hint-restore = Het boek in een .eparc-archief komt terug als EPUB, elk bestand gecontroleerd tegen het archief.
arc-note-archive = Er wordt niets geschreven tot u opslaat. Voordat het archief wordt aangeboden, wordt het hier weer geopend en elk bestand met dat van het boek vergeleken.
arc-note-restore = Er wordt niets geschreven tot u opslaat. Elk bestand wordt gecontroleerd met de controlesom die het archief vastlegde.
arc-verified-archive = Ter controle weer geopend: alle { $n } bestanden van het boek kwamen byte voor byte terug.
arc-verified-restore = Alle { $n } bestanden komen overeen met de controlesommen van het archief.
arc-content-exact = De inhoud is gelijk; de .epub-container wordt opnieuw geschreven, dus het bestand als geheel kan verschillen.
arc-restored-valid = Het herstelde boek doorstaat de validatie.
arc-restored-errors = Het herstelde boek heeft { $n } fouten; die had het al bij het archiveren.
arc-working-archive = Archiveren en controleren…
arc-working-restore = Herstellen…
open-in-archive = Openen in Archief
arc-drop-restore = Zet hier een .eparc-archief neer
about-engines-h = Engines
eng-epubveri = Validator: controleert het boek aan de EPUB-specificatie
eng-epubsana = Hersteller: stelt reparaties voor en past de gekozen toe
eng-imagoverto = Afbeeldingen: zet ze om en houdt het origineel als dat beter is
eng-kepubverto = Kobo: maakt de e-readerkopie (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Annuleren
ok = OK
bat-key = { $n ->
    [one] Dit boek repareren
   *[other] Deze { $n } boeken repareren
}
bat-ask = { $n ->
    [one] 1 boek ter plekke repareren? Het origineel gaat naar { $folder }
   *[other] { $n } boeken ter plekke repareren? De originelen gaan naar { $folder }
}
bat-go = Veilige correcties
bat-go-all = Alle correcties
bat-running = Repareren { $done } van { $total }…
bat-repaired = { $n ->
    [one] 1 boek gerepareerd
   *[other] { $n } boeken gerepareerd
}
bat-left = { $n ->
    [one] 1 heeft nog fouten
   *[other] { $n } hebben nog fouten
}
bat-untouched = { $n ->
    [one] 1 vraagt een keuze in Repareren
   *[other] { $n } vragen een keuze in Repareren
}
bat-unchanged = { $n ->
    [one] 1 had niets te corrigeren
   *[other] { $n } hadden niets te corrigeren
}
bat-failed = { $n } mislukt: { $reason }
bat-stopped = gestopt
bat-show = Originelen tonen
bat-undone = { $n ->
    [one] 1 origineel teruggezet
   *[other] { $n } originelen teruggezet
}
organize = Ordenen op auteur
org-reading = Auteurs lezen: { $done } van { $total }
org-plan = { $n ->
    [one] 1 boek
   *[other] { $n } boeken
} naar { $folders ->
    [one] 1 auteursmap
   *[other] { $folders } auteursmappen
}
org-in-place = { $n } staan al goed
org-no-author = { $n ->
    [one] 1 zonder auteur blijft staan
   *[other] { $n } zonder auteur blijven staan
}
org-nothing = Elk boek staat in de map van zijn auteur
org-go = { $n ->
    [one] 1 boek verplaatsen
   *[other] { $n } boeken verplaatsen
}
org-moving = Boeken verplaatsen…
org-moved = { $n ->
    [one] 1 boek verplaatst
   *[other] { $n } boeken verplaatst
}
org-failed = { $n } niet verplaatst: { $reason }
org-undone = { $n ->
    [one] 1 boek teruggezet
   *[other] { $n } boeken teruggezet
}
org-style-name = Voornaam Achternaam
org-style-sort = Achternaam, Voornaam
col-folder = Map
col-file = Bestand
col-now-in = Nu in

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Hernoemen
bulk-edit-key = Metadata bewerken
bulk-scope-chosen = { $n ->
    [one] Het geselecteerde boek
   *[other] De { $n } geselecteerde boeken
}
bulk-scope-shown = { $n ->
    [one] Het getoonde boek
   *[other] De { $n } getoonde boeken
}
bulk-scope-all = Niets geselecteerd: alle { $n } getoonde boeken
tick-row = Dit boek selecteren; met Shift ook de boeken ertussen
tick-all = Alle getoonde boeken selecteren
tick-none = Selectie wissen
chosen-count = { $n } geselecteerd
bulk-rename-menu = { $n ->
    [one] Hernoemen…
   *[other] { $n } boeken hernoemen…
}
bulk-edit-menu = { $n ->
    [one] Metadata van 1 boek bewerken…
   *[other] Metadata van { $n } boeken bewerken…
}
bulk-reading = Metadata lezen: { $done } van { $total }
bulk-by-title = Titel - Auteur
bulk-by-author = Auteur - Titel
bulk-rename-plan = { $n ->
    [one] 1 nieuwe naam
   *[other] { $n } nieuwe namen
}
bulk-same-name = { $n } hebben deze naam al
bulk-no-title = { $n ->
    [one] 1 zonder titel houdt zijn naam
   *[other] { $n } zonder titel houden hun naam
}
bulk-unreadable = { $n } niet leesbaar
bulk-rename-nothing = Elk boek heeft deze naam al
bulk-rename-go = { $n ->
    [one] 1 boek hernoemen
   *[other] { $n } boeken hernoemen
}
bulk-form = { $n ->
    [one] 1 boek bewerken
   *[other] { $n } boeken bewerken
}
bulk-form-hint = { $n ->
    [one] Wijzig deze velden in dit boek. Een veld op Houden blijft zoals het is.
   *[other] Wijzig deze velden in alle { $n } boeken. Een veld op Houden blijft zoals elk boek het heeft.
}
bulk-keep = Houden
bulk-set = Instellen op
bulk-clear = Wissen
bulk-number = Nummeren vanaf
bulk-add = Toevoegen
bulk-remove = Verwijderen
bulk-replace = Vervangen door
f-series-number = Nummer in de reeks
bulk-hint-list = Scheiden met ;
bulk-hint-language = bijv. en, tr, pt-BR
bulk-rename-too = Ook bestanden hernoemen
bulk-preview = Voorbeeld
bulk-back = Terug
bulk-empty = Een veld dat wordt ingesteld heeft een waarde nodig
bulk-bad-number = Het eerste nummer van de reeks moet een geheel getal zijn
bulk-bad-language = De taal is geen taalcode (en, tr, pt-BR)
bulk-nothing-chosen = Kies een veld om te wijzigen, of Ook bestanden hernoemen
bulk-file-name = Bestandsnaam
bulk-change = { $n ->
    [one] 1 boek verandert
   *[other] { $n } boeken veranderen
}
bulk-same = { $n } hebben deze waarden al
bulk-refused-n = { $n } overgeslagen
bulk-refused = overgeslagen
bulk-refused-required = overgeslagen: een boek heeft een titel en een taal nodig
bulk-refused-series = overgeslagen: een nummer heeft een reeksnaam nodig
bulk-nothing = Niets te wijzigen
bulk-backup = de originelen gaan naar { $folder }
bulk-save = { $n ->
    [one] 1 boek opslaan
   *[other] { $n } boeken opslaan
}
bulk-saving = Opslaan: { $done } van { $total }…
bulk-saved = { $n ->
    [one] 1 boek opgeslagen
   *[other] { $n } boeken opgeslagen
}
bulk-renamed = { $n } hernoemd
bulk-worse = { $n } ongewijzigd gelaten: opslaan zou fouten toevoegen
bulk-undone = { $n ->
    [one] 1 boek teruggezet
   *[other] { $n } boeken teruggezet
}
col-new-name = Nieuwe naam
col-now = Nu
col-book = Boek
col-field = Veld
col-new = Nieuw
