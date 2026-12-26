# ePubLift desktop — Čeština.
# Every other file has exactly these message ids (a test checks it).
# Technical tokens (EPUB, ISBN, OCR, API, Open Library, Google Books) stay as they are.

app-title = ePubLift

## Modes (same words as the web app)
mode-validate = Ověřit
mode-library = Knihovna
mode-repair = Opravit
mode-metadata = Metadata
mode-optimize = Optimalizovat
mode-ereader = Čtečka
mode-archive = Archiv
mode-restore = Obnovit
mode-import = Vytvořit EPUB
nav-modes = Režimy
nav-settings = Nastavení
coming-soon = Přijde v pozdější verzi

## Validate
choose-folder = Vybrat složku…
validate = Ověřit
stop = Zastavit
no-folder = Žádná složka
lib-hint = { $n ->
    [one] · { $n } kniha · přetáhněte sem složku
    [few] · { $n } knihy · přetáhněte sem složku
   *[other] · { $n } knih · přetáhněte sem složku
}
check-all = Zkontrolovat vše
lib-start = Vyberte složku s knihami
lib-start-hint = Vaše knihovna je složka s knihami EPUB. ePubLift si je pamatuje a znovu kontroluje jen to, co se změní. Knihy zůstávají, kde jsou.
tile-ready = Připraveno
tile-problems = Problémy
tile-repair = Oprava
repair-auto = Auto
repair-manual = Ručně
repair-auto-tip = Opravit může v těchto knihách něco spravit.
next-by-hand = Ruční oprava
by-hand-tip = Žádná automatická oprava: musí rozhodnout člověk. Seznam zjištění ukazuje, co je špatně.
col-author = Autor
col-lang = Jazyk
col-next = Další krok
col-done = Hotovo
done-repaired = Opraveno
done-optimized = Optimalizováno
done-metadata = Upraveno
tile-books = Knihy
tile-warnings = Varování
tile-errors = Chyby
progress-ready = Připraveno
progress-checking = Kontrola { $done } z { $total }
progress-done = Hotovo · knih: { $total } za { $secs } s
col-title = Název
col-format = Formát
col-size = Velikost
status-valid = Platná
status-warnings = Varování
status-errors = Chyby
status-unreadable = Nečitelná
status-checking = Kontrola
status-not-checked = Nezkontrolováno
sev-fatal = KRITICKÁ
sev-error = CHYBA
sev-warning = VAROVÁNÍ
detail-counts = · chyby: { $errors }, varování: { $warnings } · { $ms } ms
detail-none = Žádná zjištění.
detail-empty = Vyberte knihu a uvidíte její zjištění.
open-in-repair = Otevřít v Opravit
size-mb = { $mb } MB
val-empty = Otevřete knihu, nebo ji sem přetáhněte
val-hint = · přetáhněte jinou knihu a zkontrolujte ji místo této
val-start-hint = Ověřit zkontroluje jednu knihu a nic si neuchová. Chcete-li knihy uchovat a kdykoli vidět jejich problémy, dejte je do knihovny.
val-many = Přetaženo položek: { $n }. Ověřit kontroluje jednu knihu najednou.
val-next = Další krok: { $mode }
open-in-library = Otevřít v Knihovně
check-first = Zkontrolovat první
tile-epub = EPUB
tile-missing = Chybí metadata
copy-to-library = Zkopírovat do knihovny
in-library = V knihovně
choose-library = Vybrat složku knihovny…
copied-to-library = Zkopírováno do knihovny jako { $file }
library-note = Knihy v knihovně se znovu kontrolují pokaždé, když se změní.

