# ePubLift desktop — Magyar.
# Every other file has exactly these message ids (a test checks it).
# Technical tokens (EPUB, ISBN, OCR, API, Open Library, Google Books) stay as they are.

app-title = ePubLift

## Modes (same words as the web app)
mode-validate = Ellenőrzés
mode-library = Könyvtár
mode-repair = Javítás
mode-metadata = Metaadatok
mode-optimize = Optimalizálás
mode-ereader = E-olvasó
mode-archive = Archívum
mode-restore = Visszaállítás
mode-import = EPUB készítése
nav-modes = Módok
nav-settings = Beállítások
coming-soon = Egy későbbi verzióban érkezik

## Validate
choose-folder = Mappa választása…
validate = Ellenőrzés
stop = Leállítás
no-folder = Nincs mappa
lib-hint = · { $n } könyv · húzzon ide egy mappát
check-all = Mind ellenőrzése
lib-start = Válassza ki a könyvei mappáját
lib-start-hint = A könyvtára egy EPUB-könyveket tartalmazó mappa. Az ePubLift megjegyzi őket, és csak azt ellenőrzi újra, ami változik. A könyvek a helyükön maradnak.
tile-ready = Kész
tile-problems = Hibás
tile-repair = Javítás
repair-auto = Auto
repair-manual = Kézi
repair-auto-tip = A Javítás ezekben a könyvekben tud javítani valamit.
next-by-hand = Kézi javítás
by-hand-tip = Nincs automatikus javítás: embernek kell döntenie. Az észrevételek listája mutatja, mi a hiba.
col-author = Szerző
col-lang = Nyelv
col-next = Következő lépés
col-done = Elvégezve
done-repaired = Javítva
done-optimized = Optimalizálva
done-metadata = Szerkesztve
tile-books = Könyvek
tile-warnings = Figyelmeztetések
tile-errors = Hibák
progress-ready = Kész
progress-checking = Ellenőrzés: { $done } / { $total }
progress-done = Kész · { $total } könyv { $secs } mp alatt
col-title = Cím
col-format = Formátum
col-size = Méret
status-valid = Érvényes
status-warnings = Figyelmeztetések
status-errors = Hibák
status-unreadable = Olvashatatlan
status-checking = Ellenőrzés
status-not-checked = Nincs ellenőrizve
sev-fatal = VÉGZETES
sev-error = HIBA
sev-warning = FIGYELMEZTETÉS
detail-counts = · { $errors } hiba, { $warnings } figyelmeztetés · { $ms } ms
detail-none = Nincs észrevétel.
detail-empty = Válasszon egy könyvet az észrevételeihez.
open-in-repair = Megnyitás a Javításban
size-mb = { $mb } MB
val-empty = Nyisson meg egy könyvet, vagy húzza ide
val-hint = · húzzon ide egy másik könyvet, hogy azt ellenőrizze
val-start-hint = Az Ellenőrzés egy könyvet vizsgál, és semmit sem tart meg. Ha meg akarja tartani a könyveket, és bármikor látni a hibáikat, tegye őket a könyvtárába.
val-many = { $n } elemet húzott ide: az Ellenőrzés egyszerre egy könyvet vizsgál.
val-next = Következő lépés: { $mode }
open-in-library = Megnyitás a Könyvtárban
check-first = Az első ellenőrzése
tile-epub = EPUB
tile-missing = Hiányzó metaadat
copy-to-library = Másolás a könyvtárba
in-library = A könyvtárban
choose-library = Könyvtármappa választása…
copied-to-library = A könyvtárba másolva ezzel a névvel: { $file }
library-note = A könyvtár könyveit minden változáskor újra ellenőrzi.

