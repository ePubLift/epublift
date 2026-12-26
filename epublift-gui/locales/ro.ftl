# ePubLift desktop — Română.
# Every other file has exactly these message ids (a test checks it).
# Technical tokens (EPUB, ISBN, OCR, API, Open Library, Google Books) stay as they are.

app-title = ePubLift

## Modes (same words as the web app)
mode-validate = Validează
mode-library = Bibliotecă
mode-repair = Repară
mode-metadata = Metadate
mode-optimize = Optimizează
mode-ereader = eReader
mode-archive = Arhivă
mode-restore = Restaurează
mode-import = Creează EPUB
nav-modes = Moduri
nav-settings = Setări
coming-soon = Vine într-o versiune ulterioară

## Validate
choose-folder = Alege dosarul…
validate = Validează
stop = Oprește
no-folder = Niciun dosar
lib-hint = { $n ->
    [one] · { $n } carte · trage aici un dosar
    [few] · { $n } cărți · trage aici un dosar
   *[other] · { $n } de cărți · trage aici un dosar
}
check-all = Verifică tot
lib-start = Alege dosarul cu cărți
lib-start-hint = Biblioteca ta este un dosar cu cărți EPUB. ePubLift le ține minte și verifică din nou doar ce se schimbă. Cărțile rămân unde sunt.
tile-ready = Gata
tile-problems = Probleme
tile-repair = Reparare
repair-auto = Auto
repair-manual = Manual
repair-auto-tip = Repară poate corecta ceva în aceste cărți.
next-by-hand = Reparare manuală
by-hand-tip = Nicio corectare automată: trebuie să decidă un om. Lista constatărilor arată ce nu este în regulă.
col-author = Autor
col-lang = Limbă
col-next = Pasul următor
col-done = Făcut
done-repaired = Reparată
done-optimized = Optimizată
done-metadata = Editată
tile-books = Cărți
tile-warnings = Avertismente
tile-errors = Erori
progress-ready = Gata
progress-checking = Se verifică { $done } din { $total }
progress-done = Gata · cărți: { $total } în { $secs } s
col-title = Titlu
col-format = Format
col-size = Mărime
status-valid = Validă
status-warnings = Avertismente
status-errors = Erori
status-unreadable = Ilizibilă
status-checking = Se verifică
status-not-checked = Neverificată
sev-fatal = FATALĂ
sev-error = EROARE
sev-warning = AVERTISMENT
detail-counts = · erori: { $errors }, avertismente: { $warnings } · { $ms } ms
detail-none = Nicio constatare.
detail-empty = Selectează o carte pentru a-i vedea constatările.
open-in-repair = Deschide în Repară
size-mb = { $mb } MB
val-empty = Deschide o carte sau trage una aici
val-hint = · trage altă carte pentru a o verifica pe aceea
val-start-hint = Validează verifică o carte și nu păstrează nimic. Ca să păstrezi cărțile și să le vezi oricând problemele, pune-le în bibliotecă.
val-many = Elemente trase: { $n }. Validează verifică o singură carte odată.
val-next = Pasul următor: { $mode }
open-in-library = Deschide în Bibliotecă
check-first = Verifică prima
tile-epub = EPUB
tile-missing = Metadate lipsă
copy-to-library = Copiază în bibliotecă
in-library = În bibliotecă
choose-library = Alege dosarul bibliotecii…
copied-to-library = Copiată în bibliotecă ca { $file }
library-note = Cărțile din bibliotecă sunt verificate din nou ori de câte ori se schimbă.

