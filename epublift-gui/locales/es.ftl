# ePubLift escritorio — español. Mismos ids que en.ftl.

app-title = ePubLift

## Modos
mode-validate = Validar
mode-library = Biblioteca
mode-repair = Reparar
mode-metadata = Metadatos
mode-optimize = Optimizar
mode-ereader = Lector electrónico
mode-archive = Archivo
mode-restore = Restaurar
mode-import = Crear EPUB
nav-modes = Modos
nav-settings = Ajustes
coming-soon = Llegará en una versión posterior

## Validar
choose-folder = Elegir carpeta…
validate = Validar
stop = Detener
no-folder = Sin carpeta
lib-hint = { $n ->
    [one] · { $n } libro · suelta una carpeta aquí
   *[other] · { $n } libros · suelta una carpeta aquí
}
check-all = Comprobar todo
lib-start = Elige la carpeta de tus libros
lib-start-hint = Tu biblioteca es una carpeta de libros EPUB. ePubLift los recuerda y solo vuelve a comprobar lo que cambia. Los libros se quedan donde están.
tile-ready = Listos
tile-problems = Problemas
tile-repair = Reparación
repair-auto = Auto
repair-manual = Manual
repair-auto-tip = Reparar puede arreglar algo en estos libros.
next-by-hand = Arreglo manual
by-hand-tip = Sin corrección automática: tiene que decidir una persona. La lista de hallazgos muestra qué falla.
col-author = Autor
col-lang = Idioma
col-next = Siguiente paso
col-done = Hecho
done-repaired = Reparado
done-optimized = Optimizado
done-metadata = Editado
tile-books = Libros
tile-warnings = Avisos
tile-errors = Errores
progress-ready = Listo
progress-checking = Comprobando { $done } de { $total }
progress-done = { $total ->
    [one] Hecho · { $total } libro en { $secs } s
   *[other] Hecho · { $total } libros en { $secs } s
}
col-title = Título
col-format = Formato
col-size = Tamaño
status-valid = Válido
status-warnings = Con avisos
status-errors = Con errores
status-unreadable = Ilegible
status-checking = Comprobando
status-not-checked = Sin comprobar
sev-fatal = FATAL
sev-error = ERROR
sev-warning = AVISO
detail-counts = · { $errors ->
    [one] { $errors } error
   *[other] { $errors } errores
}, { $warnings ->
    [one] { $warnings } aviso
   *[other] { $warnings } avisos
} · { $ms } ms
detail-none = Sin hallazgos.
detail-empty = Selecciona un libro para ver sus hallazgos.
open-in-repair = Abrir en Reparar
size-mb = { $mb } MB
val-empty = Abre un libro o suéltalo aquí
val-hint = · suelta otro libro para comprobarlo en su lugar
val-start-hint = Validar comprueba un libro y no guarda nada. Para conservar libros y ver sus problemas cuando quieras, ponlos en tu biblioteca.
val-many = { $n ->
    [one] { $n } elemento soltado: Validar comprueba un libro cada vez.
   *[other] { $n } elementos soltados: Validar comprueba un libro cada vez.
}
val-next = Siguiente paso: { $mode }
open-in-library = Abrir en Biblioteca
check-first = Comprobar el primero
tile-epub = EPUB
tile-missing = Metadatos que faltan
copy-to-library = Copiar a la biblioteca
in-library = En la biblioteca
choose-library = Elegir carpeta de biblioteca…
copied-to-library = Copiado a la biblioteca como { $file }
library-note = Los libros de tu biblioteca se vuelven a comprobar cada vez que cambian.

