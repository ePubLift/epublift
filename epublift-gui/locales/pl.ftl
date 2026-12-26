# ePubLift desktop — polski. Te same identyfikatory co en.ftl.

app-title = ePubLift

## Tryby
mode-validate = Sprawdź
mode-library = Biblioteka
mode-repair = Napraw
mode-metadata = Metadane
mode-optimize = Optymalizuj
mode-ereader = Czytnik
mode-archive = Archiwum
mode-restore = Przywróć
mode-import = Utwórz EPUB
nav-modes = Tryby
nav-settings = Ustawienia
coming-soon = Pojawi się w kolejnej wersji

## Sprawdź
choose-folder = Wybierz folder…
validate = Sprawdź
stop = Zatrzymaj
no-folder = Brak folderu
lib-hint = { $n ->
    [one] · { $n } książka · upuść tu folder
    [few] · { $n } książki · upuść tu folder
   *[other] · { $n } książek · upuść tu folder
}
check-all = Sprawdź wszystkie
lib-start = Wybierz folder ze swoimi książkami
lib-start-hint = Twoja biblioteka to folder z książkami EPUB. ePubLift je zapamiętuje i ponownie sprawdza tylko to, co się zmienia. Książki zostają tam, gdzie są.
tile-ready = Gotowe
tile-problems = Problemy
tile-repair = Naprawa
repair-auto = Auto
repair-manual = Ręcznie
repair-auto-tip = Napraw może coś poprawić w tych książkach.
next-by-hand = Naprawa ręczna
by-hand-tip = Brak automatycznej poprawki: musi zdecydować człowiek. Lista ustaleń pokazuje, co jest nie tak.
col-author = Autor
col-lang = Język
col-next = Następny krok
col-done = Zrobione
done-repaired = Naprawiono
done-optimized = Zoptymalizowano
done-metadata = Edytowano
tile-books = Książki
tile-warnings = Ostrzeżenia
tile-errors = Błędy
progress-ready = Gotowe
progress-checking = Sprawdzanie { $done } z { $total }
progress-done = { $total ->
    [one] Gotowe · { $total } książka w { $secs } s
    [few] Gotowe · { $total } książki w { $secs } s
   *[other] Gotowe · { $total } książek w { $secs } s
}
col-title = Tytuł
col-format = Format
col-size = Rozmiar
status-valid = Poprawna
status-warnings = Ostrzeżenia
status-errors = Błędy
status-unreadable = Nieczytelna
status-checking = Sprawdzanie
status-not-checked = Niesprawdzona
sev-fatal = KRYTYCZNY
sev-error = BŁĄD
sev-warning = OSTRZEŻENIE
detail-counts = · { $errors ->
    [one] { $errors } błąd
    [few] { $errors } błędy
   *[other] { $errors } błędów
}, { $warnings ->
    [one] { $warnings } ostrzeżenie
    [few] { $warnings } ostrzeżenia
   *[other] { $warnings } ostrzeżeń
} · { $ms } ms
detail-none = Brak ustaleń.
detail-empty = Wybierz książkę, aby zobaczyć ustalenia.
open-in-repair = Otwórz w Napraw
size-mb = { $mb } MB
val-empty = Otwórz książkę lub upuść ją tutaj
val-hint = · upuść inną książkę, aby sprawdzić ją zamiast tej
val-start-hint = Sprawdź sprawdza jedną książkę i niczego nie zachowuje. Aby zachować książki i widzieć ich problemy w każdej chwili, dodaj je do swojej biblioteki.
val-many = { $n ->
    [one] Upuszczono { $n } element: Sprawdź sprawdza jedną książkę naraz.
    [few] Upuszczono { $n } elementy: Sprawdź sprawdza jedną książkę naraz.
   *[other] Upuszczono { $n } elementów: Sprawdź sprawdza jedną książkę naraz.
}
val-next = Następny krok: { $mode }
open-in-library = Otwórz w Biblioteka
check-first = Sprawdź pierwszą
tile-epub = EPUB
tile-missing = Brakujące metadane
copy-to-library = Kopiuj do biblioteki
in-library = W bibliotece
choose-library = Wybierz folder biblioteki…
copied-to-library = Skopiowano do biblioteki jako { $file }
library-note = Książki w bibliotece są ponownie sprawdzane, gdy tylko się zmienią.