## Metadata
open-book = Otevřít knihu…
prev-book = Předchozí kniha
next-book = Další kniha
step-unsaved = Změny ještě nejsou uloženy: nejdřív Uložit, nebo Vrátit
meta-empty = Otevřete knihu, nebo ji vyberte v Knihovně
meta-drop = Přetáhněte sem EPUB
meta-pick-validate = Vybrat v Knihovně
meta-start-hint = Nebo v Knihovně klikněte na knihu pravým tlačítkem a zvolte Otevřít v Metadatech. Přepnutí na Metadata otevře knihu, která je tam vybraná.
meta-file = · EPUB { $version } · { $mb } MB
no-cover = Bez obálky
replace-cover = Nahradit obálku…
f-title = Název
f-subtitle = Podtitul
subtitle-epub3 = Jen EPUB 3
f-author = Autor
f-translator = Překladatel
f-editor = Editor
f-illustrator = Ilustrátor
f-sort-as = Řadit jako
f-language = Jazyk
blang-none = Nenastaveno
blang-use = Použít „{ $tag }“
f-published = Vydáno
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = leden únor březen duben květen červen červenec srpen září říjen listopad prosinec
cal-months-day = ledna února března dubna května června července srpna září října listopadu prosince
cal-weekdays = po út st čt pá so ne
date-day = { $d }. { $month } { $y }
date-month = { $month } { $y }
date-none = Nenastaveno
date-year = Jen rok
date-month-only = Jen měsíc
date-clear = Vymazat
f-publisher = Nakladatel
f-series = Řada
f-isbn = ISBN
f-identifier = Identifikátor
f-subjects = Témata
f-description = Popis
desc-rich-note = Zobrazeno jako prostý text: kurzíva, tučné písmo a odkazy se po úpravě odstraní
fill-gaps = Doplnit z Open Library
fill-gaps-google = Doplnit z Google Books
enrich-busy = Hledám ISBN { $isbn }…
enrich-no-isbn = Nejdřív zadejte platné ISBN: hledá se podle ISBN
enrich-isbn-digit = Poslední číslice ISBN nesedí s ostatními: s těmito číslicemi by mělo končit na { $digit }
enrich-off = Open Library i Google Books jsou v Nastavení vypnuté
enrich-done = Doplněno z { $provider }: { $fields }. Zkontrolujte a uložte.
enrich-nothing = { $provider }: nic pro prázdná pole
enrich-lang = některá pole vynechána: nalezené vydání je v jiném jazyce
enrich-failed = Hledání selhalo: { $reason }
missing = Chybějící pole: { $n }
revert = Vrátit
save = Uložit

## Settings
settings = Nastavení
restore-defaults = Obnovit výchozí
apply-at-once = Změny platí hned
sec-appearance = Vzhled
s-theme = Motiv
theme-system = Systém
theme-light = Světlý
theme-dark = Tmavý
theme-rosegold = Růžový
theme-gold = Zlatý
s-text-size = Velikost textu
size-small = Malá
size-normal = Běžná
size-large = Velká
s-language = Jazyk
lang-system = Systém ({ $name })
sec-updates = Aktualizace
s-check = Kontrolovat
upd-launch = Při spuštění
upd-daily = Denně
upd-weekly = Týdně
upd-never = Nikdy
upd-note = Čte seznam vydání na github.com; neposílá nic o vás ani o vašich knihách. Novější verze se instaluje, jen když o to požádáte, a jen pokud platí její podpis: Aktualizovat a restartovat ji dá na místo aplikace; když do složky aplikace nelze zapisovat, Stáhnout ji uloží do Stažených souborů. Podle této verze: testovací sestavení sleduje Beta, vydání sleduje Stable.
upd-store = Tato aplikace je z Microsoft Store; aktualizace instaluje Store. ePubLift je sám nehledá.
s-channel = Kanál
upd-ch-build = Podle této verze
upd-ch-stable = Stable
upd-ch-beta = Beta
upd-check-now = Zkontrolovat
upd-checking = Kontroluji…
upd-newest = { $version } je nejnovější verze.
upd-failed = Kontrola se nezdařila: { $reason }
upd-available = Vyšel ePubLift { $version }
upd-beta = beta
upd-notes = Co je nového
upd-download = Stáhnout
upd-install = Aktualizovat a restartovat
upd-installing = Aktualizuji…
upd-install-failed = Aplikaci nelze nahradit ({ $reason }); uloženo do Stažených souborů: { $file }
upd-restart = ePubLift byl aktualizován. Ukončete ho a znovu otevřete.
upd-move-app = Přesuňte ePubLift do Aplikací, aby se mohl aktualizovat na místě.
upd-page = Stránka vydání
upd-later = Později
upd-skip = Přeskočit tuto verzi
upd-close = Zavřít
upd-downloading = Stahuji…
upd-downloaded = Staženo: { $file }
upd-dl-failed = Stažení se nezdařilo: { $reason }
upd-bad-sig = Podpis staženého souboru neplatí; soubor nebyl uložen.
upd-no-file = Tato verze zatím nemá podepsaný soubor pro tento počítač; najdete ho na stránce vydání.
upd-replace = Ukončete ePubLift a nahraďte ho novým.
upd-no-notes = Toto vydání nemá poznámky.
sec-processing = Zpracování
s-cores = Jádra
cores-note = Hromadná práce ve výchozím stavu používá všechna jádra kromě dvou.
sec-output = Výstup
s-save-to = Uložit do
save-next = Vedle knihy
save-folder = Této složky
s-folder = Složka
s-file-name = Název souboru
name-keep = Jako soubor
name-title-author = Název - Autor
name-author-title = Autor - Název
name-isbn = Na konci názvu
s-ascii = Názvy ASCII
name-example = Příklad: { $file }
choose = Vybrat…
s-target = Cíl
s-image-format = Formát obrázků
s-quality = Kvalita obrázků
s-compression = Komprese
comp-balanced = Vyvážená
comp-smallest = Nejmenší (pomalé)
comp-smallest-note = Nejmenší soubory za cenu mnohem delšího kódování: u AVIF zhruba sedmkrát déle, u knihy s mnoha obrázky minuty. Kvalita obrázků zůstává stejná. Optimalizovat ukazuje průběh a Zastavit ho ukončí, aniž by se cokoli zapsalo.
s-fonts = Písma
fonts-cut = Oříznout podle knihy
fonts-cut-note = Každé vložené písmo si ponechá jen znaky, které kniha používá. Písmo, které by knihu vykreslilo jinak nebo jehož licence to zakazuje, zůstane, jak je. Některé licence písem zakazují písmo měnit.
img-keep = Ponechat, jak jsou
opt-34-note = EPUB 3.4 je koncept: experimentální, a ne každá čtečka ho zatím podporuje.
sec-metadata = Metadata
s-on-save = Při uložení
msave-keep = Ponechat originál
msave-over = Přepsat originál
s-open-library = Open Library
s-google-books = Google Books
look-up = Hledat chybějící pole
s-api-key = Klíč API
api-key-hint = Volitelné, pro více požadavků
sec-ocr = Rozpoznávání textu (OCR)
s-models = Modely
models-ready = Staženo · { $mb } MB
delete-models = Smazat modely