## Metadata
open-book = Könyv megnyitása…
prev-book = Előző könyv
next-book = Következő könyv
step-unsaved = A módosítások nincsenek mentve: előbb Mentés vagy Visszavonás
meta-empty = Nyisson meg egy könyvet, vagy válasszon egyet a Könyvtárban
meta-drop = Húzzon ide egy EPUB-ot
meta-pick-validate = Választás a Könyvtárban
meta-start-hint = Vagy a Könyvtárban kattintson jobb gombbal egy könyvre, és válassza a Megnyitás a Metaadatokban lehetőséget. A Metaadatokra váltás az ott kijelölt könyvet nyitja meg.
meta-file = · EPUB { $version } · { $mb } MB
no-cover = Nincs borító
replace-cover = Borító cseréje…
f-title = Cím
f-subtitle = Alcím
subtitle-epub3 = Csak EPUB 3
f-author = Szerző
f-translator = Fordító
f-editor = Szerkesztő
f-illustrator = Illusztrátor
f-sort-as = Rendezés így
f-language = Nyelv
blang-none = Nincs megadva
blang-use = „{ $tag }” használata
f-published = Megjelent
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = január február március április május június július augusztus szeptember október november december
cal-months-day = { cal-months }
cal-weekdays = H K Sze Cs P Szo V
date-day = { $y }. { $month } { $d }.
date-month = { $y }. { $month }
date-none = Nincs megadva
date-year = Csak év
date-month-only = Csak hónap
date-clear = Törlés
f-publisher = Kiadó
f-series = Sorozat
f-isbn = ISBN
f-identifier = Azonosító
f-subjects = Témák
f-description = Leírás
desc-rich-note = Egyszerű szövegként jelenik meg: a dőlt, a félkövér és a hivatkozások szerkesztéskor eltűnnek
fill-gaps = Kitöltés az Open Libraryből
fill-gaps-google = Kitöltés a Google Booksból
enrich-busy = ISBN keresése: { $isbn }…
enrich-no-isbn = Előbb adjon meg érvényes ISBN-t: a keresés ISBN alapján történik
enrich-isbn-digit = Az ISBN utolsó számjegye nem illik a többihez: ezekkel a számjegyekkel erre kellene végződnie: { $digit }
enrich-off = Az Open Library és a Google Books is ki van kapcsolva a Beállításokban
enrich-done = Kitöltve innen: { $provider }: { $fields }. Ellenőrizze, majd mentse.
enrich-nothing = { $provider }: semmi az üres mezőkhöz
enrich-lang = néhány mező kimaradt: a talált kiadás más nyelvű
enrich-failed = A keresés nem sikerült: { $reason }
missing = { $n } mező hiányzik
revert = Visszavonás
save = Mentés