## Metadata
open-book = Deschide cartea…
prev-book = Cartea anterioară
next-book = Cartea următoare
step-unsaved = Modificările nu sunt salvate: mai întâi Salvează sau Anulează
meta-empty = Deschide o carte sau selectează una în Bibliotecă
meta-drop = Trage aici un EPUB
meta-pick-validate = Alege în Bibliotecă
meta-start-hint = Sau, în Bibliotecă, dă clic dreapta pe o carte și alege Deschide în Metadate. Trecerea la Metadate deschide cartea selectată acolo.
meta-file = · EPUB { $version } · { $mb } MB
no-cover = Fără copertă
replace-cover = Înlocuiește coperta…
f-title = Titlu
f-subtitle = Subtitlu
subtitle-epub3 = Doar EPUB 3
f-author = Autor
f-translator = Traducător
f-editor = Redactor
f-illustrator = Ilustrator
f-sort-as = Sortează ca
f-language = Limbă
blang-none = Nesetată
blang-use = Folosește „{ $tag }”
f-published = Publicată
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = ianuarie februarie martie aprilie mai iunie iulie august septembrie octombrie noiembrie decembrie
cal-months-day = { cal-months }
cal-weekdays = lu ma mi jo vi sâ du
date-day = { $d } { $month } { $y }
date-month = { $month } { $y }
date-none = Nesetată
date-year = Doar anul
date-month-only = Doar luna
date-clear = Golește
f-publisher = Editură
f-series = Serie
f-isbn = ISBN
f-identifier = Identificator
f-subjects = Subiecte
f-description = Descriere
desc-rich-note = Afișată ca text simplu: cursivul, aldinul și legăturile se elimină dacă o editezi
fill-gaps = Completează din Open Library
fill-gaps-google = Completează din Google Books
enrich-busy = Se caută ISBN { $isbn }…
enrich-no-isbn = Introdu mai întâi un ISBN valid: căutarea se face după ISBN
enrich-isbn-digit = Ultima cifră a ISBN-ului nu se potrivește cu celelalte: cu aceste cifre ar trebui să se termine în { $digit }
enrich-off = Open Library și Google Books sunt ambele oprite în Setări
enrich-done = Completat din { $provider }: { $fields }. Verifică, apoi Salvează.
enrich-nothing = { $provider }: nimic pentru câmpurile goale
enrich-lang = unele câmpuri omise: ediția găsită e în altă limbă
enrich-failed = Căutarea a eșuat: { $reason }
missing = Câmpuri lipsă: { $n }
revert = Anulează
save = Salvează

## Settings
settings = Setări
restore-defaults = Restabilește implicitele
apply-at-once = Modificările se aplică imediat
sec-appearance = Aspect
s-theme = Temă
theme-system = Sistem
theme-light = Luminoasă
theme-dark = Întunecată
theme-rosegold = Roz
theme-gold = Aurie
s-text-size = Mărimea textului
size-small = Mică
size-normal = Normală
size-large = Mare
s-language = Limbă
lang-system = Sistem ({ $name })
sec-updates = Actualizări
s-check = Verifică
upd-launch = La pornire
upd-daily = Zilnic
upd-weekly = Săptămânal
upd-never = Niciodată
upd-note = Citește lista de versiuni de pe github.com; nu trimite nimic despre tine sau cărțile tale. O versiune nouă se instalează doar când ceri, și doar dacă semnătura ei e validă: Actualizează și repornește o pune în locul aplicației; unde în dosarul aplicației nu se poate scrie, Descarcă o salvează în Descărcări. După această versiune: o versiune de test urmează Beta, o lansare urmează Stable.
upd-store = Această aplicație vine din Microsoft Store, care îi instalează actualizările. ePubLift nu le caută singur.
s-channel = Canal
upd-ch-build = După această versiune
upd-ch-stable = Stable
upd-ch-beta = Beta
upd-check-now = Verifică acum
upd-checking = Se verifică…
upd-newest = { $version } este cea mai nouă versiune.
upd-failed = Nu s-a putut verifica: { $reason }
upd-available = A apărut ePubLift { $version }
upd-beta = beta
upd-notes = Ce e nou
upd-download = Descarcă
upd-install = Actualizează și repornește
upd-installing = Se actualizează…
upd-install-failed = Aplicația nu a putut fi înlocuită ({ $reason }); salvată în Descărcări: { $file }
upd-restart = ePubLift a fost actualizat. Închide-l și deschide-l din nou.
upd-move-app = Mută ePubLift în Aplicații ca să se actualizeze pe loc.
upd-page = Pagina versiunii
upd-later = Mai târziu
upd-skip = Sari peste această versiune
upd-close = Închide
upd-downloading = Se descarcă…
upd-downloaded = Descărcat: { $file }
upd-dl-failed = Nu s-a putut descărca: { $reason }
upd-bad-sig = Semnătura descărcării nu e validă; nu a fost salvată.
upd-no-file = Această versiune nu are încă un fișier semnat pentru acest calculator; îl găsești pe pagina versiunii.
upd-replace = Închide ePubLift și înlocuiește-l cu cel nou.
upd-no-notes = Această versiune nu are note.
sec-processing = Procesare
s-cores = Nuclee
cores-note = Munca în serie folosește implicit toate nucleele, mai puțin două.
sec-output = Ieșire
s-save-to = Salvează în
save-next = Lângă carte
save-folder = Acest dosar
s-folder = Dosar
s-file-name = Nume fișier
name-keep = Ca fișierul
name-title-author = Titlu - Autor
name-author-title = Autor - Titlu
name-isbn = La finalul numelui
s-ascii = Nume ASCII
name-example = Exemplu: { $file }
choose = Alege…
s-target = Țintă
s-image-format = Format imagini
s-quality = Calitate imagini
s-compression = Compresie
comp-balanced = Echilibrată
comp-smallest = Cea mai mică (lent)
comp-smallest-note = Cele mai mici fișiere, cu o codare mult mai lungă: pentru AVIF de circa șapte ori mai mult, minute pentru o carte cu multe imagini. Calitatea imaginii rămâne aceeași. Optimizează arată progresul, iar Oprește încheie fără să scrie nimic.
s-fonts = Fonturi
fonts-cut = Tăiate după carte
fonts-cut-note = Fiecare font încorporat păstrează doar caracterele folosite de carte. Un font care ar desena cartea altfel, sau a cărui licență interzice asta, rămâne neschimbat. Unele licențe de fonturi interzic modificarea fontului.
img-keep = Păstrează-le așa
opt-34-note = EPUB 3.4 e o ciornă: experimentală, și nu toți cititorii o suportă încă.
sec-metadata = Metadate
s-on-save = La salvare
msave-keep = Păstrează originalul
msave-over = Suprascrie originalul
s-open-library = Open Library
s-google-books = Google Books
look-up = Caută câmpurile lipsă
s-api-key = Cheie API
api-key-hint = Opțională, pentru mai multe cereri
sec-ocr = Recunoaștere text (OCR)
s-models = Modele
models-ready = Descărcate · { $mb } MB
delete-models = Șterge modelele

