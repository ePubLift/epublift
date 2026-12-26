# ePubLift desktop — italiano. Stessi id di en.ftl.

app-title = ePubLift

## Modalità
mode-validate = Convalida
mode-library = Libreria
mode-repair = Ripara
mode-metadata = Metadati
mode-optimize = Ottimizza
mode-ereader = eReader
mode-archive = Archivio
mode-restore = Ripristina
mode-import = Crea EPUB
nav-modes = Modalità
nav-settings = Impostazioni
coming-soon = Arriverà in una versione successiva

## Convalida
choose-folder = Scegli cartella…
validate = Convalida
stop = Ferma
no-folder = Nessuna cartella
lib-hint = { $n ->
    [one] · { $n } libro · trascina qui una cartella
   *[other] · { $n } libri · trascina qui una cartella
}
check-all = Controlla tutto
lib-start = Scegli la cartella dei tuoi libri
lib-start-hint = La tua libreria è una cartella di libri EPUB. ePubLift li ricorda e ricontrolla solo ciò che cambia. I libri restano dove sono.
tile-ready = Pronti
tile-problems = Problemi
tile-repair = Riparazione
repair-auto = Auto
repair-manual = Manuale
repair-auto-tip = Ripara può correggere qualcosa in questi libri.
next-by-hand = Correzione manuale
by-hand-tip = Nessuna correzione automatica: deve decidere una persona. L’elenco dei rilievi mostra che cosa non va.
col-author = Autore
col-lang = Lingua
col-next = Passo successivo
col-done = Fatto
done-repaired = Riparato
done-optimized = Ottimizzato
done-metadata = Modificato
tile-books = Libri
tile-warnings = Avvisi
tile-errors = Errori
progress-ready = Pronto
progress-checking = Controllo { $done } di { $total }
progress-done = { $total ->
    [one] Fatto · { $total } libro in { $secs } s
   *[other] Fatto · { $total } libri in { $secs } s
}
col-title = Titolo
col-format = Formato
col-size = Dimensione
status-valid = Valido
status-warnings = Con avvisi
status-errors = Con errori
status-unreadable = Illeggibile
status-checking = In controllo
status-not-checked = Non controllato
sev-fatal = FATALE
sev-error = ERRORE
sev-warning = AVVISO
detail-counts = · { $errors ->
    [one] { $errors } errore
   *[other] { $errors } errori
}, { $warnings ->
    [one] { $warnings } avviso
   *[other] { $warnings } avvisi
} · { $ms } ms
detail-none = Nessun rilievo.
detail-empty = Seleziona un libro per vederne i rilievi.
open-in-repair = Apri in Ripara
size-mb = { $mb } MB
val-empty = Apri un libro o trascinalo qui
val-hint = · trascina un altro libro per controllare quello
val-start-hint = Convalida controlla un libro e non conserva nulla. Per tenere i libri e vederne i problemi quando vuoi, mettili nella tua libreria.
val-many = { $n ->
    [one] { $n } elemento trascinato: Convalida controlla un libro alla volta.
   *[other] { $n } elementi trascinati: Convalida controlla un libro alla volta.
}
val-next = Passo successivo: { $mode }
open-in-library = Apri in Libreria
check-first = Controlla il primo
tile-epub = EPUB
tile-missing = Metadati mancanti
copy-to-library = Copia nella libreria
in-library = Nella libreria
choose-library = Scegli la cartella della libreria…
copied-to-library = Copiato nella libreria come { $file }
library-note = I libri della tua libreria vengono ricontrollati ogni volta che cambiano.