## Metadane
open-book = Otwórz książkę…
prev-book = Poprzednia książka
next-book = Następna książka
step-unsaved = Niezapisane zmiany: najpierw zapisz albo cofnij
meta-empty = Otwórz książkę lub wybierz ją w Biblioteka
meta-drop = Upuść tu plik EPUB
meta-pick-validate = Wybierz w Biblioteka
meta-start-hint = Albo w Biblioteka kliknij książkę prawym przyciskiem i wybierz „Otwórz w Metadane”. Książka wybrana w Biblioteka otwiera się po przejściu do Metadane.
meta-file = · EPUB { $version } · { $mb } MB
no-cover = Brak okładki
replace-cover = Zmień okładkę…
f-title = Tytuł
f-subtitle = Podtytuł
subtitle-epub3 = Tylko EPUB 3
f-author = Autor
f-translator = Tłumaczenie
f-editor = Redakcja
f-illustrator = Ilustracje
f-sort-as = Sortuj jako
f-language = Język
blang-none = Nie podano
blang-use = Użyj „{ $tag }”
f-published = Wydano
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = styczeń luty marzec kwiecień maj czerwiec lipiec sierpień wrzesień październik listopad grudzień
cal-months-day = stycznia lutego marca kwietnia maja czerwca lipca sierpnia września października listopada grudnia
cal-weekdays = pn wt śr cz pt so nd
date-day = { $d } { $month } { $y }
date-month = { $month } { $y }
date-none = Nie podano
date-year = Tylko rok
date-month-only = Tylko miesiąc
date-clear = Wyczyść
f-publisher = Wydawca
f-series = Seria
f-isbn = ISBN
f-identifier = Identyfikator
f-subjects = Tematy
f-description = Opis
desc-rich-note = Pokazany jako zwykły tekst: po edycji kursywa, pogrubienie i linki znikną
fill-gaps = Uzupełnij z Open Library
fill-gaps-google = Uzupełnij z Google Books
enrich-busy = Wyszukiwanie ISBN { $isbn }…
enrich-no-isbn = Najpierw wpisz poprawny ISBN: wyszukiwanie odbywa się po ISBN
enrich-isbn-digit = Ostatnia cyfra ISBN nie zgadza się z pozostałymi: przy tych cyfrach powinna to być { $digit }
enrich-off = Open Library i Google Books są wyłączone w Ustawieniach
enrich-done = Uzupełniono z { $provider }: { $fields }. Sprawdź i zapisz.
enrich-nothing = { $provider }: brak danych dla pustych pól
enrich-lang = niektóre pola pominięto: znalezione wydanie jest w innym języku
enrich-failed = Wyszukiwanie nie powiodło się: { $reason }
missing = { $n ->
    [one] Brakuje { $n } pola
    [few] Brakuje { $n } pól
   *[other] Brakuje { $n } pól
}
revert = Cofnij
save = Zapisz