## Settings
settings = Beállítások
restore-defaults = Alapértékek
apply-at-once = A módosítások azonnal érvényesek
sec-appearance = Megjelenés
s-theme = Téma
theme-system = Rendszer
theme-light = Világos
theme-dark = Sötét
theme-rosegold = Rózsa
theme-gold = Arany
s-text-size = Betűméret
size-small = Kicsi
size-normal = Normál
size-large = Nagy
s-language = Nyelv
lang-system = Rendszer ({ $name })
sec-updates = Frissítések
s-check = Ellenőrzés
upd-launch = Indításkor
upd-daily = Naponta
upd-weekly = Hetente
upd-never = Soha
upd-note = A github.com kiadási listáját olvassa; semmit sem küld Önről vagy a könyveiről. Újabb verzió csak kérésre települ, és csak ha az aláírása érvényes: a Frissítés és újraindítás az alkalmazás helyére teszi; ahol az alkalmazás mappája nem írható, a Letöltés a Letöltések mappába menti. E verzió szerint: a tesztváltozat a Beta, a kiadás a Stable csatornát követi.
upd-store = Ez az alkalmazás a Microsoft Store-ból származik, a frissítéseit a Store telepíti. Az ePubLift maga nem keresi őket.
s-channel = Csatorna
upd-ch-build = E verzió szerint
upd-ch-stable = Stable
upd-ch-beta = Beta
upd-check-now = Ellenőrzés most
upd-checking = Ellenőrzés…
upd-newest = A(z) { $version } a legújabb verzió.
upd-failed = Nem sikerült ellenőrizni: { $reason }
upd-available = Megjelent az ePubLift { $version }
upd-beta = béta
upd-notes = Újdonságok
upd-download = Letöltés
upd-install = Frissítés és újraindítás
upd-installing = Frissítés…
upd-install-failed = Az alkalmazást nem sikerült lecserélni ({ $reason }); a Letöltések mappába mentve: { $file }
upd-restart = Az ePubLift frissült. Lépjen ki, és nyissa meg újra.
upd-move-app = Helyezze az ePubLiftet az Alkalmazások mappába, hogy a helyén frissüljön.
upd-page = Kiadási oldal
upd-later = Később
upd-skip = Verzió kihagyása
upd-close = Bezárás
upd-downloading = Letöltés…
upd-downloaded = Letöltve: { $file }
upd-dl-failed = Nem sikerült letölteni: { $reason }
upd-bad-sig = A letöltés aláírása érvénytelen; nem lett mentve.
upd-no-file = Ennek a verziónak még nincs aláírt fájlja ehhez a géphez; a kiadási oldalon megtalálja.
upd-replace = Lépjen ki az ePubLiftből, és cserélje le az újra.
upd-no-notes = Ehhez a kiadáshoz nincs jegyzet.
sec-processing = Feldolgozás
s-cores = Magok
cores-note = A tömeges munka alapból két kivételével minden magot használ.
sec-output = Kimenet
s-save-to = Mentés ide
save-next = A könyv mellé
save-folder = Ebbe a mappába
s-folder = Mappa
s-file-name = Fájlnév
name-keep = Mint a fájl
name-title-author = Cím - Szerző
name-author-title = Szerző - Cím
name-isbn = A név végére
s-ascii = ASCII-nevek
name-example = Példa: { $file }
choose = Választás…
s-target = Cél
s-image-format = Képformátum
s-quality = Képminőség
s-compression = Tömörítés
comp-balanced = Kiegyensúlyozott
comp-smallest = Legkisebb (lassú)
comp-smallest-note = A legkisebb fájlok, jóval hosszabb kódolással: AVIF esetén nagyjából hétszer annyi idő, sok képet tartalmazó könyvnél percek. A képminőség nem változik. Az Optimalizálás mutatja, hol tart, a Leállítás pedig befejezi anélkül, hogy bármit írna.
s-fonts = Betűtípusok
fonts-cut = Vágás a könyvhöz
fonts-cut-note = Minden beágyazott betűtípus csak a könyvben használt karaktereket tartja meg. Az a betűtípus, amely másképp rajzolná a könyvet, vagy amelynek licence tiltja, változatlan marad. Egyes betűtípus-licencek tiltják a betűtípus módosítását.
img-keep = Maradjanak így
opt-34-note = Az EPUB 3.4 tervezet: kísérleti, és még nem minden olvasó támogatja.
sec-metadata = Metaadatok
s-on-save = Mentéskor
msave-keep = Eredeti megtartása
msave-over = Eredeti felülírása
s-open-library = Open Library
s-google-books = Google Books
look-up = Hiányzó mezők keresése
s-api-key = API-kulcs
api-key-hint = Nem kötelező, több kéréshez
sec-ocr = Szövegfelismerés (OCR)
s-models = Modellek
models-ready = Letöltve · { $mb } MB
delete-models = Modellek törlése