## Metadati
open-book = Apri libro…
prev-book = Libro precedente
next-book = Libro successivo
step-unsaved = Modifiche non salvate: prima salvale o annullale
meta-empty = Apri un libro o selezionane uno in Libreria
meta-drop = Trascina qui un EPUB
meta-pick-validate = Scegli in Libreria
meta-start-hint = Oppure, in Libreria, fai clic destro su un libro e scegli Apri in Metadati. Il libro scelto lì si apre passando a Metadati.
meta-file = · EPUB { $version } · { $mb } MB
no-cover = Nessuna copertina
replace-cover = Sostituisci copertina…
f-title = Titolo
f-subtitle = Sottotitolo
subtitle-epub3 = Solo EPUB 3
f-author = Autore
f-translator = Traduzione
f-editor = Curatela
f-illustrator = Illustrazioni
f-sort-as = Ordina come
f-language = Lingua
blang-none = Non indicata
blang-use = Usa «{ $tag }»
f-published = Pubblicato
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = gennaio febbraio marzo aprile maggio giugno luglio agosto settembre ottobre novembre dicembre
cal-months-day = { cal-months }
cal-weekdays = lu ma me gi ve sa do
date-day = { $d } { $month } { $y }
date-month = { $month } { $y }
date-none = Non indicata
date-year = Solo l’anno
date-month-only = Solo il mese
date-clear = Cancella
f-publisher = Editore
f-series = Serie
f-isbn = ISBN
f-identifier = Identificativo
f-subjects = Soggetti
f-description = Descrizione
desc-rich-note = Mostrata come testo semplice: modificandola si perdono corsivo, grassetto e link
fill-gaps = Completa da Open Library
fill-gaps-google = Completa da Google Books
enrich-busy = Ricerca dell’ISBN { $isbn }…
enrich-no-isbn = Inserisci prima un ISBN valido: la ricerca avviene per ISBN
enrich-isbn-digit = L'ultima cifra dell'ISBN non corrisponde alle altre: con queste cifre dovrebbe finire con { $digit }
enrich-off = Open Library e Google Books sono disattivati nelle Impostazioni
enrich-done = Completato da { $provider }: { $fields }. Controlla, poi salva.
enrich-nothing = { $provider }: niente per i campi vuoti
enrich-lang = alcuni campi esclusi: l’edizione trovata è in un’altra lingua
enrich-failed = Ricerca non riuscita: { $reason }
missing = { $n ->
    [one] Manca { $n } campo
   *[other] Mancano { $n } campi
}
revert = Annulla modifiche
save = Salva

## Impostazioni
settings = Impostazioni
restore-defaults = Ripristina predefiniti
apply-at-once = Le modifiche valgono subito
sec-appearance = Aspetto
s-theme = Tema
theme-system = Sistema
theme-light = Chiaro
theme-dark = Scuro
theme-rosegold = Rosa
theme-gold = Oro
s-text-size = Dimensione testo
size-small = Piccola
size-normal = Normale
size-large = Grande
s-language = Lingua
lang-system = Sistema ({ $name })
sec-updates = Aggiornamenti
s-check = Controlla
upd-launch = All'avvio
upd-daily = Ogni giorno
upd-weekly = Ogni settimana
upd-never = Mai
upd-note = Legge l’elenco delle versioni su github.com; non invia nulla su di te o sui tuoi libri. Una nuova versione viene installata solo quando lo chiedi, e solo se la firma è valida: Aggiorna e riavvia la mette al posto dell’app; se la cartella dell’app non è scrivibile, Scarica la salva in Download. Secondo questa versione: una versione di prova segue Beta, una versione ufficiale segue Stabile.
upd-store = Questa app viene dal Microsoft Store, che ne installa gli aggiornamenti. ePubLift non li cerca da solo.
s-channel = Canale
upd-ch-build = Secondo questa versione
upd-ch-stable = Stabile
upd-ch-beta = Beta
upd-check-now = Controlla ora
upd-checking = Controllo…
upd-newest = { $version } è la versione più recente.
upd-failed = Impossibile controllare: { $reason }
upd-available = È uscito ePubLift { $version }
upd-beta = beta
upd-notes = Novità
upd-download = Scarica
upd-install = Aggiorna e riavvia
upd-installing = Aggiornamento…
upd-install-failed = Impossibile sostituire l’app ({ $reason }); salvata in Download: { $file }
upd-restart = ePubLift è stato aggiornato. Chiudilo e riaprilo.
upd-move-app = Sposta ePubLift in Applicazioni per aggiornarlo sul posto.
upd-page = Pagina della versione
upd-later = Più tardi
upd-skip = Salta questa versione
upd-close = Chiudi
upd-downloading = Download…
upd-downloaded = Scaricato: { $file }
upd-dl-failed = Impossibile scaricare: { $reason }
upd-bad-sig = La firma del file scaricato non è valida; non è stato salvato.
upd-no-file = Questa versione non ha ancora un file firmato per questo computer; è nella pagina della versione.
upd-replace = Esci da ePubLift e sostituiscilo con il nuovo.
upd-no-notes = Questa versione non ha note.
sec-processing = Elaborazione
s-cores = Core
cores-note = Il lavoro in blocco usa per impostazione tutti i core tranne due.
sec-output = Uscita
s-save-to = Salva in
save-next = Accanto al libro
save-folder = In questa cartella
s-folder = Cartella
s-file-name = Nome del file
name-keep = Come il file
name-title-author = Titolo - Autore
name-author-title = Autore - Titolo
name-isbn = Alla fine del nome
s-ascii = Nomi ASCII
name-example = Esempio: { $file }
choose = Scegli…
s-target = Destinazione
s-image-format = Formato immagine
s-quality = Qualità immagine
s-compression = Compressione
comp-balanced = Bilanciata
comp-smallest = La più piccola (lenta)
comp-smallest-note = I file più piccoli, con una codifica molto più lunga: per AVIF circa sette volte tanto, minuti per un libro con molte immagini. La qualità dell’immagine resta la stessa. Ottimizza mostra l’avanzamento, e Interrompi la termina senza scrivere nulla.
s-fonts = Font
fonts-cut = Riduci al libro
fonts-cut-note = Ogni font incorporato conserva solo i caratteri usati dal libro. Un font che disegnerebbe il libro in modo diverso, o la cui licenza lo vieta, resta com’è. Alcune licenze vietano di modificare i font.
img-keep = Lasciare come sono
opt-34-note = EPUB 3.4 è una bozza: sperimentale, non tutti i lettori lo supportano ancora.
sec-metadata = Metadati
s-on-save = Al salvataggio
msave-keep = Mantieni l’originale
msave-over = Sovrascrivi l’originale
s-open-library = Open Library
s-google-books = Google Books
look-up = Cerca i campi mancanti
s-api-key = Chiave API
api-key-hint = Facoltativa, per più richieste
sec-ocr = Riconoscimento testo (OCR)
s-models = Modelli
models-ready = Scaricati · { $mb } MB
delete-models = Elimina modelli