## Ustawienia
settings = Ustawienia
restore-defaults = Przywróć domyślne
apply-at-once = Zmiany działają od razu
sec-appearance = Wygląd
s-theme = Motyw
theme-system = Systemowy
theme-light = Jasny
theme-dark = Ciemny
theme-rosegold = Różowy
theme-gold = Złoty
s-text-size = Rozmiar tekstu
size-small = Mały
size-normal = Normalny
size-large = Duży
s-language = Język
lang-system = Systemowy ({ $name })
sec-updates = Aktualizacje
s-check = Sprawdzaj
upd-launch = Przy starcie
upd-daily = Codziennie
upd-weekly = Co tydzień
upd-never = Nigdy
upd-note = Czyta listę wersji na github.com; nie wysyła niczego o Tobie ani Twoich książkach. Nowa wersja jest instalowana tylko na Twoje żądanie i tylko wtedy, gdy podpis się zgadza: Aktualizuj i uruchom ponownie wstawia ją w miejsce aplikacji; gdy do folderu aplikacji nie można zapisywać, Pobierz zapisuje ją w Pobranych. Według tej wersji: wersja testowa śledzi Beta, wydanie śledzi Stabilne.
upd-store = Ta aplikacja pochodzi z Microsoft Store i to Store instaluje jej aktualizacje. ePubLift sam ich nie szuka.
s-channel = Kanał
upd-ch-build = Według tej wersji
upd-ch-stable = Stabilne
upd-ch-beta = Beta
upd-check-now = Sprawdź teraz
upd-checking = Sprawdzanie…
upd-newest = { $version } to najnowsza wersja.
upd-failed = Nie udało się sprawdzić: { $reason }
upd-available = Jest ePubLift { $version }
upd-beta = beta
upd-notes = Co nowego
upd-download = Pobierz
upd-install = Aktualizuj i uruchom ponownie
upd-installing = Aktualizowanie…
upd-install-failed = Nie udało się zastąpić aplikacji ({ $reason }); zapisano w Pobranych: { $file }
upd-restart = ePubLift został zaktualizowany. Zamknij go i otwórz ponownie.
upd-move-app = Przenieś ePubLift do Aplikacji, aby aktualizować go na miejscu.
upd-page = Strona wersji
upd-later = Później
upd-skip = Pomiń tę wersję
upd-close = Zamknij
upd-downloading = Pobieranie…
upd-downloaded = Pobrano: { $file }
upd-dl-failed = Nie udało się pobrać: { $reason }
upd-bad-sig = Podpis pobranego pliku się nie zgadza; nie został zapisany.
upd-no-file = Ta wersja nie ma jeszcze podpisanego pliku dla tego komputera; jest na stronie wersji.
upd-replace = Zamknij ePubLift i zastąp go nowym.
upd-no-notes = Ta wersja nie ma notatek.
sec-processing = Przetwarzanie
s-cores = Rdzenie
cores-note = Praca wsadowa domyślnie używa wszystkich rdzeni oprócz dwóch.
sec-output = Wynik
s-save-to = Zapisz w
save-next = Obok książki
save-folder = W tym folderze
s-folder = Folder
s-file-name = Nazwa pliku
name-keep = Jak plik
name-title-author = Tytuł - Autor
name-author-title = Autor - Tytuł
name-isbn = Na końcu nazwy
s-ascii = Nazwy ASCII
name-example = Przykład: { $file }
choose = Wybierz…
s-target = Cel
s-image-format = Format obrazu
s-quality = Jakość obrazu
s-compression = Kompresja
comp-balanced = Zrównoważona
comp-smallest = Najmniejsze (wolno)
comp-smallest-note = Najmniejsze pliki kosztem znacznie dłuższego kodowania: dla AVIF około siedem razy dłużej, minuty dla książki z wieloma ilustracjami. Jakość obrazu się nie zmienia. Optymalizuj pokazuje postęp, a Zatrzymaj kończy bez zapisywania czegokolwiek.
s-fonts = Czcionki
fonts-cut = Przytnij do książki
fonts-cut-note = Każda osadzona czcionka zachowuje tylko znaki używane w książce. Czcionka, która rysowałaby książkę inaczej albo której licencja tego zabrania, zostaje bez zmian. Niektóre licencje zabraniają zmieniania czcionek.
img-keep = Bez zmian
opt-34-note = EPUB 3.4 to szkic: eksperymentalny, jeszcze nie każdy czytnik go obsługuje.
sec-metadata = Metadane
s-on-save = Przy zapisie
msave-keep = Zachowaj oryginał
msave-over = Nadpisz oryginał
s-open-library = Open Library
s-google-books = Google Books
look-up = Wyszukaj brakujące pola
s-api-key = Klucz API
api-key-hint = Opcjonalny, dla większej liczby zapytań
sec-ocr = Rozpoznawanie tekstu (OCR)
s-models = Modele
models-ready = Pobrane · { $mb } MB
delete-models = Usuń modele