## Save
save-done = Uloženo jako { $file }
save-updated = Aktualizováno: { $file }
save-over-note = Uložení přepíše originál
save-over-name = Uložení přepíše originál a pojmenuje ho { $file }
save-renamed = Přejmenováno: { $file }
save-nothing = Není co uložit: žádné pole se nezměnilo
save-required = { $field } nesmí být prázdné: EPUB to vyžaduje
save-removes = Uložení z knihy odstraní: { $fields }
save-bad-isbn = Neuloženo: ISBN není platné
save-isbn-digit = Neuloženo: poslední číslice ISBN nesedí s ostatními; s těmito číslicemi by mělo končit na { $digit }
save-isbn-uid = Neuloženo: ISBN je zároveň identifikátorem knihy. Zvolte jiný Identifikátor a uložte, pak ISBN vymažte.
save-bad-series = Neuloženo: číslo v řadě musí být číslo (4, 2.5, 1-6) a potřebuje název řady
save-bad-cover = Neuloženo: obálka musí být JPEG nebo PNG do 10 MB
save-worse = Neuloženo: výsledek měl víc chyb než kniha
save-failed = Neuloženo: { $reason }
cover-new = Nová obálka: { $file } · { $kb } KB
folder-none = Není vybrána složka

## Report
all-findings = Všechna zjištění ({ $n })
save-report = Uložit zprávu…
filter-all = Vše
filter-errors = Chyby
filter-warnings = Varování
report-saved = Zpráva uložena jako { $file }
more-kinds = + další druhy: { $n }

## Table
search-hint = Hledat
search-clear = Vymazat hledání
shown = Zobrazeno { $shown } z { $total }

## Book actions
reveal-finder = Zobrazit ve Finderu
reveal-folder = Zobrazit ve složce
revalidate = Znovu ověřit
move-to-trash = Přesunout do Koše
move-to-bin = Přesunout do Koše
trashed = { $file } přesunuto do Koše
binned = { $file } přesunuto do Koše
undo = Zpět
trash-failed = Nepřesunuto: { $reason }
put-back-failed = Nevráceno: { $reason }
open-in-metadata = Otevřít v Metadatech