## Save
save-done = Salvato come { $file }
save-updated = { $file } aggiornato
save-over-note = Salva sovrascrive l’originale
save-over-name = Salva sovrascrive l’originale, nuovo nome: { $file }
save-renamed = Rinominato: { $file }
save-nothing = Niente da salvare: nessun campo è cambiato
save-required = { $field } non può essere vuoto: EPUB lo richiede
save-removes = Salvando si toglie dal libro: { $fields }
save-bad-isbn = Non salvato: l'ISBN non è valido
save-isbn-digit = Non salvato: l'ultima cifra dell'ISBN non corrisponde alle altre; con queste cifre dovrebbe finire con { $digit }
save-isbn-uid = Non salvato: l'ISBN è anche l'identificativo del libro. Scegli un altro identificativo e salva, poi cancella l'ISBN.
save-bad-series = Non salvato: il numero della serie deve essere un numero (4, 2.5, 1-6) e serve il nome della serie
save-bad-cover = Non salvato: la copertina deve essere un JPEG o PNG fino a 10 MB
save-worse = Non salvato: il risultato aveva più errori del libro
save-failed = Non salvato: { $reason }
cover-new = Nuova copertina: { $file } · { $kb } KB
folder-none = Nessuna cartella scelta

## Report
all-findings = Tutti i rilievi ({ $n })
save-report = Salva rapporto…
filter-all = Tutti
filter-errors = Errori
filter-warnings = Avvisi
report-saved = Rapporto salvato come { $file }
more-kinds = { $n ->
    [one] + altro { $n } tipo
   *[other] + altri { $n } tipi
}

## Table
search-hint = Cerca
search-clear = Cancella la ricerca
shown = { $shown } di { $total } mostrati

## Book actions
reveal-finder = Mostra nel Finder
reveal-folder = Mostra nella cartella
revalidate = Convalida di nuovo
move-to-trash = Sposta nel Cestino
move-to-bin = Sposta nel Cestino
trashed = { $file } spostato nel Cestino
binned = { $file } spostato nel Cestino
undo = Annulla
trash-failed = Non spostato: { $reason }
put-back-failed = Non ripristinato: { $reason }
open-in-metadata = Apri in Metadati

## Validation profile
sec-validation = Convalida
s-profile = Profilo
profile-none = Standard
profile-dict = Dizionario
profile-edupub = EDUPUB
profile-idx = Indice
profile-preview = Anteprima
profile-note = Controlla anche i libri scritti secondo una specifica di estensione EPUB. Per la maggior parte dei libri basta Standard.
profile-on = Profilo: { $name }