## Save
save-done = Zapisano jako { $file }
save-updated = Zaktualizowano { $file }
save-over-note = Zapis nadpisuje oryginał
save-over-name = Zapis zastępuje oryginał, nowa nazwa: { $file }
save-renamed = Zmieniono nazwę: { $file }
save-nothing = Nie ma czego zapisać: żadne pole się nie zmieniło
save-required = Pole { $field } nie może być puste: wymaga go EPUB
save-removes = Zapis usunie z książki: { $fields }
save-bad-isbn = Nie zapisano: ISBN jest nieprawidłowy
save-isbn-digit = Nie zapisano: ostatnia cyfra ISBN nie zgadza się z pozostałymi; przy tych cyfrach powinna to być { $digit }
save-isbn-uid = Nie zapisano: ISBN jest też identyfikatorem książki. Wybierz inny identyfikator i zapisz, a potem wyczyść ISBN.
save-bad-series = Nie zapisano: numer w serii musi być liczbą (4, 2.5, 1-6) i wymaga nazwy serii
save-bad-cover = Nie zapisano: okładka musi być plikiem JPEG lub PNG do 10 MB
save-worse = Nie zapisano: wynik miał więcej błędów niż książka
save-failed = Nie zapisano: { $reason }
cover-new = Nowa okładka: { $file } · { $kb } KB
folder-none = Nie wybrano folderu

## Report
all-findings = Wszystkie ustalenia ({ $n })
save-report = Zapisz raport…
filter-all = Wszystko
filter-errors = Błędy
filter-warnings = Ostrzeżenia
report-saved = Raport zapisano jako { $file }
more-kinds = { $n ->
    [one] + jeszcze { $n } rodzaj
    [few] + jeszcze { $n } rodzaje
   *[other] + jeszcze { $n } rodzajów
}

## Table
search-hint = Szukaj
search-clear = Wyczyść wyszukiwanie
shown = Widoczne: { $shown } z { $total }

## Book actions
reveal-finder = Pokaż w Finderze
reveal-folder = Pokaż w folderze
revalidate = Sprawdź ponownie
move-to-trash = Przenieś do kosza
move-to-bin = Przenieś do Kosza
trashed = { $file } przeniesiono do kosza
binned = { $file } przeniesiono do Kosza
undo = Cofnij
trash-failed = Nie przeniesiono: { $reason }
put-back-failed = Nie przywrócono: { $reason }
open-in-metadata = Otwórz w Metadane

## Validation profile
sec-validation = Sprawdzanie
s-profile = Profil
profile-none = Standardowy
profile-dict = Słownik
profile-edupub = EDUPUB
profile-idx = Indeks
profile-preview = Podgląd
profile-note = Sprawdza też książki napisane według specyfikacji rozszerzenia EPUB. Większości książek wystarcza profil standardowy.
profile-on = Profil: { $name }

## Next step
go-repair = Przejdź do Napraw
missing-fields = Brak: { $fields }

## Unique identifier
uid-none = Brak
uid-new-isbn = Utwórz nowy z ISBN
uid-new-short = Nowy:
uid-new-random = Utwórz nowy losowy (przy zapisie)

## Library
summary-checked = Sprawdzono nowe: { $new }, zmienione: { $changed }
summary-moved = Przeniesione: { $n }
summary-gone = Już nieobecne: { $n }
up-to-date = Aktualne · książki: { $total }
rules-changed = Zmieniły się reguły (epubveri { $version }): sprawdzić ponownie wszystkie książki ({ $n })? Około { $secs } s
recheck-all = Sprawdź ponownie
later = Później