## Metadatos
open-book = Abrir libro…
prev-book = Libro anterior
next-book = Libro siguiente
step-unsaved = Hay cambios sin guardar: guárdelos o reviértalos primero
meta-empty = Abre un libro o selecciona uno en Biblioteca
meta-drop = Suelta aquí un EPUB
meta-pick-validate = Elegir en Biblioteca
meta-start-hint = O, en Biblioteca, haz clic derecho en un libro y elige Abrir en Metadatos. El libro elegido allí se abre al pasar a Metadatos.
meta-file = · EPUB { $version } · { $mb } MB
no-cover = Sin portada
replace-cover = Cambiar portada…
f-title = Título
f-subtitle = Subtítulo
subtitle-epub3 = Solo EPUB 3
f-author = Autor
f-translator = Traducción
f-editor = Edición
f-illustrator = Ilustración
f-sort-as = Ordenar como
f-language = Idioma
blang-none = Sin indicar
blang-use = Usar «{ $tag }»
f-published = Publicado
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre
cal-months-day = { cal-months }
cal-weekdays = lu ma mi ju vi sá do
date-day = { $d } de { $month } de { $y }
date-month = { $month } de { $y }
date-none = Sin indicar
date-year = Solo el año
date-month-only = Solo el mes
date-clear = Borrar
f-publisher = Editorial
f-series = Serie
f-isbn = ISBN
f-identifier = Identificador
f-subjects = Materias
f-description = Descripción
desc-rich-note = Se muestra como texto plano: si la editas se quitan cursivas, negritas y enlaces
fill-gaps = Completar desde Open Library
fill-gaps-google = Completar desde Google Books
enrich-busy = Buscando el ISBN { $isbn }…
enrich-no-isbn = Introduce primero un ISBN válido: la búsqueda es por ISBN
enrich-isbn-digit = El último dígito del ISBN no concuerda con los demás: con estos dígitos debería terminar en { $digit }
enrich-off = Open Library y Google Books están desactivados en Ajustes
enrich-done = Completado desde { $provider }: { $fields }. Revísalos y guarda.
enrich-nothing = { $provider }: nada para los campos vacíos
enrich-lang = algunos campos omitidos: la edición encontrada está en otro idioma
enrich-failed = Búsqueda fallida: { $reason }
missing = { $n ->
    [one] Falta { $n } campo
   *[other] Faltan { $n } campos
}
revert = Revertir
save = Guardar

## Ajustes
settings = Ajustes
restore-defaults = Restablecer
apply-at-once = Los cambios se aplican al momento
sec-appearance = Apariencia
s-theme = Tema
theme-system = Sistema
theme-light = Claro
theme-dark = Oscuro
theme-rosegold = Rosa
theme-gold = Oro
s-text-size = Tamaño de texto
size-small = Pequeño
size-normal = Normal
size-large = Grande
s-language = Idioma
lang-system = Sistema ({ $name })
sec-updates = Actualizaciones
s-check = Comprobar
upd-launch = Al abrir
upd-daily = A diario
upd-weekly = Cada semana
upd-never = Nunca
upd-note = Lee la lista de versiones en github.com; no envía nada sobre usted ni sus libros. Una versión nueva se instala solo cuando usted lo pide y solo si su firma es válida: Actualizar y reiniciar la pone en lugar de la app; si no se puede escribir en la carpeta de la app, Descargar la guarda en Descargas. Según esta versión: una versión de prueba sigue Beta, una versión oficial sigue Estable.
upd-store = Esta app viene de Microsoft Store, y la Store instala sus actualizaciones. ePubLift no las busca por su cuenta.
s-channel = Canal
upd-ch-build = Según esta versión
upd-ch-stable = Estable
upd-ch-beta = Beta
upd-check-now = Comprobar ahora
upd-checking = Comprobando…
upd-newest = { $version } es la versión más reciente.
upd-failed = No se pudo comprobar: { $reason }
upd-available = Ya está ePubLift { $version }
upd-beta = beta
upd-notes = Novedades
upd-download = Descargar
upd-install = Actualizar y reiniciar
upd-installing = Actualizando…
upd-install-failed = No se pudo sustituir la app ({ $reason }); guardada en Descargas: { $file }
upd-restart = ePubLift se actualizó. Ciérrelo y ábralo de nuevo.
upd-move-app = Mueva ePubLift a Aplicaciones para actualizarlo en su sitio.
upd-page = Página de la versión
upd-later = Más tarde
upd-skip = Omitir esta versión
upd-close = Cerrar
upd-downloading = Descargando…
upd-downloaded = Descargado: { $file }
upd-dl-failed = No se pudo descargar: { $reason }
upd-bad-sig = La firma de la descarga no es válida; no se guardó.
upd-no-file = Esta versión aún no tiene un archivo firmado para este equipo; está en la página de la versión.
upd-replace = Salga de ePubLift y sustitúyalo por el nuevo.
upd-no-notes = Esta versión no tiene notas.
sec-processing = Procesamiento
s-cores = Núcleos
cores-note = Los trabajos por lotes usan todos los núcleos menos dos por defecto.
sec-output = Salida
s-save-to = Guardar en
save-next = Junto al libro
save-folder = Esta carpeta
s-folder = Carpeta
s-file-name = Nombre
name-keep = Como el archivo
name-title-author = Título - Autor
name-author-title = Autor - Título
name-isbn = Al final del nombre
s-ascii = Solo ASCII
name-example = Ejemplo: { $file }
choose = Elegir…
s-target = Destino
s-image-format = Formato de imagen
s-quality = Calidad de imagen
s-compression = Compresión
comp-balanced = Equilibrada
comp-smallest = La más pequeña (lenta)
comp-smallest-note = Los archivos más pequeños, con una codificación mucho más larga: para AVIF unas siete veces más, minutos en un libro con muchas imágenes. La calidad de imagen no cambia. Optimizar muestra cuánto lleva, y Detener lo termina sin escribir nada.
s-fonts = Fuentes
fonts-cut = Recortar al libro
fonts-cut-note = Cada fuente incrustada conserva solo los caracteres que usa el libro. Una fuente que dibujaría el libro de otra manera, o cuya licencia lo prohíbe, se queda como está. Algunas licencias de fuentes prohíben modificarlas.
img-keep = Dejar como están
opt-34-note = EPUB 3.4 es un borrador: experimental, y aún no todos los lectores lo admiten.
sec-metadata = Metadatos
s-on-save = Al guardar
msave-keep = Conservar el original
msave-over = Sobrescribir el original
s-open-library = Open Library
s-google-books = Google Books
look-up = Buscar los campos que faltan
s-api-key = Clave de API
api-key-hint = Opcional, para más consultas
sec-ocr = Reconocimiento de texto (OCR)
s-models = Modelos
models-ready = Descargados · { $mb } MB
delete-models = Borrar modelos