## Validation profile
sec-validation = Ověření
s-profile = Profil
profile-none = Standardní
profile-dict = Slovník
profile-edupub = EDUPUB
profile-idx = Rejstřík
profile-preview = Náhled
profile-note = Kontroluje i knihy psané podle specifikace rozšíření EPUB. Většině knih stačí Standardní.
profile-on = Profil: { $name }

## Next step
go-repair = Pokračovat v Opravit
missing-fields = Chybí: { $fields }

## Unique identifier
uid-none = Žádný
uid-new-isbn = Vytvořit nový z ISBN
uid-new-short = Nový:
uid-new-random = Vytvořit nový náhodný (při uložení)

## Library
summary-checked = Zkontrolováno nových: { $new }, změněných: { $changed }
summary-moved = přesunuto: { $n }
summary-gone = už tu není: { $n }
up-to-date = Aktuální · knih: { $total }
rules-changed = Pravidla se změnila (epubveri { $version }): znovu zkontrolovat všech { $n } knih? Asi { $secs } s
recheck-all = Zkontrolovat znovu
later = Později

## Repair (texts shared with the web page)
rep-working = Pracuji…
rep-h-nothing = Nic k automatické opravě
rep-h-nothing-valid = Není co opravit
rep-nothing = Tato kniha má problémy, ale žádný nemá opravu, která by byla jistě správná — musí rozhodnout člověk. Spusťte Ověřit a uvidíte je.
rep-nothing-valid = Tento EPUB už ověřením prochází. ✓
rep-plan = Dostupné opravy: { $n } — bezpečné: { $s }, na vás: { $d }.
rep-select-all = Vybrat vše
rep-select-safe = Jen bezpečné
rep-apply = Použít vybrané opravy ({ $n })
rep-tier-safe = Bezpečná
rep-tier-decide = Na vás
rep-out-applied = Opraveno
rep-out-skipped = Přeskočeno
rep-out-reverted = Vráceno
rep-reverted-for = Automaticky vráceno: přidalo zjištění { $f }.
rep-none-applied = Žádná oprava nebyla použita, kniha je beze změny.
rep-valid = Opravená kniha prochází ověřením.
rep-revealed = Objevila se zjištění, která v knize byla vždy: { $n }. Oprava umožnila validátoru poprvé zkontrolovat její část.
rep-again = Najít další opravy →
tile-fatal = Kritické
rep-planning = Hledám opravy…
rep-not-valid = Zbývají problémy, o kterých musí rozhodnout člověk: vypíše je Ověřit.
rep-start-hint = Nebo v Knihovně vyberte knihu s chybami a přepněte na Opravit.

## Optimize
open-in-optimize = Otevřít v Optimalizovat
open-in-ereader = Otevřít ve Čtečce
go-optimize = Pokračovat v Optimalizovat
go-metadata = Pokračovat v Metadatech
tile-size = Velikost
tile-size-after = Potom
tile-change = Změna
opt-blocked-h = Zatím neoptimalizováno
opt-blocked-repair = Tato kniha má chyby: { $n }. Kniha s chybami se neoptimalizuje: převod by ji mohl zhoršit. Nejdřív ji opravte.
opt-blocked-meta = Tato kniha má chyby: { $n }, a její základní metadata jsou neúplná. Nejdřív doplňte metadata, pak ji opravte: kniha s chybami se neoptimalizuje, převod by ji mohl zhoršit.
opt-copy-note = Nic se nezapíše, dokud neuložíte; pak jako nový soubor a originál zůstane.
opt-over-note = Nic se nezapíše, dokud neuložíte; pak přes originál.
opt-warnings = Má varování: { $n }; optimalizaci nebrání.
opt-missing = Chybí metadata: { $fields }. Optimalizovat je nedoplní; Metadata ano.
opt-settings = Změnit v Nastavení
opt-checking = Kontroluji knihu…
opt-working = Optimalizuji…
opt-images = Převedeno obrázků: { $n } z { $total }
opt-stop = Zastavit
opt-stopped = Zastaveno. Nic nebylo zapsáno.
opt-images-progress = obrázky: { $n } z { $total }
opt-warnings-after = Zbývá varování: { $n }
opt-worse = Neuloženo: optimalizovaná kniha by měla chyby: { $n }.
opt-start-hint = Nebo v Knihovně vyberte platnou knihu a zvolte Optimalizovat.
why-h = Proč se změnila velikost
why-images = Obrázky: převedeno { $n } z { $total }
why-images-kept = Obrázky ponechány, jak jsou, a znovu zabaleny
why-added = Soubory, které vyžaduje EPUB 3: { $files }
why-removed = Soubory, které už nejsou potřeba: { $files }
why-changed = Textové, stylové a balíčkové soubory převedeny na EPUB 3
why-changed-kobo = Textové soubory se značkami stránek a statistik Kobo, převedené na EPUB 3
why-packaging = Nezměněné soubory, znovu zkomprimované
save-copy = Uložit jako kopii
cancel = Zrušit
preview-ready = Zatím neuloženo: uložte nebo zrušte
opt-nothing-h = Tato kniha už je optimalizovaná
opt-nothing = S aktuálním nastavením by se v ní nic nezměnilo; není co ukládat.