## Repair (texts shared with the web page)
rep-working = Pracuję…
rep-h-nothing = Nic do automatycznej naprawy
rep-h-nothing-valid = Nic do naprawy
rep-nothing = Ta książka ma problemy, ale żaden nie ma poprawki, która na pewno jest właściwa — musi zdecydować człowiek. Uruchom Sprawdź, aby je zobaczyć.
rep-nothing-valid = Ten EPUB już przechodzi walidację. ✓
rep-plan = Dostępne poprawki: { $n } — bezpieczne: { $s }, wymagające decyzji: { $d }.
rep-select-all = Zaznacz wszystko
rep-select-safe = Tylko bezpieczne
rep-apply = Zastosuj zaznaczone poprawki ({ $n })
rep-tier-safe = Bezpieczna
rep-tier-decide = Twoja decyzja
rep-out-applied = Naprawiono
rep-out-skipped = Pominięto
rep-out-reverted = Cofnięto
rep-reverted-for = Cofnięto automatycznie: dodawała zgłoszenie { $f }.
rep-none-applied = Nie zastosowano żadnej poprawki — książka się nie zmieniła.
rep-valid = Naprawiona książka przechodzi walidację.
rep-revealed = Pojawiło się jeszcze { $n } zgłoszeń, które zawsze były w książce: poprawka pozwoliła walidatorowi po raz pierwszy sprawdzić jej część.
rep-again = Znajdź więcej poprawek →
tile-fatal = Krytyczne
rep-planning = Szukanie poprawek…
rep-not-valid = Zostały problemy, o których musi zdecydować człowiek: Sprawdź je pokazuje.
rep-start-hint = Albo w Biblioteka wybierz książkę z błędami i przejdź do Napraw.

## Optimize
open-in-optimize = Otwórz w Optymalizuj
open-in-ereader = Otwórz w Czytnik
go-optimize = Przejdź do Optymalizuj
go-metadata = Przejdź do Metadane
tile-size = Rozmiar
tile-size-after = Po
tile-change = Zmiana
opt-blocked-h = Jeszcze nie do optymalizacji
opt-blocked-repair = Ta książka ma { $n } błędów. Książka z błędami nie jest optymalizowana: konwersja może ją pogorszyć. Najpierw ją napraw.
opt-blocked-meta = Ta książka ma { $n } błędów i niepełne podstawowe metadane. Najpierw uzupełnij metadane, potem ją napraw: książka z błędami nie jest optymalizowana, konwersja może ją pogorszyć.
opt-copy-note = Nic nie jest zapisywane, dopóki nie zapiszesz; wtedy jako nowy plik, oryginał zostaje.
opt-over-note = Nic nie jest zapisywane, dopóki nie zapiszesz; wtedy na oryginale.
opt-warnings = Ma { $n } ostrzeżeń; nie blokują optymalizacji.
opt-missing = Brakujące metadane: { $fields }. Optymalizacja ich nie doda; Metadane mogą.
opt-settings = Zmień w Ustawieniach
opt-checking = Sprawdzanie książki…
opt-working = Optymalizowanie…
opt-images = Przekonwertowano { $n } z { $total } obrazów
opt-stop = Zatrzymaj
opt-stopped = Zatrzymano. Nic nie zostało zapisane.
opt-images-progress = obrazy: { $n } z { $total }
opt-warnings-after = Zostało { $n } ostrzeżeń
opt-worse = Nie zapisano: zoptymalizowana książka miałaby { $n } błędów.
opt-start-hint = Albo w Biblioteka wybierz poprawną książkę i przejdź do Optymalizuj.
why-h = Dlaczego zmienił się rozmiar
why-images = Obrazy: przekonwertowano { $n } z { $total }
why-images-kept = Obrazy: bez zmian, spakowane ponownie
why-added = Pliki wymagane przez EPUB 3: { $files }
why-removed = Pliki już niepotrzebne: { $files }
why-changed = Pliki tekstu, stylów i pakietu dostosowane do EPUB 3
why-changed-kobo = Pliki tekstu ze znacznikami stron i statystyk Kobo, dostosowane do EPUB 3
why-packaging = Niezmienione pliki, skompresowane ponownie
save-copy = Zapisz jako kopię
cancel = Odrzuć
preview-ready = Jeszcze nie zapisano: zapisz albo odrzuć
opt-nothing-h = Ta książka jest już zoptymalizowana
opt-nothing = Przy obecnych ustawieniach nic by się w niej nie zmieniło; nie ma czego zapisywać.