## Next step
go-repair = Continua in Ripara
missing-fields = Manca: { $fields }

## Unique identifier
uid-none = Nessuno
uid-new-isbn = Crearne uno nuovo dall'ISBN
uid-new-short = Nuovo:
uid-new-random = Crearne uno casuale (al salvataggio)

## Library
summary-checked = Controllati { $new } nuovi e { $changed } modificati
summary-moved = { $n } spostati
summary-gone = { $n } non più presenti
up-to-date = Aggiornato · { $total } libri
rules-changed = Regole cambiate (epubveri { $version }): ricontrollare tutti i { $n } libri? Circa { $secs } s
recheck-all = Ricontrolla
later = Più tardi

## Repair (texts shared with the web page)
rep-working = Elaborazione…
rep-h-nothing = Niente da correggere automaticamente
rep-h-nothing-valid = Niente da riparare
rep-nothing = Questo libro ha problemi, ma nessuno ha una correzione sicura — serve che decida una persona. Esegui Convalida per vederli.
rep-nothing-valid = Questo EPUB supera già la convalida. ✓
rep-plan = Correzioni disponibili: { $n } — sicure: { $s }, a te la scelta: { $d }.
rep-select-all = Seleziona tutto
rep-select-safe = Solo sicure
rep-apply = Applica le selezionate ({ $n })
rep-tier-safe = Sicura
rep-tier-decide = A te la scelta
rep-out-applied = Corretto
rep-out-skipped = Saltato
rep-out-reverted = Annullato
rep-reverted-for = Annullato automaticamente: aggiungeva un rilievo { $f }.
rep-none-applied = Nessuna correzione applicata, il libro è invariato.
rep-valid = Il libro riparato supera la convalida.
rep-revealed = Sono comparsi rilievi presenti da sempre nel libro: { $n }. Una correzione ha permesso al validatore di controllarne una parte per la prima volta.
rep-again = Trova altre correzioni →
tile-fatal = Fatali
rep-planning = Ricerca delle correzioni…
rep-not-valid = Restano problemi che deve decidere una persona: Convalida li elenca.
rep-start-hint = Oppure, in Libreria, scegli un libro con errori e passa a Ripara.

## Optimize
open-in-optimize = Apri in Ottimizza
open-in-ereader = Apri in eReader
go-optimize = Continua in Ottimizza
go-metadata = Continua in Metadati
tile-size = Dimensione
tile-size-after = Dopo
tile-change = Variazione
opt-blocked-h = Non ancora ottimizzabile
opt-blocked-repair = Questo libro ha { $n } errori. Un libro con errori non viene ottimizzato: convertirlo può peggiorarlo. Riparalo prima.
opt-blocked-meta = Questo libro ha { $n } errori e i metadati essenziali sono incompleti. Completa prima i metadati, poi riparalo: un libro con errori non viene ottimizzato, convertirlo può peggiorarlo.
opt-copy-note = Nulla viene scritto finché non salvi; poi come nuovo file, l’originale resta.
opt-over-note = Nulla viene scritto finché non salvi; poi sopra l’originale.
opt-warnings = Ha { $n } avvisi; non impediscono l’ottimizzazione.
opt-missing = Metadati mancanti: { $fields }. Ottimizza non può aggiungerli; Metadati sì.
opt-settings = Cambia in Impostazioni
opt-checking = Controllo del libro…
opt-working = Ottimizzazione…
opt-images = { $n } immagini su { $total } convertite
opt-stop = Interrompi
opt-stopped = Interrotto. Non è stato scritto nulla.
opt-images-progress = immagini: { $n } di { $total }
opt-warnings-after = Restano { $n } avvisi
opt-worse = Non salvato: il libro ottimizzato avrebbe avuto { $n } errori.
opt-start-hint = Oppure, in Libreria, scegli un libro valido e passa a Ottimizza.
why-h = Perché la dimensione è cambiata
why-images = Immagini: { $n } su { $total } convertite
why-images-kept = Immagini: lasciate come sono, reimpacchettate
why-added = File richiesti da EPUB 3: { $files }
why-removed = File non più necessari: { $files }
why-changed = File di testo, stile e pacchetto aggiornati a EPUB 3
why-changed-kobo = File di testo con i marcatori di pagina e statistiche di Kobo, aggiornati a EPUB 3
why-packaging = File invariati, ricompressi
save-copy = Salva come copia
cancel = Annulla
preview-ready = Non ancora salvato: salva o annulla
opt-nothing-h = Questo libro è già ottimizzato
opt-nothing = Con le impostazioni attuali non cambierebbe nulla; non c’è nulla da salvare.