## Save
save-done = Salvată ca { $file }
save-updated = Actualizată { $file }
save-over-note = Salvarea suprascrie originalul
save-over-name = Salvarea suprascrie originalul și îl numește { $file }
save-renamed = Redenumită: { $file }
save-nothing = Nimic de salvat: niciun câmp nu s-a schimbat
save-required = { $field } nu poate fi gol: EPUB îl cere
save-removes = Salvarea elimină din carte: { $fields }
save-bad-isbn = Nesalvată: ISBN-ul nu este valid
save-isbn-digit = Nesalvat: ultima cifră a ISBN-ului nu se potrivește cu celelalte; cu aceste cifre ar trebui să se termine în { $digit }
save-isbn-uid = Nesalvată: ISBN-ul este și identificatorul cărții. Alege alt Identificator și salvează, apoi golește ISBN-ul.
save-bad-series = Nesalvată: numărul din serie trebuie să fie un număr (4, 2.5, 1-6) și are nevoie de numele seriei
save-bad-cover = Nesalvată: coperta trebuie să fie JPEG sau PNG de cel mult 10 MB
save-worse = Nesalvată: rezultatul avea mai multe erori decât cartea
save-failed = Nesalvată: { $reason }
cover-new = Copertă nouă: { $file } · { $kb } KB
folder-none = Niciun dosar ales

## Report
all-findings = Toate constatările ({ $n })
save-report = Salvează raportul…
filter-all = Toate
filter-errors = Erori
filter-warnings = Avertismente
report-saved = Raport salvat ca { $file }
more-kinds = + alte tipuri: { $n }

## Table
search-hint = Caută
search-clear = Șterge căutarea
shown = Afișate { $shown } din { $total }

## Book actions
reveal-finder = Arată în Finder
reveal-folder = Arată în dosar
revalidate = Validează din nou
move-to-trash = Mută la Coș
move-to-bin = Mută în Coșul de reciclare
trashed = { $file } mutată la Coș
binned = { $file } mutată în Coșul de reciclare
undo = Anulează
trash-failed = Nemutată: { $reason }
put-back-failed = Nerestabilită: { $reason }
open-in-metadata = Deschide în Metadate