## About
about = O programie
about-back = Wstecz
rp-title = Zgłoś problem
rp-intro = Opisz, co robiłeś i co poszło nie tak. Poniżej jest wszystko, co zostanie dołączone do notatki: wersja aplikacji, twój system, ustawienia wpływające na wynik, budowa otwartej książki (nigdy jej tekst) i błędy pokazane od uruchomienia aplikacji. Nic nie opuści twojego komputera, dopóki nie otworzysz tego w GitHubie lub nie skopiujesz.
rp-crash = Ostatnio ePubLift zamknął się nieoczekiwanie. Zgłoszenie pomoże nam to naprawić; szczegóły awarii są poniżej.
rp-note = Twoja notatka
rp-note-hint = Co zrobiłeś i co się stało?
rp-with-name = Dołącz nazwę pliku książki
rp-sent = Co zostanie wysłane
rp-github = Otwórz w GitHubie
rp-copy = Kopiuj
rp-copied = Skopiowano. Wklej to na MobileRead lub do e-maila.
rp-public = Zgłoszenie w GitHubie jest publiczne.
about-desktop = Desktop
about-what = Zestaw narzędzi EPUB dla czytelników i wydawców, napisany w Rust: sprawdzaj, uzupełniaj metadane, naprawiaj i optymalizuj książki.
about-license = ePubLift jest wolnym oprogramowaniem: możesz je rozpowszechniać i/lub modyfikować na warunkach GNU Affero General Public License w wersji 3 lub (według uznania) dowolnej późniejszej. Jest dostarczany BEZ JAKIEJKOLWIEK GWARANCJI.
about-license-text = Tekst licencji
about-third-party = Licencje stron trzecich
about-third-party-n = Licencje stron trzecich ({ $n })
about-source = Kod źródłowy
about-privacy-h = Prywatność
about-privacy = ePubLift działa na tym komputerze; Twoje książki nigdy nie są wysyłane. Tylko dwie rzeczy łączą się z siecią: sprawdzanie aktualizacji pyta github.com o nowszą wersję; Uzupełnianie wysyła na Twoje żądanie numer ISBN książki do Open Library lub Google Books. Żadna z nich nie wysyła Twoich książek.
about-privacy-store = ePubLift działa na tym komputerze; Twoje książki nigdy nie są wysyłane. Tylko jedna rzecz łączy się z siecią: Uzupełnianie wysyła na Twoje żądanie numer ISBN książki do Open Library lub Google Books. Nie wysyła Twoich książek. Aplikację aktualizuje Microsoft Store.
about-support-h = Wesprzyj ePubLift
about-support = ePubLift jest darmowy i taki pozostanie, bez reklam i śledzenia. Jeśli Ci pomaga, możesz wesprzeć jego rozwój.