## Save
save-done = Guardado como { $file }
save-updated = { $file } actualizado
save-over-note = Guardar sobrescribe el original
save-over-name = Guardar sobrescribe el original, con el nombre { $file }
save-renamed = Nuevo nombre: { $file }
save-nothing = Nada que guardar: no ha cambiado ningún campo
save-required = { $field } no puede quedar vacío: EPUB lo exige
save-removes = Al guardar se quitará del libro: { $fields }
save-bad-isbn = No guardado: el ISBN no es válido
save-isbn-digit = No guardado: el último dígito del ISBN no concuerda con los demás; con estos dígitos debería terminar en { $digit }
save-isbn-uid = No guardado: el ISBN es también el identificador del libro. Elija otro identificador, guarde y después borre el ISBN.
save-bad-series = No guardado: el número de la serie debe ser un número (4, 2.5, 1-6) y requiere un nombre de serie
save-bad-cover = No guardado: la portada debe ser JPEG o PNG de hasta 10 MB
save-worse = No guardado: el resultado tenía más errores que el libro
save-failed = No guardado: { $reason }
cover-new = Portada nueva: { $file } · { $kb } KB
folder-none = Ninguna carpeta elegida

## Report
all-findings = Todos los hallazgos ({ $n })
save-report = Guardar informe…
filter-all = Todo
filter-errors = Errores
filter-warnings = Avisos
report-saved = Informe guardado como { $file }
more-kinds = { $n ->
    [one] + { $n } tipo más
   *[other] + { $n } tipos más
}

## Table
search-hint = Buscar
search-clear = Borrar la búsqueda
shown = { $shown } de { $total } visibles

## Book actions
reveal-finder = Mostrar en Finder
reveal-folder = Mostrar en la carpeta
revalidate = Validar de nuevo
move-to-trash = Trasladar a la Papelera
move-to-bin = Mover a la Papelera de reciclaje
trashed = { $file } se trasladó a la Papelera
binned = { $file } se movió a la Papelera de reciclaje
undo = Deshacer
trash-failed = No se movió: { $reason }
put-back-failed = No se restauró: { $reason }
open-in-metadata = Abrir en Metadatos

## Validation profile
sec-validation = Validación
s-profile = Perfil
profile-none = Estándar
profile-dict = Diccionario
profile-edupub = EDUPUB
profile-idx = Índice
profile-preview = Vista previa
profile-note = Comprueba también libros escritos según una especificación de extensión de EPUB. La mayoría de libros necesitan Estándar.
profile-on = Perfil: { $name }