## About
about = Informazioni
about-back = Indietro
rp-title = Segnala un problema
rp-intro = Raccontaci cosa stavi facendo e cosa è andato storto. Qui sotto c’è tutto ciò che accompagna la tua nota: la versione dell’app, il tuo sistema, le impostazioni che determinano il risultato, la struttura del libro aperto (mai il testo) e gli errori mostrati da quando l’app è stata aperta. Nulla lascia il tuo computer finché non lo apri su GitHub o lo copi.
rp-crash = L’ultima volta ePubLift si è chiuso in modo imprevisto. Segnalarlo ci aiuta a correggerlo; i dettagli del crash sono qui sotto.
rp-note = La tua nota
rp-note-hint = Cosa hai fatto e cosa è successo?
rp-with-name = Includi il nome del file del libro
rp-sent = Cosa viene inviato
rp-github = Apri su GitHub
rp-copy = Copia
rp-copied = Copiato. Incollalo su MobileRead o in un’e-mail.
rp-public = Una segnalazione su GitHub è pubblica.
about-desktop = Desktop
about-what = Una cassetta degli attrezzi EPUB per lettori ed editori, scritta in Rust: convalida, completa i metadati, ripara e ottimizza i tuoi libri.
about-license = ePubLift è software libero: puoi ridistribuirlo e/o modificarlo secondo i termini della GNU Affero General Public License, versione 3 o (a tua scelta) qualsiasi versione successiva. È fornito SENZA ALCUNA GARANZIA.
about-license-text = Testo della licenza
about-third-party = Licenze di terze parti
about-third-party-n = Licenze di terze parti ({ $n })
about-source = Codice sorgente
about-privacy-h = Privacy
about-privacy = ePubLift funziona su questo computer; i tuoi libri non vengono mai caricati. Solo due cose vanno in rete: il controllo degli aggiornamenti chiede a github.com se c’è una versione nuova; Completa invia, su tua richiesta, l’ISBN di un libro a Open Library o Google Books. Nessuna invia i tuoi libri.
about-privacy-store = ePubLift funziona su questo computer; i tuoi libri non vengono mai caricati. Solo una cosa va in rete: Completa invia, su tua richiesta, l’ISBN di un libro a Open Library o Google Books. Non invia i tuoi libri. L’app viene aggiornata dal Microsoft Store.
about-support-h = Sostieni ePubLift
about-support = ePubLift è gratuito e resterà tale, senza pubblicità né tracciamento. Se ti è utile, puoi sostenerne lo sviluppo.