## Save
save-done = Mentve ezzel a névvel: { $file }
save-updated = Frissítve: { $file }
save-over-note = A mentés felülírja az eredetit
save-over-name = A mentés felülírja az eredetit, és így nevezi el: { $file }
save-renamed = Átnevezve: { $file }
save-nothing = Nincs mit menteni: egyik mező sem változott
save-required = A(z) { $field } mező nem lehet üres: az EPUB megköveteli
save-removes = A mentés eltávolítja a könyvből: { $fields }
save-bad-isbn = Nincs mentve: az ISBN érvénytelen
save-isbn-digit = Nincs mentve: az ISBN utolsó számjegye nem illik a többihez; ezekkel a számjegyekkel erre kellene végződnie: { $digit }
save-isbn-uid = Nincs mentve: az ISBN egyben a könyv azonosítója is. Válasszon másik Azonosítót és mentsen, majd törölje az ISBN-t.
save-bad-series = Nincs mentve: a sorozatszámnak számnak kell lennie (4, 2.5, 1-6), és sorozatnév kell hozzá
save-bad-cover = Nincs mentve: a borító legfeljebb 10 MB-os JPEG vagy PNG lehet
save-worse = Nincs mentve: az eredményben több hiba lett volna, mint a könyvben
save-failed = Nincs mentve: { $reason }
cover-new = Új borító: { $file } · { $kb } KB
folder-none = Nincs mappa kiválasztva

## Report
all-findings = Minden észrevétel ({ $n })
save-report = Jelentés mentése…
filter-all = Mind
filter-errors = Hibák
filter-warnings = Figyelmeztetések
report-saved = A jelentés mentve: { $file }
more-kinds = + még { $n } fajta

## Table
search-hint = Keresés
search-clear = Keresés törlése
shown = { $shown } / { $total } látható

## Book actions
reveal-finder = Megjelenítés a Finderben
reveal-folder = Megjelenítés a mappában
revalidate = Újraellenőrzés
move-to-trash = Áthelyezés a Kukába
move-to-bin = Áthelyezés a Lomtárba
trashed = { $file } a Kukába került
binned = { $file } a Lomtárba került
undo = Visszavonás
trash-failed = Nincs áthelyezve: { $reason }
put-back-failed = Nincs visszatéve: { $reason }
open-in-metadata = Megnyitás a Metaadatokban

## Validation profile
sec-validation = Ellenőrzés
s-profile = Profil
profile-none = Szabványos
profile-dict = Szótár
profile-edupub = EDUPUB
profile-idx = Tárgymutató
profile-preview = Előnézet
profile-note = Az EPUB-bővítmény specifikációja szerint írt könyveket is ellenőrzi. A legtöbb könyvnek a Szabványos elég.
profile-on = Profil: { $name }

## Next step
go-repair = Tovább a Javításhoz
missing-fields = Hiányzik: { $fields }

## Unique identifier
uid-none = Nincs
uid-new-isbn = Új létrehozása az ISBN-ből
uid-new-short = Új:
uid-new-random = Új véletlenszerű létrehozása (mentéskor)

## Library
summary-checked = Ellenőrizve: { $new } új és { $changed } módosult könyv
summary-moved = { $n } áthelyezve
summary-gone = { $n } már nincs itt
up-to-date = Naprakész · { $total } könyv
rules-changed = A szabályok változtak (epubveri { $version }): ellenőrizze újra mind a(z) { $n } könyvet? Kb. { $secs } mp
recheck-all = Újraellenőrzés
later = Később

## Repair (texts shared with the web page)
rep-working = Dolgozom…
rep-h-nothing = Nincs mit automatikusan javítani
rep-h-nothing-valid = Nincs mit javítani
rep-nothing = A könyvnek vannak hibái, de egyiknek sincs biztosan helyes javítása — embernek kell döntenie. Futtassa az Ellenőrzést, hogy lássa őket.
rep-nothing-valid = Ez az EPUB már átmegy az ellenőrzésen. ✓
rep-plan = Elérhető javítások: { $n } — biztonságos: { $s }, Ön dönt: { $d }.
rep-select-all = Mind kijelölése
rep-select-safe = Csak a biztonságosak
rep-apply = Kijelölt javítások alkalmazása ({ $n })
rep-tier-safe = Biztonságos
rep-tier-decide = Ön dönt
rep-out-applied = Javítva
rep-out-skipped = Kihagyva
rep-out-reverted = Visszavonva
rep-reverted-for = Automatikusan visszavonva: { $f } észrevételt adott hozzá.
rep-none-applied = Egy javítás sem lett alkalmazva, így a könyv nem változott.
rep-valid = A javított könyv átmegy az ellenőrzésen.
rep-revealed = Előkerültek a könyvben mindig is meglévő észrevételek: { $n }. Egy javítás révén az ellenőrző először vizsgálhatta a könyv egy részét.
rep-again = További javítások keresése →
tile-fatal = Végzetes
rep-planning = Javítások keresése…
rep-not-valid = Maradtak hibák, amelyekről embernek kell döntenie: az Ellenőrzés felsorolja őket.
rep-start-hint = Vagy a Könyvtárban válasszon egy hibás könyvet, és váltson a Javításra.