## Validation profile
sec-validation = Validare
s-profile = Profil
profile-none = Standard
profile-dict = Dicționar
profile-edupub = EDUPUB
profile-idx = Index
profile-preview = Previzualizare
profile-note = Verifică și cărțile scrise după o specificație de extensie EPUB. Majorității cărților le ajunge Standard.
profile-on = Profil: { $name }

## Next step
go-repair = Continuă în Repară
missing-fields = Lipsesc: { $fields }

## Unique identifier
uid-none = Niciunul
uid-new-isbn = Creează unul nou din ISBN
uid-new-short = Nou:
uid-new-random = Creează unul aleatoriu nou (la salvare)

## Library
summary-checked = Verificate noi: { $new }, schimbate: { $changed }
summary-moved = mutate: { $n }
summary-gone = nu mai sunt aici: { $n }
up-to-date = La zi · cărți: { $total }
rules-changed = Regulile s-au schimbat (epubveri { $version }): verifici din nou toate cele { $n } cărți? Cam { $secs } s
recheck-all = Verifică din nou
later = Mai târziu

## Repair (texts shared with the web page)
rep-working = Se lucrează…
rep-h-nothing = Nimic de reparat automat
rep-h-nothing-valid = Nimic de reparat
rep-nothing = Cartea are probleme, dar niciuna nu are o reparație sigur corectă — trebuie să decidă un om. Rulează Validează ca să le vezi.
rep-nothing-valid = Acest EPUB trece deja validarea. ✓
rep-plan = Reparații disponibile: { $n } — sigure: { $s }, la alegerea ta: { $d }.
rep-select-all = Selectează tot
rep-select-safe = Doar cele sigure
rep-apply = Aplică reparațiile selectate ({ $n })
rep-tier-safe = Sigură
rep-tier-decide = La alegerea ta
rep-out-applied = Reparată
rep-out-skipped = Omisă
rep-out-reverted = Anulată
rep-reverted-for = Anulată automat: a adăugat o constatare { $f }.
rep-none-applied = Nicio reparație nu a fost aplicată, deci cartea e neschimbată.
rep-valid = Cartea reparată trece validarea.
rep-revealed = Au apărut constatări care erau mereu în carte: { $n }. O reparație a permis validatorului să verifice o parte a ei pentru prima oară.
rep-again = Găsește mai multe reparații →
tile-fatal = Fatale
rep-planning = Se caută reparații…
rep-not-valid = Rămân probleme asupra cărora trebuie să decidă un om: Validează le listează.
rep-start-hint = Sau, în Bibliotecă, selectează o carte cu erori și treci la Repară.

## Optimize
open-in-optimize = Deschide în Optimizează
open-in-ereader = Deschide în eReader
go-optimize = Continuă în Optimizează
go-metadata = Continuă în Metadate
tile-size = Mărime
tile-size-after = După
tile-change = Diferență
opt-blocked-h = Încă neoptimizată
opt-blocked-repair = Cartea are erori: { $n }. O carte cu erori nu se optimizează: conversia o poate strica. Repar-o mai întâi.
opt-blocked-meta = Cartea are erori: { $n }, iar metadatele de bază sunt incomplete. Completează mai întâi metadatele, apoi repar-o: o carte cu erori nu se optimizează, conversia o poate strica.
opt-copy-note = Nu se scrie nimic până nu salvezi; apoi ca fișier nou, iar originalul rămâne.
opt-over-note = Nu se scrie nimic până nu salvezi; apoi peste original.
opt-warnings = Are avertismente: { $n }; ele nu opresc optimizarea.
opt-missing = Metadate lipsă: { $fields }. Optimizează nu le poate adăuga; Metadate poate.
opt-settings = Schimbă în Setări
opt-checking = Se verifică cartea…
opt-working = Se optimizează…
opt-images = Imagini convertite: { $n } din { $total }
opt-stop = Oprește
opt-stopped = Oprit. Nu s-a scris nimic.
opt-images-progress = imagini: { $n } din { $total }
opt-warnings-after = Avertismente rămase: { $n }
opt-worse = Nesalvată: cartea optimizată ar fi avut erori: { $n }.
opt-start-hint = Sau, în Bibliotecă, selectează o carte validă și alege Optimizează.
why-h = De ce s-a schimbat mărimea
why-images = Imagini: convertite { $n } din { $total }
why-images-kept = Imagini păstrate așa cum sunt și împachetate din nou
why-added = Fișiere cerute de EPUB 3: { $files }
why-removed = Fișiere care nu mai sunt necesare: { $files }
why-changed = Fișiere de text, stil și pachet aduse la EPUB 3
why-changed-kobo = Fișiere text cu marcajul de pagini și statistici Kobo, aduse la EPUB 3
why-packaging = Fișiere neschimbate, comprimate din nou
save-copy = Salvează ca o copie
cancel = Anulează
preview-ready = Încă nesalvată: salvează sau anulează
opt-nothing-h = Această carte este deja optimizată
opt-nothing = Cu setările actuale nu s-ar schimba nimic în ea; nu este nimic de salvat.