## Next step
go-repair = Seguir en Reparar
missing-fields = Falta: { $fields }

## Unique identifier
uid-none = Ninguno
uid-new-isbn = Crear uno nuevo a partir del ISBN
uid-new-short = Nuevo:
uid-new-random = Crear uno nuevo al azar (al guardar)

## Library
summary-checked = Comprobados { $new } nuevos y { $changed } cambiados
summary-moved = { $n } movidos
summary-gone = { $n } ya no están
up-to-date = Al día · { $total } libros
rules-changed = Las reglas cambiaron (epubveri { $version }): ¿comprobar de nuevo los { $n } libros? Unos { $secs } s
recheck-all = Comprobar de nuevo
later = Más tarde

## Repair (texts shared with the web page)
rep-working = Procesando…
rep-h-nothing = Nada que corregir automáticamente
rep-h-nothing-valid = Nada que reparar
rep-nothing = Este libro tiene problemas, pero ninguno tiene una corrección segura: necesitan que una persona decida. Ejecuta Validar para verlos.
rep-nothing-valid = Este EPUB ya supera la validación. ✓
rep-plan = Correcciones disponibles: { $n } — seguras: { $s }, a tu criterio: { $d }.
rep-select-all = Seleccionar todo
rep-select-safe = Solo seguras
rep-apply = Aplicar las seleccionadas ({ $n })
rep-tier-safe = Segura
rep-tier-decide = Tú decides
rep-out-applied = Corregido
rep-out-skipped = Omitido
rep-out-reverted = Deshecho
rep-reverted-for = Deshecho automáticamente: añadía un hallazgo { $f }.
rep-none-applied = No se aplicó ninguna corrección; el libro no cambió.
rep-valid = El libro reparado supera la validación.
rep-revealed = Aparecieron hallazgos que siempre estuvieron en el libro: { $n }. Una corrección permitió al validador revisar una parte por primera vez.
rep-again = Buscar más correcciones →
tile-fatal = Fatales
rep-planning = Buscando correcciones…
rep-not-valid = Quedan problemas que debe decidir una persona: Validar los muestra.
rep-start-hint = O, en Biblioteca, elige un libro con errores y pasa a Reparar.

## Optimize
open-in-optimize = Abrir en Optimizar
open-in-ereader = Abrir en Lector electrónico
go-optimize = Seguir en Optimizar
go-metadata = Seguir en Metadatos
tile-size = Tamaño
tile-size-after = Después
tile-change = Cambio
opt-blocked-h = Aún no se puede optimizar
opt-blocked-repair = Este libro tiene { $n } errores. Un libro con errores no se optimiza: convertirlo puede empeorarlo. Repáralo primero.
opt-blocked-meta = Este libro tiene { $n } errores y sus metadatos básicos están incompletos. Completa primero los metadatos y luego repáralo: un libro con errores no se optimiza, convertirlo puede empeorarlo.
opt-copy-note = No se escribe nada hasta que guardes; entonces como archivo nuevo, el original se conserva.
opt-over-note = No se escribe nada hasta que guardes; entonces sobre el original.
opt-warnings = Tiene { $n } avisos; no impiden la optimización.
opt-missing = Faltan metadatos: { $fields }. Optimizar no puede añadirlos; Metadatos sí.
opt-settings = Cambiar en Ajustes
opt-checking = Comprobando el libro…
opt-working = Optimizando…
opt-images = { $n } de { $total } imágenes convertidas
opt-stop = Detener
opt-stopped = Detenido. No se ha escrito nada.
opt-images-progress = imágenes: { $n } de { $total }
opt-warnings-after = Quedan { $n } avisos
opt-worse = No guardado: el libro optimizado habría tenido { $n } errores.
opt-start-hint = O, en Biblioteca, elige un libro válido y pasa a Optimizar.
why-h = Por qué cambió el tamaño
why-images = Imágenes: { $n } de { $total } convertidas
why-images-kept = Imágenes: sin cambios, empaquetadas de nuevo
why-added = Archivos que exige EPUB 3: { $files }
why-removed = Archivos que ya no hacen falta: { $files }
why-changed = Archivos de texto, estilo y paquete adaptados a EPUB 3
why-changed-kobo = Archivos de texto con las marcas de páginas y estadísticas de Kobo, adaptados a EPUB 3
why-packaging = Archivos sin cambios, comprimidos de nuevo
save-copy = Guardar como copia
cancel = Descartar
preview-ready = Aún sin guardar: guárdalo o descártalo
opt-nothing-h = Este libro ya está optimizado
opt-nothing = Con los ajustes actuales no cambiaría nada en él; no hay nada que guardar.