## Optimize
open-in-optimize = Megnyitás az Optimalizálásban
open-in-ereader = Megnyitás az E-olvasóban
go-optimize = Tovább az Optimalizáláshoz
go-metadata = Tovább a Metaadatokhoz
tile-size = Méret
tile-size-after = Utána
tile-change = Változás
opt-blocked-h = Még nincs optimalizálva
opt-blocked-repair = A könyvben { $n } hiba van. Hibás könyvet nem optimalizál: az átalakítás ronthat rajta. Előbb javítsa.
opt-blocked-meta = A könyvben { $n } hiba van, és az alapvető metaadatai hiányosak. Előbb egészítse ki a metaadatokat, majd javítsa: hibás könyvet nem optimalizál, mert az átalakítás ronthat rajta.
opt-copy-note = Semmi sem íródik ki, amíg nem ment; akkor új fájlként, az eredeti megmarad.
opt-over-note = Semmi sem íródik ki, amíg nem ment; akkor az eredeti fölé.
opt-warnings = { $n } figyelmeztetése van: ezek nem akadályozzák az optimalizálást.
opt-missing = Hiányzó metaadat: { $fields }. Az Optimalizálás nem tudja pótolni; a Metaadatok igen.
opt-settings = Módosítás a Beállításokban
opt-checking = A könyv ellenőrzése…
opt-working = Optimalizálás…
opt-images = { $n } / { $total } kép átalakítva
opt-stop = Leállítás
opt-stopped = Leállítva. Semmi sem lett kiírva.
opt-images-progress = képek: { $n } / { $total }
opt-warnings-after = { $n } figyelmeztetés maradt
opt-worse = Nincs mentve: az optimalizált könyvben { $n } hiba lett volna.
opt-start-hint = Vagy a Könyvtárban válasszon egy érvényes könyvet, és válassza az Optimalizálást.
why-h = Miért változott a méret
why-images = Képek: { $n } / { $total } átalakítva
why-images-kept = Képek, változatlanul és újracsomagolva
why-added = Az EPUB 3 által megkövetelt fájlok: { $files }
why-removed = Már nem szükséges fájlok: { $files }
why-changed = Szöveg-, stílus- és csomagfájlok EPUB 3-ra hozva
why-changed-kobo = Szövegfájlok a Kobo oldal- és statisztikajelöléseivel, EPUB 3-ra hozva
why-packaging = Változatlan fájlok, újratömörítve
save-copy = Mentés másolatként
cancel = Mégse
preview-ready = Még nincs mentve: mentse vagy vonja vissza
opt-nothing-h = Ez a könyv már optimalizálva van
opt-nothing = A jelenlegi beállításokkal semmi sem változna benne; nincs mit menteni.