## About
about = Despre
about-back = Înapoi
rp-title = Raportează o problemă
rp-intro = Spune-ne ce făceai și ce n-a mers. Dedesubt e tot ce pleacă împreună cu nota ta: versiunea aplicației, sistemul tău, setările care influențează rezultatul, structura cărții deschise (niciodată textul ei) și erorile afișate de la pornirea aplicației. Nimic nu pleacă de pe calculator până nu îl deschizi pe GitHub sau îl copiezi.
rp-crash = Data trecută ePubLift s-a închis neașteptat. Raportarea ne ajută să reparăm; detaliile căderii sunt mai jos.
rp-note = Nota ta
rp-note-hint = Ce ai făcut și ce s-a întâmplat?
rp-with-name = Include numele fișierului cărții
rp-sent = Ce se trimite
rp-github = Deschide pe GitHub
rp-copy = Copiază
rp-copied = Copiat. Lipește-l pe MobileRead sau într-un e-mail.
rp-public = Un raport pe GitHub este public.
about-desktop = Desktop
about-what = O trusă de unelte EPUB pentru cititori și edituri, scrisă în Rust: validează, completează metadatele, repară și optimizează-ți cărțile.
about-license = ePubLift este software liber: îl poți redistribui și/sau modifica în condițiile GNU Affero General Public License, versiunea 3 sau (la alegerea ta) orice versiune ulterioară. Vine FĂRĂ NICIO GARANȚIE.
about-license-text = Textul licenței
about-third-party = Licențe terțe
about-third-party-n = Licențe terțe ({ $n })
about-source = Cod sursă
about-privacy-h = Confidențialitate
about-privacy = ePubLift lucrează pe acest calculator; cărțile tale nu sunt încărcate niciodată. Doar două lucruri ies pe internet: verificarea actualizărilor întreabă github.com dacă există o versiune mai nouă; Completează trimite ISBN-ul unei cărți la Open Library sau Google Books când ceri. Niciunul nu trimite cărțile tale.
about-privacy-store = ePubLift lucrează pe acest calculator; cărțile tale nu sunt încărcate niciodată. Un singur lucru iese pe internet: Completează trimite ISBN-ul unei cărți la Open Library sau Google Books când ceri. Nu trimite cărțile tale. Aplicația este actualizată de Microsoft Store.
about-support-h = Susține ePubLift
about-support = ePubLift este gratuit și rămâne gratuit, fără reclame sau urmărire. Dacă te ajută, îi poți susține dezvoltarea.