## About
about = Acerca de
about-back = Volver
rp-title = Informar de un problema
rp-intro = Cuéntanos qué estabas haciendo y qué salió mal. Debajo está todo lo que acompaña a tu nota: la versión de la app, tu sistema, los ajustes que influyen en el resultado, la estructura del libro abierto (nunca su texto) y los errores mostrados desde que se abrió la app. Nada sale de tu ordenador hasta que lo abras en GitHub o lo copies.
rp-crash = ePubLift se cerró inesperadamente la última vez. Informar de ello nos ayuda a corregirlo; los detalles del fallo están abajo.
rp-note = Tu nota
rp-note-hint = ¿Qué hiciste y qué pasó?
rp-with-name = Incluir el nombre del archivo del libro
rp-sent = Lo que se envía
rp-github = Abrir en GitHub
rp-copy = Copiar
rp-copied = Copiado. Pégalo en MobileRead o en un correo.
rp-public = Un informe en GitHub es público.
about-desktop = Escritorio
about-what = Una caja de herramientas EPUB para lectores y editores, escrita en Rust: valida, completa los metadatos, repara y optimiza tus libros.
about-license = ePubLift es software libre: puedes redistribuirlo y/o modificarlo según los términos de la GNU Affero General Public License, versión 3 o (a tu elección) cualquier versión posterior. Se ofrece SIN NINGUNA GARANTÍA.
about-license-text = Texto de la licencia
about-third-party = Licencias de terceros
about-third-party-n = Licencias de terceros ({ $n })
about-source = Código fuente
about-privacy-h = Privacidad
about-privacy = ePubLift funciona en este equipo; tus libros nunca se suben. Solo dos cosas usan Internet: la comprobación de actualizaciones pregunta a github.com si hay una versión nueva; Completar envía, cuando lo pides, el ISBN de un libro a Open Library o Google Books. Ninguna envía tus libros.
about-privacy-store = ePubLift funciona en este equipo; tus libros nunca se suben. Solo una cosa usa Internet: Completar envía, cuando lo pides, el ISBN de un libro a Open Library o Google Books. No envía tus libros. Microsoft Store actualiza la app.
about-support-h = Apoya ePubLift
about-support = ePubLift es gratuito y seguirá siéndolo, sin anuncios ni rastreo. Si te resulta útil, puedes apoyar su desarrollo.