## About
about = Névjegy
about-back = Vissza
rp-title = Hiba bejelentése
rp-intro = Írja le, mit csinált és mi romlott el. Alatta minden látható, ami a jegyzetével együtt megy: az alkalmazás verziója, a rendszere, az eredményt befolyásoló beállítások, a megnyitott könyv felépítése (sosem a szövege) és az alkalmazás indítása óta megjelent hibák. Semmi sem hagyja el a számítógépét, amíg meg nem nyitja a GitHubon vagy ki nem másolja.
rp-crash = Az ePubLift legutóbb váratlanul bezárult. A bejelentés segít a javításban; az összeomlás részletei lent láthatók.
rp-note = Az Ön jegyzete
rp-note-hint = Mit csinált, és mi történt?
rp-with-name = A könyv fájlnevének hozzáadása
rp-sent = Ez lesz elküldve
rp-github = Megnyitás a GitHubon
rp-copy = Másolás
rp-copied = Kimásolva. Illessze be a MobileReadre vagy egy e-mailbe.
rp-public = A GitHubon lévő bejelentés nyilvános.
about-desktop = Asztali
about-what = EPUB-eszköztár olvasóknak és kiadóknak, Rust nyelven: ellenőrizze, egészítse ki a metaadatokat, javítsa és optimalizálja a könyveit.
about-license = Az ePubLift szabad szoftver: továbbterjesztheti és/vagy módosíthatja a GNU Affero General Public License 3. verziója vagy (választása szerint) bármely későbbi verziója szerint. TELJESEN GARANCIA NÉLKÜL érkezik.
about-license-text = Licenc szövege
about-third-party = Harmadik felek licencei
about-third-party-n = Harmadik felek licencei ({ $n })
about-source = Forráskód
about-privacy-h = Adatvédelem
about-privacy = Az ePubLift ezen a számítógépen dolgozik; a könyveit sosem tölti fel. Csak két dolog megy ki a hálózatra: a frissítésellenőrzés megkérdezi a github.com-ot, van-e újabb verzió; a Kitöltés kérésére elküldi a könyv ISBN-jét az Open Librarynek vagy a Google Booksnak. Egyik sem küldi el a könyveit.
about-privacy-store = Az ePubLift ezen a számítógépen dolgozik; a könyveit sosem tölti fel. Csak egy dolog megy ki a hálózatra: a Kitöltés kérésére elküldi a könyv ISBN-jét az Open Librarynek vagy a Google Booksnak. A könyveit nem küldi el. Az alkalmazást a Microsoft Store frissíti.
about-support-h = Támogassa az ePubLiftet
about-support = Az ePubLift ingyenes és az is marad, reklám és követés nélkül. Ha segít Önnek, támogathatja a fejlesztését.