## About
about = O aplikaci
about-back = Zpět
rp-title = Nahlásit problém
rp-intro = Napište, co jste dělali a co se pokazilo. Pod tím je vše, co půjde s vaší poznámkou: verze aplikace, váš systém, nastavení ovlivňující výsledek, stavba otevřené knihy (nikdy její text) a chyby zobrazené od spuštění aplikace. Nic neopustí váš počítač, dokud to neotevřete na GitHubu nebo nezkopírujete.
rp-crash = ePubLift se minule nečekaně ukončil. Nahlášení nám pomůže to opravit; podrobnosti o pádu jsou níže.
rp-note = Vaše poznámka
rp-note-hint = Co jste udělali a co se stalo?
rp-with-name = Přidat název souboru knihy
rp-sent = Co se odešle
rp-github = Otevřít na GitHubu
rp-copy = Kopírovat
rp-copied = Zkopírováno. Vložte to na MobileRead nebo do e-mailu.
rp-public = Hlášení na GitHubu je veřejné.
about-desktop = Desktop
about-what = Sada nástrojů EPUB pro čtenáře a vydavatele, napsaná v Rustu: ověřte, doplňte metadata, opravte a optimalizujte své knihy.
about-license = ePubLift je svobodný software: můžete ho šířit a/nebo upravovat podle podmínek GNU Affero General Public License verze 3 nebo (podle vaší volby) jakékoli pozdější verze. Je poskytován ZCELA BEZ ZÁRUKY.
about-license-text = Text licence
about-third-party = Licence třetích stran
about-third-party-n = Licence třetích stran ({ $n })
about-source = Zdrojový kód
about-privacy-h = Soukromí
about-privacy = ePubLift pracuje na tomto počítači; vaše knihy se nikdy nenahrávají. Online jdou jen dvě věci: kontrola aktualizací se ptá github.com, zda existuje novější verze; Doplnit pošle ISBN knihy do Open Library nebo Google Books, když o to požádáte. Ani jedno neposílá vaše knihy.
about-privacy-store = ePubLift pracuje na tomto počítači; vaše knihy se nikdy nenahrávají. Online jde jen jedna věc: Doplnit pošle ISBN knihy do Open Library nebo Google Books, když o to požádáte. Vaše knihy neposílá. Aplikaci aktualizuje Microsoft Store.
about-support-h = Podpořte ePubLift
about-support = ePubLift je zdarma a zdarma zůstane, bez reklam a sledování. Pokud vám pomáhá, můžete podpořit jeho vývoj.