## eReader
ere-run = Przygotuj dla Kobo
ere-note = Tworzy kopię dla Kobo (.kepub.epub) ze znacznikami stron i statystyk czytania Kobo; sama książka zostaje. Nic nie jest zapisywane, dopóki nie zapiszesz.
ere-blocked-h = Jeszcze nie gotowa na czytnik
ere-blocked-repair = Ta książka ma { $n } błędów. Książka z błędami nie jest konwertowana na czytnik: może się pogorszyć. Najpierw ją napraw.
ere-blocked-meta = Ta książka ma { $n } błędów i niepełne podstawowe metadane. Najpierw uzupełnij metadane, potem ją napraw: książka z błędami nie jest konwertowana na czytnik.
ere-missing = Brakujące metadane: { $fields }. W bibliotece czytnika będą puste; Metadane mogą je uzupełnić.
ere-worse = Nie zapisano: kopia dla Kobo miałaby { $n } błędów.
ere-working = Przygotowywanie kopii dla Kobo…
kobo-webp-note = Kobo wyświetla obrazy WebP tylko z zainstalowaną wtyczką WebP; bez niej są puste. Zostaw je bez zmian, jeśli Twój Kobo jej nie ma.
s-book-styles = Style książki
kobo-styles-kept = Zachowane
kobo-styles-kepubify = Jak kepubify
img-jpeg-note = Obrazy WebP, AVIF i JPEG XL stają się JPEG (PNG, gdy są bezstratne lub przezroczyste); obrazy JPEG i PNG zostają bez zmian. Książka może się powiększyć.
ere-start-hint = Albo w Biblioteka wybierz poprawną książkę i przejdź do Czytnik.
opt-errors-stay = Ta książka ma { $n } błędów, których Napraw nie usunie; może to zrobić tylko człowiek. Optymalizacja ich nie usuwa i zostają w książce; wynik zapisuje się tylko, jeśli żaden rodzaj błędu nie wzrośnie.
ere-errors-stay = Ta książka ma { $n } błędów, których Napraw nie usunie; może to zrobić tylko człowiek. Kopia dla Kobo je zachowa; zapisuje się tylko, jeśli żaden rodzaj błędu nie wzrośnie.
opt-run-anyway = Optymalizuj mimo to
ere-run-anyway = Przygotuj dla Kobo mimo to
opt-errors-left = Zostało { $n } błędów, wszystkie były już w książce
opt-alt-revealed = EPUB 3 wymaga tekstu alt przy { $n } obrazach, czego EPUB 2 nie sprawdzał
opt-rose = Nie zapisano: optymalizacja dodałaby błędy tych rodzajów: { $kinds }
ere-rose = Nie zapisano: kopia dla Kobo dodałaby błędy tych rodzajów: { $kinds }
arc-archive = Archiwizuj
open-archive = Otwórz archiwum…
arc-empty-restore = Otwórz archiwum .eparc
arc-start-hint-archive = Książka zostaje spakowana do mniejszego archiwum .eparc; sama książka pozostaje nietknięta.
arc-start-hint-restore = Książka z archiwum .eparc wraca jako EPUB; każdy plik jest sprawdzany względem archiwum.
arc-note-archive = Nic nie zostanie zapisane przed zapisem. Zanim archiwum zostanie zaproponowane, jest tu ponownie otwierane, a każdy plik porównywany z plikiem książki.
arc-note-restore = Nic nie zostanie zapisane przed zapisem. Każdy plik jest sprawdzany sumą kontrolną zapisaną w archiwum.
arc-verified-archive = Ponownie otwarte dla sprawdzenia: wszystkie { $n } plików książki wróciło bajt w bajt.
arc-verified-restore = Wszystkie { $n } plików zgadza się z sumami kontrolnymi archiwum.
arc-content-exact = Treść jest taka sama; kontener .epub jest zapisywany od nowa, więc plik jako całość może się różnić.
arc-restored-valid = Przywrócona książka przechodzi walidację.
arc-restored-errors = Przywrócona książka ma { $n } błędów; miała je już przy archiwizacji.
arc-working-archive = Archiwizacja i sprawdzanie…
arc-working-restore = Przywracanie…
open-in-archive = Otwórz w Archiwum
arc-drop-restore = Upuść tutaj archiwum .eparc
about-engines-h = Silniki
eng-epubveri = Walidator: sprawdza książkę według specyfikacji EPUB
eng-epubsana = Naprawiacz: proponuje poprawki i stosuje wybrane
eng-imagoverto = Obrazy: konwertuje je, zachowując oryginał, gdy jest lepszy
eng-kepubverto = Kobo: przygotowuje kopię na czytnik (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Anuluj
ok = OK
bat-key = { $n ->
    [one] Napraw tę książkę
   *[other] Napraw te książki ({ $n })
}
bat-ask = Naprawić książki ({ $n }) na miejscu? Oryginały trafią do { $folder }
bat-go = Bezpieczne poprawki
bat-go-all = Wszystkie poprawki
bat-running = Naprawianie: { $done } z { $total }…
bat-repaired = Naprawione: { $n }
bat-left = Nadal z błędami: { $n }
bat-untouched = Wymagają decyzji w Napraw: { $n }
bat-unchanged = Bez niczego do poprawy: { $n }
bat-failed = Nieudane: { $n }: { $reason }
bat-stopped = zatrzymano
bat-show = Pokaż oryginały
bat-undone = Przywrócone oryginały: { $n }
organize = Uporządkuj według autora
org-reading = Odczyt autorów: { $done } z { $total }
org-plan = Książki: { $n } → foldery autorów: { $folders }
org-in-place = Już na miejscu: { $n }
org-no-author = Bez autora, zostają: { $n }
org-nothing = Każda książka jest w folderze swojego autora
org-go = Przenieś książki ({ $n })
org-moving = Przenoszenie książek…
org-moved = Przeniesione książki: { $n }
org-failed = Nieprzeniesione: { $n }: { $reason }
org-undone = Przeniesione z powrotem: { $n }
org-style-name = Imię Nazwisko
org-style-sort = Nazwisko, Imię
col-folder = Folder
col-file = Plik
col-now-in = Teraz w

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Zmień nazwy
bulk-edit-key = Edytuj metadane
bulk-scope-chosen = Zaznaczone książki: { $n }
bulk-scope-shown = Pokazane książki: { $n }
bulk-scope-all = Nic nie zaznaczono: wszystkie pokazane książki ({ $n })
tick-row = Zaznacz tę książkę; z Shift także te pomiędzy
tick-all = Zaznacz wszystkie pokazane książki
tick-none = Wyczyść zaznaczenie
chosen-count = Zaznaczone: { $n }
bulk-rename-menu = { $n ->
    [one] Zmień nazwę…
   *[other] Zmień nazwy książek ({ $n })…
}
bulk-edit-menu = Edytuj metadane książek ({ $n })…
bulk-reading = Czytanie metadanych: { $done } z { $total }
bulk-by-title = Tytuł - Autor
bulk-by-author = Autor - Tytuł
bulk-rename-plan = Nowe nazwy: { $n }
bulk-same-name = Już tak nazwane: { $n }
bulk-no-title = Bez tytułu, zachowują nazwę: { $n }
bulk-unreadable = Nieczytelne: { $n }
bulk-rename-nothing = Każda książka jest już tak nazwana
bulk-rename-go = Zmień nazwy ({ $n })
bulk-form = Edycja książek: { $n }
bulk-form-hint = Zmień te pola we wszystkich książkach ({ $n }). Pole na Zachowaj zostaje takie, jakie ma każda książka.
bulk-keep = Zachowaj
bulk-set = Ustaw na
bulk-clear = Wyczyść
bulk-number = Numeruj od
bulk-add = Dodaj
bulk-remove = Usuń
bulk-replace = Zastąp przez
f-series-number = Numer w serii
bulk-hint-list = Oddziel średnikiem ;
bulk-hint-language = np. en, tr, pt-BR
bulk-rename-too = Zmień też nazwy plików
bulk-preview = Podgląd
bulk-back = Wstecz
bulk-empty = Pole, które ma być ustawione, potrzebuje wartości
bulk-bad-number = Pierwszy numer serii musi być liczbą całkowitą
bulk-bad-language = Język nie jest znacznikiem języka (en, tr, pt-BR)
bulk-nothing-chosen = Wybierz pole do zmiany albo Zmień też nazwy plików
bulk-file-name = Nazwa pliku
bulk-change = Zmieniają się książki: { $n }
bulk-same = Już mają te wartości: { $n }
bulk-refused-n = Pominięte: { $n }
bulk-refused = pominięto
bulk-refused-required = pominięto: książka musi mieć tytuł i język
bulk-refused-series = pominięto: numer wymaga nazwy serii
bulk-nothing = Nic do zmiany
bulk-backup = oryginały trafią do { $folder }
bulk-save = Zapisz książki ({ $n })
bulk-saving = Zapisywanie: { $done } z { $total }…
bulk-saved = Zapisane książki: { $n }
bulk-renamed = Zmienione nazwy: { $n }
bulk-worse = Pozostawione bez zmian: { $n } (zapis dodałby błędy)
bulk-undone = Przywrócone książki: { $n }
col-new-name = Nowa nazwa
col-now = Teraz
col-book = Książka
col-field = Pole
col-new = Nowe