## eReader
ere-run = Prepara per Kobo
ere-note = Crea una copia Kobo (.kepub.epub) con i marcatori di pagina e statistiche di lettura di Kobo; il libro resta com’è. Nulla viene scritto finché non salvi.
ere-blocked-h = Non ancora pronto per un eReader
ere-blocked-repair = Questo libro ha { $n } errori. Un libro con errori non viene convertito per un eReader: può peggiorarlo. Riparalo prima.
ere-blocked-meta = Questo libro ha { $n } errori e i metadati essenziali sono incompleti. Completa prima i metadati, poi riparalo: un libro con errori non viene convertito per un eReader.
ere-missing = Metadati mancanti: { $fields }. Risultano vuoti nella libreria del lettore; Metadati può aggiungerli.
ere-worse = Non salvato: la copia Kobo avrebbe avuto { $n } errori.
ere-working = Preparazione della copia Kobo…
kobo-webp-note = Kobo mostra le immagini WebP solo con il plugin WebP installato; senza, restano vuote. Lasciale come sono se il tuo Kobo non lo ha.
s-book-styles = Stili del libro
kobo-styles-kept = Preservati
kobo-styles-kepubify = Come kepubify
img-jpeg-note = Le immagini WebP, AVIF e JPEG XL diventano JPEG (PNG se lossless o trasparenti); le JPEG e PNG restano come sono. Il libro può crescere.
ere-start-hint = Oppure, in Libreria, scegli un libro valido e passa a eReader.
opt-errors-stay = Questo libro ha { $n } errori che Ripara non può correggere: solo una persona può. Ottimizza non li corregge e restano nel libro; il risultato si salva solo se nessun tipo di errore aumenta.
ere-errors-stay = Questo libro ha { $n } errori che Ripara non può correggere: solo una persona può. La copia Kobo li conserva; si salva solo se nessun tipo di errore aumenta.
opt-run-anyway = Ottimizza comunque
ere-run-anyway = Prepara per Kobo comunque
opt-errors-left = Restano { $n } errori, tutti già nel libro
opt-alt-revealed = EPUB 3 chiede un testo alt per { $n } immagini, che EPUB 2 non controllava
opt-rose = Non salvato: l’ottimizzazione avrebbe aggiunto errori di questi tipi: { $kinds }
ere-rose = Non salvato: la copia Kobo avrebbe aggiunto errori di questi tipi: { $kinds }
arc-archive = Archivia
open-archive = Apri archivio…
arc-empty-restore = Apri un archivio .eparc
arc-start-hint-archive = Il libro viene compresso in un archivio .eparc più piccolo; il libro stesso non viene toccato.
arc-start-hint-restore = Il libro in un archivio .eparc torna come EPUB, con ogni file verificato rispetto all’archivio.
arc-note-archive = Nulla viene scritto finché non salvi. Prima di essere proposto, l’archivio viene riaperto qui e ogni file confrontato con quello del libro.
arc-note-restore = Nulla viene scritto finché non salvi. Ogni file viene verificato con il checksum registrato nell’archivio.
arc-verified-archive = Riaperto per verifica: tutti i { $n } file del libro sono tornati byte per byte.
arc-verified-restore = Tutti i { $n } file corrispondono ai checksum dell’archivio.
arc-content-exact = Il contenuto è lo stesso; il contenitore .epub viene riscritto, quindi il file nel suo insieme può differire.
arc-restored-valid = Il libro ripristinato supera la convalida.
arc-restored-errors = Il libro ripristinato ha { $n } errori; li aveva già quando è stato archiviato.
arc-working-archive = Archiviazione e verifica…
arc-working-restore = Ripristino…
open-in-archive = Apri in Archivio
arc-drop-restore = Trascina qui un archivio .eparc
about-engines-h = Motori
eng-epubveri = Validatore: controlla il libro secondo la specifica EPUB
eng-epubsana = Riparatore: propone correzioni e applica quelle scelte
eng-imagoverto = Immagini: le converte e mantiene l’originale se è migliore
eng-kepubverto = Kobo: prepara la copia per l’eReader (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Annulla
ok = OK
bat-key = { $n ->
    [one] Ripara questo libro
   *[other] Ripara questi { $n } libri
}
bat-ask = { $n ->
    [one] Riparare 1 libro sul posto? L’originale va in { $folder }
   *[other] Riparare { $n } libri sul posto? Gli originali vanno in { $folder }
}
bat-go = Correzioni sicure
bat-go-all = Tutte le correzioni
bat-running = Riparazione { $done } di { $total }…
bat-repaired = { $n ->
    [one] 1 libro riparato
   *[other] { $n } libri riparati
}
bat-left = { $n ->
    [one] 1 ha ancora errori
   *[other] { $n } hanno ancora errori
}
bat-untouched = { $n ->
    [one] 1 richiede una decisione in Ripara
   *[other] { $n } richiedono una decisione in Ripara
}
bat-unchanged = { $n ->
    [one] 1 senza nulla da correggere
   *[other] { $n } senza nulla da correggere
}
bat-failed = { $n } non riusciti: { $reason }
bat-stopped = interrotto
bat-show = Mostra originali
bat-undone = { $n ->
    [one] 1 originale ripristinato
   *[other] { $n } originali ripristinati
}
organize = Ordina per autore
org-reading = Lettura autori: { $done } di { $total }
org-plan = { $n ->
    [one] 1 libro
   *[other] { $n } libri
} in { $folders ->
    [one] 1 cartella d’autore
   *[other] { $folders } cartelle d’autore
}
org-in-place = { $n } già al loro posto
org-no-author = { $n ->
    [one] 1 senza autore resta
   *[other] { $n } senza autore restano
}
org-nothing = Ogni libro è nella cartella del suo autore
org-go = { $n ->
    [one] Sposta 1 libro
   *[other] Sposta { $n } libri
}
org-moving = Spostamento dei libri…
org-moved = { $n ->
    [one] 1 libro spostato
   *[other] { $n } libri spostati
}
org-failed = { $n } non spostati: { $reason }
org-undone = { $n ->
    [one] 1 libro riportato indietro
   *[other] { $n } libri riportati indietro
}
org-style-name = Nome Cognome
org-style-sort = Cognome, Nome
col-folder = Cartella
col-file = File
col-now-in = Ora in

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Rinomina
bulk-edit-key = Modifica metadati
bulk-scope-chosen = { $n ->
    [one] Il libro selezionato
   *[other] I { $n } libri selezionati
}
bulk-scope-shown = { $n ->
    [one] Il libro mostrato
   *[other] I { $n } libri mostrati
}
bulk-scope-all = Nessuna selezione: tutti i { $n } libri mostrati
tick-row = Seleziona questo libro; con Maiusc, anche quelli in mezzo
tick-all = Seleziona tutti i libri mostrati
tick-none = Annulla la selezione
chosen-count = { $n ->
    [one] 1 selezionato
   *[other] { $n } selezionati
}
bulk-rename-menu = { $n ->
    [one] Rinomina…
   *[other] Rinomina { $n } libri…
}
bulk-edit-menu = { $n ->
    [one] Modifica i metadati di 1 libro…
   *[other] Modifica i metadati di { $n } libri…
}
bulk-reading = Lettura dei metadati: { $done } di { $total }
bulk-by-title = Titolo - Autore
bulk-by-author = Autore - Titolo
bulk-rename-plan = { $n ->
    [one] 1 nome nuovo
   *[other] { $n } nomi nuovi
}
bulk-same-name = { $n } hanno già questo nome
bulk-no-title = { $n ->
    [one] 1 senza titolo mantiene il nome
   *[other] { $n } senza titolo mantengono il nome
}
bulk-unreadable = { $n } non leggibili
bulk-rename-nothing = Ogni libro ha già questo nome
bulk-rename-go = { $n ->
    [one] Rinomina 1 libro
   *[other] Rinomina { $n } libri
}
bulk-form = { $n ->
    [one] Modifica 1 libro
   *[other] Modifica { $n } libri
}
bulk-form-hint = { $n ->
    [one] Cambia questi campi in questo libro. Un campo su Mantieni resta com’è.
   *[other] Cambia questi campi in tutti i { $n } libri. Un campo su Mantieni resta come ce l’ha ogni libro.
}
bulk-keep = Mantieni
bulk-set = Imposta
bulk-clear = Svuota
bulk-number = Numera da
bulk-add = Aggiungi
bulk-remove = Togli
bulk-replace = Sostituisci con
f-series-number = Numero nella serie
bulk-hint-list = Separa con ;
bulk-hint-language = es. en, tr, pt-BR
bulk-rename-too = Rinomina anche i file
bulk-preview = Anteprima
bulk-back = Indietro
bulk-empty = Un campo da impostare ha bisogno di un valore
bulk-bad-number = Il primo numero della serie deve essere un numero intero
bulk-bad-language = La lingua non è un codice di lingua (en, tr, pt-BR)
bulk-nothing-chosen = Scegli un campo da cambiare, oppure Rinomina anche i file
bulk-file-name = Nome del file
bulk-change = { $n ->
    [one] Cambia 1 libro
   *[other] Cambiano { $n } libri
}
bulk-same = { $n } hanno già questi valori
bulk-refused-n = { $n } saltati
bulk-refused = saltato
bulk-refused-required = saltato: un libro ha bisogno di titolo e lingua
bulk-refused-series = saltato: un numero richiede il nome della serie
bulk-nothing = Niente da cambiare
bulk-backup = gli originali vanno in { $folder }
bulk-save = { $n ->
    [one] Salva 1 libro
   *[other] Salva { $n } libri
}
bulk-saving = Salvataggio: { $done } di { $total }…
bulk-saved = { $n ->
    [one] 1 libro salvato
   *[other] { $n } libri salvati
}
bulk-renamed = { $n ->
    [one] 1 rinominato
   *[other] { $n } rinominati
}
bulk-worse = { $n } lasciati com’erano: salvare aggiungerebbe errori
bulk-undone = { $n ->
    [one] 1 libro ripristinato
   *[other] { $n } libri ripristinati
}
col-new-name = Nome nuovo
col-now = Ora
col-book = Libro
col-field = Campo
col-new = Nuovo