## eReader
ere-run = Előkészítés Kobóra
ere-note = Kobo-másolatot (.kepub.epub) készít a Kobo oldal- és olvasási statisztika-jelöléseivel; maga a könyv megmarad. Semmi sem íródik ki, amíg nem ment.
ere-blocked-h = Még nem kész e-olvasóra
ere-blocked-repair = A könyvben { $n } hiba van. Hibás könyvet nem alakít át e-olvasóra: az átalakítás ronthat rajta. Előbb javítsa.
ere-blocked-meta = A könyvben { $n } hiba van, és az alapvető metaadatai hiányosak. Előbb egészítse ki a metaadatokat, majd javítsa: hibás könyvet nem alakít át e-olvasóra.
ere-missing = Hiányzó metaadat: { $fields }. Az olvasó könyvtárában üresen látszik; a Metaadatok pótolhatják.
ere-worse = Nincs mentve: a Kobo-másolatban { $n } hiba lett volna.
ere-working = A Kobo-másolat előkészítése…
kobo-webp-note = A Kobo csak telepített WebP-bővítménnyel mutatja a WebP-képeket; nélküle üresek. Hagyja őket változatlanul, hacsak nincs meg a Kobóján.
s-book-styles = Könyvstílusok
kobo-styles-kept = Megőrizve
kobo-styles-kepubify = Mint a kepubify
img-jpeg-note = A WebP-, AVIF- és JPEG XL-képekből JPEG lesz (PNG, ha veszteségmentesek vagy átlátszók); a JPEG- és PNG-képek maradnak. A könyv nagyobb lehet.
ere-start-hint = Vagy a Könyvtárban válasszon egy érvényes könyvet, és válassza az E-olvasót.
opt-errors-stay = A könyvben { $n } olyan hiba van, amelyet a Javítás nem tud kijavítani: csak ember tudja. Az Optimalizálás nem javítja őket, és a könyvben maradnak; az eredmény csak akkor mentődik, ha egyik hibafajta sem nő.
ere-errors-stay = A könyvben { $n } olyan hiba van, amelyet a Javítás nem tud kijavítani: csak ember tudja. A Kobo-másolat megtartja őket; csak akkor mentődik, ha egyik hibafajta sem nő.
opt-run-anyway = Optimalizálás mégis
ere-run-anyway = Előkészítés Kobóra mégis
opt-errors-left = { $n } hiba maradt, mind benne volt már a könyvben
opt-alt-revealed = Az EPUB 3 alternatív szöveget kér { $n } képhez, amit az EPUB 2 nem ellenőrzött
opt-rose = Nincs mentve: az optimalizálás ilyen fajta hibákat adott volna hozzá: { $kinds }
ere-rose = Nincs mentve: a Kobo-másolat ilyen fajta hibákat adott volna hozzá: { $kinds }
arc-archive = Archiválás
open-archive = Archívum megnyitása…
arc-empty-restore = Nyisson meg egy .eparc archívumot
arc-start-hint-archive = A könyv egy kisebb .eparc archívumba kerül; magához a könyvhöz nem nyúl.
arc-start-hint-restore = Az .eparc archívumban lévő könyv EPUB-ként tér vissza, minden fájlt az archívummal vet össze.
arc-note-archive = Semmi sem íródik ki, amíg nem ment. Mielőtt felajánlaná, itt újra megnyitja az archívumot, és minden fájlt a könyv fájljával hasonlít össze.
arc-note-restore = Semmi sem íródik ki, amíg nem ment. Minden fájlt az archívum által rögzített ellenőrzőösszeggel vet össze.
arc-verified-archive = Ellenőrzésre újra megnyitva: a könyv mind a(z) { $n } fájlja bájtra pontosan visszajött.
arc-verified-restore = Mind a(z) { $n } fájl egyezik az archívum ellenőrzőösszegeivel.
arc-content-exact = A tartalom ugyanaz; az .epub tárolót újraírja, így a fájl egészében nem feltétlenül azonos.
arc-restored-valid = A visszaállított könyv átmegy az ellenőrzésen.
arc-restored-errors = A visszaállított könyvben { $n } hiba van; archiváláskor is megvoltak.
arc-working-archive = Archiválás és ellenőrzés…
arc-working-restore = Visszaállítás…
open-in-archive = Megnyitás az Archívumban
arc-drop-restore = Húzzon ide egy .eparc archívumot
about-engines-h = Motorok
eng-epubveri = Ellenőrző: az EPUB-specifikáció szerint vizsgálja a könyvet
eng-epubsana = Javító: javításokat javasol, és a választottakat alkalmazza
eng-imagoverto = Képek: átalakítja őket, és megtartja az eredetit, ha az a jobb
eng-kepubverto = Kobo: elkészíti az e-olvasós másolatot (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Mégse
ok = OK
bat-key = { $n ->
    [one] Könyv javítása
   *[other] { $n } könyv javítása
}
bat-ask = Javítja helyben a(z) { $n } könyvet? Az eredetik ide kerülnek: { $folder }
bat-go = Biztonságos javítások
bat-go-all = Minden javítás
bat-running = Javítás: { $done } / { $total }…
bat-repaired = { $n } könyv javítva
bat-left = { $n } még hibás
bat-untouched = { $n } döntést igényel a Javításban
bat-unchanged = { $n } esetén nem volt mit javítani
bat-failed = { $n } sikertelen: { $reason }
bat-stopped = leállítva
bat-show = Eredetik megjelenítése
bat-undone = { $n } eredeti visszatéve
organize = Rendezés szerző szerint
org-reading = Szerzők olvasása: { $done } / { $total }
org-plan = { $n } könyv → { $folders } szerzői mappa
org-in-place = { $n } már a helyén
org-no-author = { $n } szerző nélküli marad
org-nothing = Minden könyv a szerzője mappájában van
org-go = { $n } könyv áthelyezése
org-moving = Könyvek áthelyezése…
org-moved = { $n } könyv áthelyezve
org-failed = { $n } nincs áthelyezve: { $reason }
org-undone = { $n } könyv visszahelyezve
org-style-name = Vezetéknév Utónév
org-style-sort = Vezetéknév, Utónév
col-folder = Mappa
col-file = Fájl
col-now-in = Most itt

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Átnevezés
bulk-edit-key = Metaadatok szerkesztése
bulk-scope-chosen = { $n ->
    [one] A kijelölt könyv
   *[other] A(z) { $n } kijelölt könyv
}
bulk-scope-shown = { $n ->
    [one] A látható könyv
   *[other] A(z) { $n } látható könyv
}
bulk-scope-all = Nincs kijelölés: mind a(z) { $n } látható könyv
tick-row = A könyv kijelölése; Shifttel a köztes könyveké is
tick-all = Minden látható könyv kijelölése
tick-none = Kijelölés törlése
chosen-count = { $n } kijelölve
bulk-rename-menu = { $n ->
    [one] Átnevezés…
   *[other] { $n } könyv átnevezése…
}
bulk-edit-menu = { $n } könyv metaadatainak szerkesztése…
bulk-reading = Metaadatok olvasása: { $done } / { $total }
bulk-by-title = Cím - Szerző
bulk-by-author = Szerző - Cím
bulk-rename-plan = { $n } új név
bulk-same-name = { $n } már így van elnevezve
bulk-no-title = { $n } cím nélküli megtartja a nevét
bulk-unreadable = { $n } nem olvasható
bulk-rename-nothing = Minden könyv már így van elnevezve
bulk-rename-go = { $n } könyv átnevezése
bulk-form = { $n } könyv szerkesztése
bulk-form-hint = { $n ->
    [one] Módosítsa ezeket a mezőket a könyvben. A Megtart állású mező változatlan marad.
   *[other] Módosítsa ezeket a mezőket mind a(z) { $n } könyvben. A Megtart állású mező minden könyvben a régi marad.
}
bulk-keep = Megtart
bulk-set = Beállít
bulk-clear = Törlés
bulk-number = Számozás innen
bulk-add = Hozzáadás
bulk-remove = Eltávolítás
bulk-replace = Csere erre
f-series-number = Sorozatszám
bulk-hint-list = Elválasztó: ;
bulk-hint-language = pl. en, hu, pt-BR
bulk-rename-too = Fájlok átnevezése is
bulk-preview = Előnézet
bulk-back = Vissza
bulk-empty = Az értékre állított mezőnek érték kell
bulk-bad-number = A kezdő sorozatszámnak egész számnak kell lennie
bulk-bad-language = A nyelv nem nyelvi címke (en, hu, pt-BR)
bulk-nothing-chosen = Válasszon módosítandó mezőt, vagy a Fájlok átnevezése is lehetőséget
bulk-file-name = Fájlnév
bulk-change = { $n } könyv változik
bulk-same = { $n } már ezekkel az értékekkel bír
bulk-refused-n = { $n } kihagyva
bulk-refused = kihagyva
bulk-refused-required = kihagyva: a könyvnek cím és nyelv kell
bulk-refused-series = kihagyva: a számhoz sorozatnév kell
bulk-nothing = Nincs mit módosítani
bulk-backup = az eredetik ide kerülnek: { $folder }
bulk-save = { $n } könyv mentése
bulk-saving = Mentés: { $done } / { $total }…
bulk-saved = { $n } könyv mentve
bulk-renamed = { $n } átnevezve
bulk-worse = { $n } változatlan maradt: a mentés hibákat adott volna hozzá
bulk-undone = { $n } könyv visszatéve
col-new-name = Új név
col-now = Most
col-book = Könyv
col-field = Mező
col-new = Új