## eReader
ere-run = Připravit pro Kobo
ere-note = Vytvoří kopii pro Kobo (.kepub.epub) se značkami stránek a statistik čtení Kobo; samotná kniha zůstane. Nic se nezapíše, dokud neuložíte.
ere-blocked-h = Zatím není připravena pro čtečku
ere-blocked-repair = Tato kniha má chyby: { $n }. Kniha s chybami se pro čtečku nepřevádí: převod by ji mohl zhoršit. Nejdřív ji opravte.
ere-blocked-meta = Tato kniha má chyby: { $n }, a její základní metadata jsou neúplná. Nejdřív doplňte metadata, pak ji opravte: kniha s chybami se pro čtečku nepřevádí.
ere-missing = Chybí metadata: { $fields }. V knihovně čtečky bude prázdné místo; Metadata je mohou doplnit.
ere-worse = Neuloženo: kopie pro Kobo by měla chyby: { $n }.
ere-working = Připravuji kopii pro Kobo…
kobo-webp-note = Kobo zobrazí obrázky WebP jen s nainstalovaným pluginem WebP; bez něj jsou prázdné. Ponechte je, jak jsou, pokud ho vaše Kobo nemá.
s-book-styles = Styly knihy
kobo-styles-kept = Zachované
kobo-styles-kepubify = Jako kepubify
img-jpeg-note = Obrázky WebP, AVIF a JPEG XL se stanou JPEG (PNG, jsou-li bezztrátové nebo průhledné); obrázky JPEG a PNG zůstanou, jak jsou. Kniha se může zvětšit.
ere-start-hint = Nebo v Knihovně vyberte platnou knihu a zvolte Čtečka.
opt-errors-stay = Tato kniha má chyby, které Opravit neopraví: { $n }; zvládne to jen člověk. Optimalizovat je neopraví a v knize zůstanou; výsledek se uloží, jen pokud žádný druh chyb nepřibude.
ere-errors-stay = Tato kniha má chyby, které Opravit neopraví: { $n }; zvládne to jen člověk. Kopie pro Kobo je ponechá; uloží se, jen pokud žádný druh chyb nepřibude.
opt-run-anyway = Přesto optimalizovat
ere-run-anyway = Přesto připravit pro Kobo
opt-errors-left = Zbývá chyb: { $n }, všechny už v knize byly
opt-alt-revealed = EPUB 3 žádá alternativní text u obrázků ({ $n }), což EPUB 2 nekontroloval
opt-rose = Neuloženo: optimalizace by přidala chyby těchto druhů: { $kinds }
ere-rose = Neuloženo: kopie pro Kobo by přidala chyby těchto druhů: { $kinds }
arc-archive = Archivovat
open-archive = Otevřít archiv…
arc-empty-restore = Otevřete archiv .eparc
arc-start-hint-archive = Kniha se zabalí do menšího archivu .eparc; samotné knihy se to nedotkne.
arc-start-hint-restore = Kniha z archivu .eparc se vrátí jako EPUB a každý soubor se porovná s archivem.
arc-note-archive = Nic se nezapíše, dokud neuložíte. Než se archiv nabídne, znovu se tu otevře a každý soubor se porovná se souborem knihy.
arc-note-restore = Nic se nezapíše, dokud neuložíte. Každý soubor se porovná s kontrolním součtem, který archiv zaznamenal.
arc-verified-archive = Znovu otevřeno ke kontrole: všechny soubory knihy ({ $n }) se vrátily bajt po bajtu.
arc-verified-restore = Všechny soubory ({ $n }) odpovídají kontrolním součtům archivu.
arc-content-exact = Obsah je stejný; kontejner .epub se zapíše znovu, takže soubor jako celek nemusí být totožný.
arc-restored-valid = Obnovená kniha prochází ověřením.
arc-restored-errors = Obnovená kniha má chyby: { $n }; měla je už při archivaci.
arc-working-archive = Archivuji a kontroluji…
arc-working-restore = Obnovuji…
open-in-archive = Otevřít v Archivu
arc-drop-restore = Přetáhněte sem archiv .eparc
about-engines-h = Jádra
eng-epubveri = Validátor: kontroluje knihu podle specifikace EPUB
eng-epubsana = Opravář: navrhuje opravy a použije ty, které zvolíte
eng-imagoverto = Obrázky: převádí je a ponechá originál, když je lepší
eng-kepubverto = Kobo: připraví kopii pro čtečku (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Zrušit
ok = OK
bat-key = { $n ->
    [one] Opravit tuto knihu
   *[other] Opravit tyto knihy ({ $n })
}
bat-ask = Opravit knihy ({ $n }) na místě? Originály půjdou do { $folder }
bat-go = Bezpečné opravy
bat-go-all = Všechny opravy
bat-running = Opravuji { $done } z { $total }…
bat-repaired = Opraveno knih: { $n }
bat-left = stále s chybami: { $n }
bat-untouched = potřebují rozhodnutí v Opravit: { $n }
bat-unchanged = nebylo co opravit: { $n }
bat-failed = Selhalo: { $n }: { $reason }
bat-stopped = zastaveno
bat-show = Zobrazit originály
bat-undone = Vráceno originálů: { $n }
organize = Uspořádat podle autora
org-reading = Čtu autory: { $done } z { $total }
org-plan = Knih: { $n } → složek autorů: { $folders }
org-in-place = už na místě: { $n }
org-no-author = bez autora zůstávají: { $n }
org-nothing = Každá kniha je ve složce svého autora
org-go = Přesunout knihy ({ $n })
org-moving = Přesouvám knihy…
org-moved = Přesunuto knih: { $n }
org-failed = Nepřesunuto: { $n }: { $reason }
org-undone = Vráceno knih: { $n }
org-style-name = Jméno Příjmení
org-style-sort = Příjmení, Jméno
col-folder = Složka
col-file = Soubor
col-now-in = Nyní v

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Přejmenovat
bulk-edit-key = Upravit metadata
bulk-scope-chosen = { $n ->
    [one] Vybraná kniha
   *[other] Vybrané knihy ({ $n })
}
bulk-scope-shown = { $n ->
    [one] Zobrazená kniha
   *[other] Zobrazené knihy ({ $n })
}
bulk-scope-all = Nic není vybráno: všechny zobrazené knihy ({ $n })
tick-row = Vybrat tuto knihu; se Shiftem i knihy mezi nimi
tick-all = Vybrat všechny zobrazené knihy
tick-none = Zrušit výběr
chosen-count = Vybráno: { $n }
bulk-rename-menu = { $n ->
    [one] Přejmenovat…
   *[other] Přejmenovat knihy ({ $n })…
}
bulk-edit-menu = { $n ->
    [one] Upravit metadata 1 knihy…
   *[other] Upravit metadata knih ({ $n })…
}
bulk-reading = Čtu metadata: { $done } z { $total }
bulk-by-title = Název - Autor
bulk-by-author = Autor - Název
bulk-rename-plan = Nových názvů: { $n }
bulk-same-name = už takto pojmenováno: { $n }
bulk-no-title = bez názvu si ponechávají jméno: { $n }
bulk-unreadable = nelze přečíst: { $n }
bulk-rename-nothing = Každá kniha už je takto pojmenovaná
bulk-rename-go = Přejmenovat knihy ({ $n })
bulk-form = { $n ->
    [one] Upravit 1 knihu
   *[other] Upravit knihy ({ $n })
}
bulk-form-hint = { $n ->
    [one] Změňte tato pole v této knize. Pole ponechané na Ponechat zůstane, jak je.
   *[other] Změňte tato pole ve všech knihách ({ $n }). Pole ponechané na Ponechat zůstane, jak ho má každá kniha.
}
bulk-keep = Ponechat
bulk-set = Nastavit na
bulk-clear = Vymazat
bulk-number = Číslovat od
bulk-add = Přidat
bulk-remove = Odebrat
bulk-replace = Nahradit
f-series-number = Číslo v řadě
bulk-hint-list = Oddělte znakem ;
bulk-hint-language = např. en, cs, pt-BR
bulk-rename-too = Přejmenovat i soubory
bulk-preview = Náhled
bulk-back = Zpět
bulk-empty = Pole nastavené na hodnotu ji potřebuje
bulk-bad-number = Počáteční číslo v řadě musí být celé číslo
bulk-bad-language = Jazyk není jazykový štítek (en, cs, pt-BR)
bulk-nothing-chosen = Zvolte pole ke změně, nebo Přejmenovat i soubory
bulk-file-name = Název souboru
bulk-change = Mění se knih: { $n }
bulk-same = tyto hodnoty už mají: { $n }
bulk-refused-n = přeskočeno: { $n }
bulk-refused = přeskočeno
bulk-refused-required = přeskočeno: kniha potřebuje název a jazyk
bulk-refused-series = přeskočeno: číslo potřebuje název řady
bulk-nothing = Není co měnit
bulk-backup = originály půjdou do { $folder }
bulk-save = Uložit knihy ({ $n })
bulk-saving = Ukládám { $done } z { $total }…
bulk-saved = Uloženo knih: { $n }
bulk-renamed = přejmenováno: { $n }
bulk-worse = ponecháno beze změny: { $n }; uložení by přidalo chyby
bulk-undone = Vráceno knih: { $n }
col-new-name = Nový název
col-now = Nyní
col-book = Kniha
col-field = Pole
col-new = Nové