## eReader
ere-run = Pregătește pentru Kobo
ere-note = Face o copie Kobo (.kepub.epub) cu marcajul de pagini și statistici de citire Kobo; cartea însăși rămâne. Nu se scrie nimic până nu salvezi.
ere-blocked-h = Încă nepregătită pentru un eReader
ere-blocked-repair = Cartea are erori: { $n }. O carte cu erori nu se convertește pentru un eReader: conversia o poate strica. Repar-o mai întâi.
ere-blocked-meta = Cartea are erori: { $n }, iar metadatele de bază sunt incomplete. Completează mai întâi metadatele, apoi repar-o: o carte cu erori nu se convertește pentru un eReader.
ere-missing = Metadate lipsă: { $fields }. Apar goale în biblioteca cititorului; Metadate le poate adăuga.
ere-worse = Nesalvată: copia Kobo ar fi avut erori: { $n }.
ere-working = Se pregătește copia Kobo…
kobo-webp-note = Kobo arată imaginile WebP doar cu pluginul WebP instalat; fără el sunt goale. Păstrează-le așa, dacă Kobo-ul tău nu îl are.
s-book-styles = Stilurile cărții
kobo-styles-kept = Păstrate
kobo-styles-kepubify = Ca kepubify
img-jpeg-note = Imaginile WebP, AVIF și JPEG XL devin JPEG (PNG dacă sunt fără pierderi sau transparente); imaginile JPEG și PNG rămân. Cartea poate crește.
ere-start-hint = Sau, în Bibliotecă, selectează o carte validă și alege eReader.
opt-errors-stay = Cartea are erori pe care Repară nu le poate repara: { $n }; doar un om poate. Optimizează nu le repară și rămân în carte; rezultatul se salvează doar dacă niciun tip de eroare nu crește.
ere-errors-stay = Cartea are erori pe care Repară nu le poate repara: { $n }; doar un om poate. Copia Kobo le păstrează; se salvează doar dacă niciun tip de eroare nu crește.
opt-run-anyway = Optimizează oricum
ere-run-anyway = Pregătește pentru Kobo oricum
opt-errors-left = Erori rămase: { $n }, toate existau deja în carte
opt-alt-revealed = EPUB 3 cere un text alternativ pentru imagini ({ $n }), lucru pe care EPUB 2 nu-l verifica
opt-rose = Nesalvată: optimizarea ar fi adăugat erori de aceste tipuri: { $kinds }
ere-rose = Nesalvată: copia Kobo ar fi adăugat erori de aceste tipuri: { $kinds }
arc-archive = Arhivează
open-archive = Deschide arhiva…
arc-empty-restore = Deschide o arhivă .eparc
arc-start-hint-archive = Cartea e împachetată într-o arhivă .eparc mai mică; cartea însăși nu e atinsă.
arc-start-hint-restore = Cartea dintr-o arhivă .eparc e redată ca EPUB, fiecare fișier verificat față de arhivă.
arc-note-archive = Nu se scrie nimic până nu salvezi. Înainte de a fi oferită, arhiva e deschisă din nou aici și fiecare fișier e comparat cu cel al cărții.
arc-note-restore = Nu se scrie nimic până nu salvezi. Fiecare fișier e verificat față de suma de control înregistrată de arhivă.
arc-verified-archive = Redeschisă pentru verificare: toate fișierele cărții ({ $n }) s-au întors octet cu octet.
arc-verified-restore = Toate fișierele ({ $n }) se potrivesc cu sumele de control ale arhivei.
arc-content-exact = Conținutul e același; containerul .epub e scris din nou, deci fișierul în ansamblu poate să nu fie identic.
arc-restored-valid = Cartea restaurată trece validarea.
arc-restored-errors = Cartea restaurată are erori: { $n }; le avea când a fost arhivată.
arc-working-archive = Se arhivează și se verifică…
arc-working-restore = Se restaurează…
open-in-archive = Deschide în Arhivă
arc-drop-restore = Trage aici o arhivă .eparc
about-engines-h = Motoare
eng-epubveri = Validator: verifică cartea după specificația EPUB
eng-epubsana = Reparator: propune reparații și le aplică pe cele alese de tine
eng-imagoverto = Imagini: le convertește, păstrând originalul când e mai bun
eng-kepubverto = Kobo: pregătește copia pentru eReader (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Anulează
ok = OK
bat-key = { $n ->
    [one] Repară această carte
   *[other] Repară aceste cărți ({ $n })
}
bat-ask = Repari cărțile ({ $n }) pe loc? Originalele merg în { $folder }
bat-go = Reparații sigure
bat-go-all = Toate reparațiile
bat-running = Se repară { $done } din { $total }…
bat-repaired = Cărți reparate: { $n }
bat-left = încă cu erori: { $n }
bat-untouched = au nevoie de o decizie în Repară: { $n }
bat-unchanged = nimic de reparat: { $n }
bat-failed = Eșuate: { $n }: { $reason }
bat-stopped = oprit
bat-show = Arată originalele
bat-undone = Originale restabilite: { $n }
organize = Ordonează după autor
org-reading = Se citesc autorii: { $done } din { $total }
org-plan = Cărți: { $n } → dosare de autor: { $folders }
org-in-place = deja la locul lor: { $n }
org-no-author = fără autor rămân: { $n }
org-nothing = Fiecare carte e în dosarul autorului ei
org-go = Mută cărțile ({ $n })
org-moving = Se mută cărțile…
org-moved = Cărți mutate: { $n }
org-failed = Nemutate: { $n }: { $reason }
org-undone = Cărți mutate înapoi: { $n }
org-style-name = Prenume Nume
org-style-sort = Nume, Prenume
col-folder = Dosar
col-file = Fișier
col-now-in = Acum în

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Redenumește
bulk-edit-key = Editează metadate
bulk-scope-chosen = { $n ->
    [one] Cartea selectată
   *[other] Cărțile selectate ({ $n })
}
bulk-scope-shown = { $n ->
    [one] Cartea afișată
   *[other] Cărțile afișate ({ $n })
}
bulk-scope-all = Nicio selecție: toate cărțile afișate ({ $n })
tick-row = Selectează această carte; cu Shift, și cărțile dintre ele
tick-all = Selectează toate cărțile afișate
tick-none = Golește selecția
chosen-count = Selectate: { $n }
bulk-rename-menu = { $n ->
    [one] Redenumește…
   *[other] Redenumește cărțile ({ $n })…
}
bulk-edit-menu = { $n ->
    [one] Editează metadatele a 1 carte…
   *[other] Editează metadatele cărților ({ $n })…
}
bulk-reading = Se citesc metadatele: { $done } din { $total }
bulk-by-title = Titlu - Autor
bulk-by-author = Autor - Titlu
bulk-rename-plan = Nume noi: { $n }
bulk-same-name = deja numite așa: { $n }
bulk-no-title = fără titlu își păstrează numele: { $n }
bulk-unreadable = nu au putut fi citite: { $n }
bulk-rename-nothing = Fiecare carte e deja numită așa
bulk-rename-go = Redenumește cărțile ({ $n })
bulk-form = { $n ->
    [one] Editează 1 carte
   *[other] Editează cărțile ({ $n })
}
bulk-form-hint = { $n ->
    [one] Schimbă aceste câmpuri în carte. Un câmp lăsat pe Păstrează rămâne cum e.
   *[other] Schimbă aceste câmpuri în toate cărțile ({ $n }). Un câmp lăsat pe Păstrează rămâne cum îl are fiecare carte.
}
bulk-keep = Păstrează
bulk-set = Setează la
bulk-clear = Golește
bulk-number = Numerotează de la
bulk-add = Adaugă
bulk-remove = Elimină
bulk-replace = Înlocuiește cu
f-series-number = Număr în serie
bulk-hint-list = Separă cu ;
bulk-hint-language = ex. en, ro, pt-BR
bulk-rename-too = Redenumește și fișierele
bulk-preview = Previzualizare
bulk-back = Înapoi
bulk-empty = Un câmp setat la o valoare are nevoie de una
bulk-bad-number = Numărul de start din serie trebuie să fie întreg
bulk-bad-language = Limba nu este o etichetă de limbă (en, ro, pt-BR)
bulk-nothing-chosen = Alege un câmp de schimbat sau Redenumește și fișierele
bulk-file-name = Nume fișier
bulk-change = Se schimbă cărți: { $n }
bulk-same = au deja aceste valori: { $n }
bulk-refused-n = omise: { $n }
bulk-refused = omisă
bulk-refused-required = omisă: o carte are nevoie de titlu și limbă
bulk-refused-series = omisă: un număr are nevoie de numele seriei
bulk-nothing = Nimic de schimbat
bulk-backup = originalele merg în { $folder }
bulk-save = Salvează cărțile ({ $n })
bulk-saving = Se salvează { $done } din { $total }…
bulk-saved = Cărți salvate: { $n }
bulk-renamed = redenumite: { $n }
bulk-worse = păstrate cum erau: { $n }; salvarea ar fi adăugat erori
bulk-undone = Cărți restabilite: { $n }
col-new-name = Nume nou
col-now = Acum
col-book = Carte
col-field = Câmp
col-new = Nou