## eReader
ere-run = Preparar para Kobo
ere-note = Crea una copia para Kobo (.kepub.epub) con las marcas de páginas y estadísticas de lectura de Kobo; el libro original se conserva. No se escribe nada hasta que guardes.
ere-blocked-h = Aún no está listo para un lector
ere-blocked-repair = Este libro tiene { $n } errores. Un libro con errores no se convierte para un lector: puede empeorarlo. Repáralo primero.
ere-blocked-meta = Este libro tiene { $n } errores y sus metadatos básicos están incompletos. Completa primero los metadatos y luego repáralo: un libro con errores no se convierte para un lector.
ere-missing = Faltan metadatos: { $fields }. Aparecen vacíos en la biblioteca del lector; Metadatos puede añadirlos.
ere-worse = No guardado: la copia para Kobo habría tenido { $n } errores.
ere-working = Preparando la copia para Kobo…
kobo-webp-note = Kobo solo muestra imágenes WebP con el complemento WebP instalado; sin él aparecen en blanco. Déjalas como están si tu Kobo no lo tiene.
s-book-styles = Estilos del libro
kobo-styles-kept = Conservados
kobo-styles-kepubify = Como kepubify
img-jpeg-note = Las imágenes WebP, AVIF y JPEG XL pasan a JPEG (PNG si son sin pérdida o transparentes); las JPEG y PNG se quedan igual. El libro puede crecer.
ere-start-hint = O, en Biblioteca, elige un libro válido y pasa a Lector electrónico.
opt-errors-stay = Este libro tiene { $n } errores que Reparar no puede corregir: solo una persona puede. Optimizar no los corrige y siguen en el libro; el resultado solo se guarda si ningún tipo de error aumenta.
ere-errors-stay = Este libro tiene { $n } errores que Reparar no puede corregir: solo una persona puede. La copia para Kobo los conserva; solo se guarda si ningún tipo de error aumenta.
opt-run-anyway = Optimizar de todos modos
ere-run-anyway = Preparar para Kobo de todos modos
opt-errors-left = Quedan { $n } errores, todos ya estaban en el libro
opt-alt-revealed = EPUB 3 pide texto alternativo en { $n } imágenes, algo que EPUB 2 no comprobaba
opt-rose = No guardado: optimizar habría añadido errores de estos tipos: { $kinds }
ere-rose = No guardado: la copia para Kobo habría añadido errores de estos tipos: { $kinds }
arc-archive = Archivar
open-archive = Abrir archivo…
arc-empty-restore = Abra un archivo .eparc
arc-start-hint-archive = El libro se comprime en un archivo .eparc más pequeño; el libro en sí no se toca.
arc-start-hint-restore = El libro de un archivo .eparc se devuelve como EPUB, con cada archivo comprobado frente al archivo.
arc-note-archive = No se escribe nada hasta guardar. Antes de ofrecerlo, el archivo se vuelve a abrir aquí y cada archivo se compara con el del libro.
arc-note-restore = No se escribe nada hasta guardar. Cada archivo se comprueba con la suma de verificación que guardó el archivo.
arc-verified-archive = Abierto de nuevo para comprobar: los { $n } archivos del libro volvieron byte a byte.
arc-verified-restore = Los { $n } archivos coinciden con las sumas de verificación del archivo.
arc-content-exact = El contenido es el mismo; el contenedor .epub se escribe de nuevo, así que el archivo completo puede no ser idéntico.
arc-restored-valid = El libro restaurado supera la validación.
arc-restored-errors = El libro restaurado tiene { $n } errores; ya los tenía al archivarse.
arc-working-archive = Archivando y comprobando…
arc-working-restore = Restaurando…
open-in-archive = Abrir en Archivo
arc-drop-restore = Suelte aquí un archivo .eparc
about-engines-h = Motores
eng-epubveri = Validador: comprueba el libro según la especificación EPUB
eng-epubsana = Reparador: propone correcciones y aplica las que elija
eng-imagoverto = Imágenes: las convierte y conserva el original si es mejor
eng-kepubverto = Kobo: prepara la copia para el lector (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Cancelar
ok = Aceptar
bat-key = { $n ->
    [one] Reparar este libro
   *[other] Reparar estos { $n } libros
}
bat-ask = { $n ->
    [one] ¿Reparar 1 libro en su sitio? El original va a { $folder }
   *[other] ¿Reparar { $n } libros en su sitio? Los originales van a { $folder }
}
bat-go = Arreglos seguros
bat-go-all = Todos los arreglos
bat-running = Reparando { $done } de { $total }…
bat-repaired = { $n ->
    [one] 1 libro reparado
   *[other] { $n } libros reparados
}
bat-left = { $n ->
    [one] 1 aún tiene errores
   *[other] { $n } aún tienen errores
}
bat-untouched = { $n ->
    [one] 1 requiere una decisión en Reparar
   *[other] { $n } requieren una decisión en Reparar
}
bat-unchanged = { $n ->
    [one] 1 sin nada que arreglar
   *[other] { $n } sin nada que arreglar
}
bat-failed = { $n } fallaron: { $reason }
bat-stopped = detenido
bat-show = Mostrar originales
bat-undone = { $n ->
    [one] 1 original restaurado
   *[other] { $n } originales restaurados
}
organize = Ordenar por autor
org-reading = Leyendo autores: { $done } de { $total }
org-plan = { $n ->
    [one] 1 libro
   *[other] { $n } libros
} en { $folders ->
    [one] 1 carpeta de autor
   *[other] { $folders } carpetas de autor
}
org-in-place = { $n } ya en su sitio
org-no-author = { $n ->
    [one] 1 sin autor se queda
   *[other] { $n } sin autor se quedan
}
org-nothing = Cada libro está en la carpeta de su autor
org-go = { $n ->
    [one] Mover 1 libro
   *[other] Mover { $n } libros
}
org-moving = Moviendo libros…
org-moved = { $n ->
    [one] 1 libro movido
   *[other] { $n } libros movidos
}
org-failed = { $n } sin mover: { $reason }
org-undone = { $n ->
    [one] 1 libro devuelto a su sitio
   *[other] { $n } libros devueltos a su sitio
}
org-style-name = Nombre Apellido
org-style-sort = Apellido, Nombre
col-folder = Carpeta
col-file = Archivo
col-now-in = Ahora en

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Renombrar
bulk-edit-key = Editar metadatos
bulk-scope-chosen = { $n ->
    [one] El libro seleccionado
   *[other] Los { $n } libros seleccionados
}
bulk-scope-shown = { $n ->
    [one] El libro mostrado
   *[other] Los { $n } libros mostrados
}
bulk-scope-all = Sin selección: los { $n } libros mostrados
tick-row = Seleccionar este libro; con Mayús, también los intermedios
tick-all = Seleccionar todos los libros mostrados
tick-none = Quitar la selección
chosen-count = { $n ->
    [one] 1 seleccionado
   *[other] { $n } seleccionados
}
bulk-rename-menu = { $n ->
    [one] Renombrar…
   *[other] Renombrar { $n } libros…
}
bulk-edit-menu = { $n ->
    [one] Editar los metadatos de 1 libro…
   *[other] Editar los metadatos de { $n } libros…
}
bulk-reading = Leyendo metadatos: { $done } de { $total }
bulk-by-title = Título - Autor
bulk-by-author = Autor - Título
bulk-rename-plan = { $n ->
    [one] 1 nombre nuevo
   *[other] { $n } nombres nuevos
}
bulk-same-name = { $n } ya tienen este nombre
bulk-no-title = { $n ->
    [one] 1 sin título conserva su nombre
   *[other] { $n } sin título conservan su nombre
}
bulk-unreadable = { $n } no se pudieron leer
bulk-rename-nothing = Todos los libros ya tienen este nombre
bulk-rename-go = { $n ->
    [one] Renombrar 1 libro
   *[other] Renombrar { $n } libros
}
bulk-form = { $n ->
    [one] Editar 1 libro
   *[other] Editar { $n } libros
}
bulk-form-hint = { $n ->
    [one] Cambia estos campos en este libro. Un campo en Mantener queda como está.
   *[other] Cambia estos campos en los { $n } libros. Un campo en Mantener queda como lo tiene cada libro.
}
bulk-keep = Mantener
bulk-set = Poner
bulk-clear = Vaciar
bulk-number = Numerar desde
bulk-add = Añadir
bulk-remove = Quitar
bulk-replace = Sustituir por
f-series-number = Número en la serie
bulk-hint-list = Separa con ;
bulk-hint-language = p. ej. en, tr, pt-BR
bulk-rename-too = Renombrar también los archivos
bulk-preview = Vista previa
bulk-back = Atrás
bulk-empty = Un campo que se pone necesita un valor
bulk-bad-number = El primer número de la serie debe ser un número entero
bulk-bad-language = El idioma no es una etiqueta de idioma (en, tr, pt-BR)
bulk-nothing-chosen = Elige un campo que cambiar, o Renombrar también los archivos
bulk-file-name = Nombre de archivo
bulk-change = { $n ->
    [one] Cambia 1 libro
   *[other] Cambian { $n } libros
}
bulk-same = { $n } ya tienen estos valores
bulk-refused-n = { $n } omitidos
bulk-refused = omitido
bulk-refused-required = omitido: un libro necesita título e idioma
bulk-refused-series = omitido: un número necesita el nombre de la serie
bulk-nothing = Nada que cambiar
bulk-backup = los originales van a { $folder }
bulk-save = { $n ->
    [one] Guardar 1 libro
   *[other] Guardar { $n } libros
}
bulk-saving = Guardando { $done } de { $total }…
bulk-saved = { $n ->
    [one] 1 libro guardado
   *[other] { $n } libros guardados
}
bulk-renamed = { $n ->
    [one] 1 renombrado
   *[other] { $n } renombrados
}
bulk-worse = { $n } quedan como estaban: guardar añadiría errores
bulk-undone = { $n ->
    [one] 1 libro restaurado
   *[other] { $n } libros restaurados
}
col-new-name = Nombre nuevo
col-now = Ahora
col-book = Libro
col-field = Campo
col-new = Nuevo
