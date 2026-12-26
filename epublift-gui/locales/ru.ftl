# ePubLift для компьютера — русский. Те же идентификаторы, что в en.ftl.

app-title = ePubLift

## Режимы
mode-validate = Проверить
mode-library = Библиотека
mode-repair = Исправить
mode-metadata = Метаданные
mode-optimize = Оптимизировать
mode-ereader = Электронная книга
mode-archive = Архив
mode-restore = Восстановить
mode-import = Создать EPUB
nav-modes = Режимы
nav-settings = Настройки
coming-soon = Появится в следующей версии

## Проверить
choose-folder = Выбрать папку…
validate = Проверить
stop = Остановить
no-folder = Папка не выбрана
lib-hint = { $n ->
    [one] · { $n } книга · перетащите сюда папку
    [few] · { $n } книги · перетащите сюда папку
   *[other] · { $n } книг · перетащите сюда папку
}
check-all = Проверить все
lib-start = Выберите папку с книгами
lib-start-hint = Ваша библиотека — это папка с книгами EPUB. ePubLift запоминает их и заново проверяет только то, что изменилось. Книги остаются на своих местах.
tile-ready = Готовы
tile-problems = Проблемы
tile-repair = Исправление
repair-auto = Авто
repair-manual = Вручную
repair-auto-tip = «Исправить» может кое-что исправить в этих книгах.
next-by-hand = Ручная правка
by-hand-tip = Автоматического исправления нет: решать должен человек. Список замечаний показывает, что не так.
col-author = Автор
col-lang = Язык
col-next = Следующий шаг
col-done = Сделано
done-repaired = Исправлено
done-optimized = Оптимизировано
done-metadata = Изменено
tile-books = Книги
tile-warnings = Предупреждения
tile-errors = Ошибки
progress-ready = Готово к работе
progress-checking = Проверка: { $done } из { $total }
progress-done = { $total ->
    [one] Готово · { $total } книга за { $secs } с
    [few] Готово · { $total } книги за { $secs } с
   *[other] Готово · { $total } книг за { $secs } с
}
col-title = Название
col-format = Формат
col-size = Размер
status-valid = Без ошибок
status-warnings = Предупреждения
status-errors = Ошибки
status-unreadable = Не читается
status-checking = Проверяется
status-not-checked = Не проверена
sev-fatal = КРИТИЧНО
sev-error = ОШИБКА
sev-warning = ПРЕДУПР.
detail-counts = · { $errors ->
    [one] { $errors } ошибка
    [few] { $errors } ошибки
   *[other] { $errors } ошибок
}, { $warnings ->
    [one] { $warnings } предупреждение
    [few] { $warnings } предупреждения
   *[other] { $warnings } предупреждений
} · { $ms } мс
detail-none = Замечаний нет.
detail-empty = Выберите книгу, чтобы увидеть замечания.
open-in-repair = Открыть в «Исправить»
size-mb = { $mb } МБ
val-empty = Откройте книгу или перетащите её сюда
val-hint = · перетащите другую книгу, чтобы проверить её
val-start-hint = «Проверить» проверяет одну книгу и ничего не сохраняет. Чтобы хранить книги и в любой момент видеть их проблемы, добавьте их в библиотеку.
val-many = { $n ->
    [one] Перетащен { $n } элемент: «Проверить» проверяет по одной книге.
    [few] Перетащено { $n } элемента: «Проверить» проверяет по одной книге.
   *[other] Перетащено { $n } элементов: «Проверить» проверяет по одной книге.
}
val-next = Следующий шаг: { $mode }
open-in-library = Открыть в «Библиотеке»
check-first = Проверить первую
tile-epub = EPUB
tile-missing = Нет метаданных
copy-to-library = Копировать в библиотеку
in-library = В библиотеке
choose-library = Выбрать папку библиотеки…
copied-to-library = Скопировано в библиотеку как { $file }
library-note = Книги в библиотеке проверяются заново, как только они меняются.

## Метаданные
open-book = Открыть книгу…
prev-book = Предыдущая книга
next-book = Следующая книга
step-unsaved = Есть несохранённые изменения: сначала сохраните или верните
meta-empty = Откройте книгу или выберите её в «Библиотеке»
meta-drop = Перетащите сюда EPUB
meta-pick-validate = Выбрать в «Библиотеке»
meta-start-hint = Или в «Библиотеке» щёлкните книгу правой кнопкой и выберите «Открыть в «Метаданные»». Выбранная там книга откроется при переходе в «Метаданные».
meta-file = · EPUB { $version } · { $mb } МБ
no-cover = Нет обложки
replace-cover = Заменить обложку…
f-title = Название
f-subtitle = Подзаголовок
subtitle-epub3 = Только EPUB 3
f-author = Автор
f-translator = Перевод
f-editor = Редактор
f-illustrator = Иллюстрации
f-sort-as = Для сортировки
f-language = Язык
blang-none = Не указан
blang-use = Использовать «{ $tag }»
f-published = Издано
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = январь февраль март апрель май июнь июль август сентябрь октябрь ноябрь декабрь
cal-months-day = января февраля марта апреля мая июня июля августа сентября октября ноября декабря
cal-weekdays = пн вт ср чт пт сб вс
date-day = { $d } { $month } { $y }
date-month = { $month } { $y }
date-none = Не указана
date-year = Только год
date-month-only = Только месяц
date-clear = Очистить
f-publisher = Издательство
f-series = Серия
f-isbn = ISBN
f-identifier = Идентификатор
f-subjects = Темы
f-description = Описание
desc-rich-note = Показано как обычный текст: при правке курсив, жирный шрифт и ссылки удаляются
fill-gaps = Дополнить из Open Library
fill-gaps-google = Заполнить из Google Books
enrich-busy = Поиск ISBN { $isbn }…
enrich-no-isbn = Сначала введите правильный ISBN: поиск идёт по ISBN
enrich-isbn-digit = Последняя цифра ISBN не сходится с остальными: при этих цифрах он должен оканчиваться на { $digit }
enrich-off = Open Library и Google Books выключены в настройках
enrich-done = Заполнено из { $provider }: { $fields }. Проверьте и сохраните.
enrich-nothing = { $provider }: нет данных для пустых полей
enrich-lang = некоторые поля пропущены: найденное издание на другом языке
enrich-failed = Поиск не удался: { $reason }
missing = { $n ->
    [one] Не заполнено { $n } поле
    [few] Не заполнено { $n } поля
   *[other] Не заполнено { $n } полей
}
revert = Вернуть
save = Сохранить

## Настройки
settings = Настройки
restore-defaults = Сбросить настройки
apply-at-once = Изменения применяются сразу
sec-appearance = Оформление
s-theme = Тема
theme-system = Системная
theme-light = Светлая
theme-dark = Тёмная
theme-rosegold = Розовая
theme-gold = Золотая
s-text-size = Размер текста
size-small = Мелкий
size-normal = Обычный
size-large = Крупный
s-language = Язык
lang-system = Системный ({ $name })
sec-updates = Обновления
s-check = Проверять
upd-launch = При запуске
upd-daily = Ежедневно
upd-weekly = Еженедельно
upd-never = Никогда
upd-note = Читает список версий на github.com; ничего не отправляет о вас или ваших книгах. Новая версия устанавливается только по вашему запросу и только если подпись верна: «Обновить и перезапустить» ставит её на место приложения; если в папку приложения нельзя записывать, «Скачать» сохраняет её в «Загрузки». По этой версии: тестовая сборка следует Бета, выпуск следует Стабильному.
upd-store = Это приложение из Microsoft Store, и обновления устанавливает Store. Сам ePubLift их не ищет.
s-channel = Канал
upd-ch-build = По этой версии
upd-ch-stable = Стабильный
upd-ch-beta = Бета
upd-check-now = Проверить сейчас
upd-checking = Проверка…
upd-newest = { $version } — самая новая версия.
upd-failed = Не удалось проверить: { $reason }
upd-available = Вышел ePubLift { $version }
upd-beta = бета
upd-notes = Что нового
upd-download = Скачать
upd-install = Обновить и перезапустить
upd-installing = Обновление…
upd-install-failed = Не удалось заменить приложение ({ $reason }); сохранено в «Загрузки»: { $file }
upd-restart = ePubLift обновлён. Закройте и откройте его снова.
upd-move-app = Переместите ePubLift в «Программы», чтобы обновлять его на месте.
upd-page = Страница выпуска
upd-later = Позже
upd-skip = Пропустить эту версию
upd-close = Закрыть
upd-downloading = Скачивание…
upd-downloaded = Скачано: { $file }
upd-dl-failed = Не удалось скачать: { $reason }
upd-bad-sig = Подпись скачанного файла неверна; он не сохранён.
upd-no-file = Для этого компьютера у версии ещё нет подписанного файла; он есть на странице выпуска.
upd-replace = Закройте ePubLift и замените его новым.
upd-no-notes = У этой версии нет заметок.
sec-processing = Обработка
s-cores = Ядра
cores-note = Пакетная обработка по умолчанию использует все ядра, кроме двух.
sec-output = Результат
s-save-to = Сохранять
save-next = Рядом с книгой
save-folder = В эту папку
s-folder = Папка
s-file-name = Имя файла
name-keep = Как у файла
name-title-author = Название - Автор
name-author-title = Автор - Название
name-isbn = В конце имени
s-ascii = Имена ASCII
name-example = Пример: { $file }
choose = Выбрать…
s-target = Формат
s-image-format = Изображения
s-quality = Качество
s-compression = Сжатие
comp-balanced = Сбалансированное
comp-smallest = Наименьшее (медленно)
comp-smallest-note = Самые маленькие файлы ценой гораздо более долгого кодирования: для AVIF примерно в семь раз дольше, для книги с множеством иллюстраций — минуты. Качество изображений не меняется. «Оптимизировать» показывает ход работы, а «Остановить» прерывает её, ничего не записывая.
s-fonts = Шрифты
fonts-cut = Сократить по книге
fonts-cut-note = Каждый встроенный шрифт сохраняет только символы, которые есть в книге. Шрифт, с которым книга выглядела бы иначе или лицензия которого это запрещает, остаётся как есть. Некоторые лицензии запрещают изменять шрифт.
img-keep = Оставить как есть
opt-34-note = EPUB 3.4 — черновик: экспериментально, его пока поддерживают не все читалки.
sec-metadata = Метаданные
s-on-save = При сохранении
msave-keep = Сохранять оригинал
msave-over = Перезаписывать оригинал
s-open-library = Open Library
s-google-books = Google Books
look-up = Искать недостающие поля
s-api-key = Ключ API
api-key-hint = Необязательно, для большего числа запросов
sec-ocr = Распознавание текста (OCR)
s-models = Модели
models-ready = Загружены · { $mb } МБ
delete-models = Удалить модели

## Save
save-done = Сохранено как { $file }
save-updated = { $file } обновлён
save-over-note = Сохранение перезаписывает оригинал
save-over-name = Сохранение заменит оригинал, новое имя: { $file }
save-renamed = Переименовано: { $file }
save-nothing = Нечего сохранять: ни одно поле не изменено
save-required = Поле «{ $field }» не может быть пустым: этого требует EPUB
save-removes = При сохранении из книги будет удалено: { $fields }
save-bad-isbn = Не сохранено: ISBN недействителен
save-isbn-digit = Не сохранено: последняя цифра ISBN не сходится с остальными; при этих цифрах он должен оканчиваться на { $digit }
save-isbn-uid = Не сохранено: ISBN служит и идентификатором книги. Выберите другой идентификатор и сохраните, затем очистите ISBN.
save-bad-series = Не сохранено: номер в серии должен быть числом (4, 2.5, 1-6) и нужен с названием серии
save-bad-cover = Не сохранено: обложка должна быть JPEG или PNG до 10 МБ
save-worse = Не сохранено: в результате было больше ошибок, чем в книге
save-failed = Не сохранено: { $reason }
cover-new = Новая обложка: { $file } · { $kb } КБ
folder-none = Папка не выбрана

## Report
all-findings = Все замечания ({ $n })
save-report = Сохранить отчёт…
filter-all = Все
filter-errors = Ошибки
filter-warnings = Предупреждения
report-saved = Отчёт сохранён как { $file }
more-kinds = { $n ->
    [one] + ещё { $n } вид
    [few] + ещё { $n } вида
   *[other] + ещё { $n } видов
}

## Table
search-hint = Поиск
search-clear = Очистить поиск
shown = Показано { $shown } из { $total }

## Book actions
reveal-finder = Показать в Finder
reveal-folder = Показать в папке
revalidate = Проверить снова
move-to-trash = Переместить в Корзину
move-to-bin = Переместить в Корзину
trashed = Перемещено в Корзину: { $file }
binned = Перемещено в Корзину: { $file }
undo = Отменить
trash-failed = Не перемещено: { $reason }
put-back-failed = Не восстановлено: { $reason }
open-in-metadata = Открыть в «Метаданные»

## Validation profile
sec-validation = Проверка
s-profile = Профиль
profile-none = Стандартный
profile-dict = Словарь
profile-edupub = EDUPUB
profile-idx = Указатель
profile-preview = Предпросмотр
profile-note = Проверяет также книги, созданные по спецификации расширения EPUB. Большинству книг нужен стандартный.
profile-on = Профиль: { $name }

## Next step
go-repair = Перейти к «Исправить»
missing-fields = Нет: { $fields }

## Unique identifier
uid-none = Нет
uid-new-isbn = Создать новый из ISBN
uid-new-short = Новый:
uid-new-random = Создать новый случайный (при сохранении)

## Library
summary-checked = Проверено новых: { $new }, изменённых: { $changed }
summary-moved = Перемещено: { $n }
summary-gone = Больше нет: { $n }
up-to-date = Всё актуально · книг: { $total }
rules-changed = Правила изменились (epubveri { $version }): проверить заново все книги ({ $n })? Около { $secs } с
recheck-all = Проверить заново
later = Позже

## Repair (texts shared with the web page)
rep-working = Обработка…
rep-h-nothing = Нечего исправлять автоматически
rep-h-nothing-valid = Нечего исправлять
rep-nothing = В книге есть проблемы, но ни для одной нет заведомо верного исправления — решать должен человек. Запустите проверку, чтобы их увидеть.
rep-nothing-valid = Этот EPUB уже проходит проверку. ✓
rep-plan = Доступно исправлений: { $n } — безопасных: { $s }, требуют вашего решения: { $d }.
rep-select-all = Выбрать все
rep-select-safe = Только безопасные
rep-apply = Применить выбранные исправления ({ $n })
rep-tier-safe = Безопасно
rep-tier-decide = Решать вам
rep-out-applied = Исправлено
rep-out-skipped = Пропущено
rep-out-reverted = Отменено
rep-reverted-for = Отменено автоматически: оно добавляло замечание { $f }.
rep-none-applied = Ни одно исправление не применено, книга не изменилась.
rep-valid = Исправленная книга проходит проверку.
rep-revealed = Появилось ещё { $n } замечаний, которые всегда были в книге: исправление позволило валидатору впервые проверить её часть.
rep-again = Найти ещё исправления →
tile-fatal = Критические
rep-planning = Поиск исправлений…
rep-not-valid = Остались проблемы, по которым нужно решение человека: «Проверить» покажет их.
rep-start-hint = Или в «Библиотеке» выберите книгу с ошибками и перейдите в «Исправить».

## Optimize
open-in-optimize = Открыть в «Оптимизировать»
open-in-ereader = Открыть в «Электронная книга»
go-optimize = Перейти к «Оптимизировать»
go-metadata = Перейти к «Метаданные»
tile-size = Размер
tile-size-after = После
tile-change = Изменение
opt-blocked-h = Пока нельзя оптимизировать
opt-blocked-repair = В этой книге { $n } ошибок. Книга с ошибками не оптимизируется: преобразование может её ухудшить. Сначала исправьте её.
opt-blocked-meta = В этой книге { $n } ошибок, а основные метаданные неполны. Сначала дополните метаданные, затем исправьте книгу: книга с ошибками не оптимизируется, преобразование может её ухудшить.
opt-copy-note = Ничего не записывается, пока вы не сохраните; затем новым файлом, оригинал остаётся.
opt-over-note = Ничего не записывается, пока вы не сохраните; затем поверх оригинала.
opt-warnings = В ней { $n } предупреждений; они не мешают оптимизации.
opt-missing = Не хватает метаданных: { $fields }. Оптимизация их не добавит, а «Метаданные» могут.
opt-settings = Изменить в настройках
opt-checking = Проверка книги…
opt-working = Оптимизация…
opt-images = Преобразовано изображений: { $n } из { $total }
opt-stop = Остановить
opt-stopped = Остановлено. Ничего не записано.
opt-images-progress = изображения: { $n } из { $total }
opt-warnings-after = Осталось предупреждений: { $n }
opt-worse = Не сохранено: в оптимизированной книге было бы ошибок: { $n }.
opt-start-hint = Или в «Библиотеке» выберите корректную книгу и перейдите в «Оптимизировать».
why-h = Почему изменился размер
why-images = Изображения: преобразовано { $n } из { $total }
why-images-kept = Изображения: без изменений, упакованы заново
why-added = Файлы, которых требует EPUB 3: { $files }
why-removed = Больше не нужные файлы: { $files }
why-changed = Файлы текста, стилей и пакета, приведённые к EPUB 3
why-changed-kobo = Текстовые файлы с разметкой страниц и статистики Kobo, приведённые к EPUB 3
why-packaging = Неизменённые файлы, сжатые заново
save-copy = Сохранить как копию
cancel = Отменить
preview-ready = Ещё не сохранено: сохраните или отмените
opt-nothing-h = Эта книга уже оптимизирована
opt-nothing = С текущими настройками в ней ничего не изменится; сохранять нечего.

## About
about = О программе
about-back = Назад
rp-title = Сообщить о проблеме
rp-intro = Расскажите, что вы делали и что пошло не так. Ниже — всё, что будет приложено к заметке: версия приложения, ваша система, настройки, влияющие на результат, структура открытой книги (но не её текст) и ошибки, показанные с момента запуска. Ничего не покидает компьютер, пока вы не откроете отчёт на GitHub или не скопируете его.
rp-crash = В прошлый раз ePubLift неожиданно закрылся. Отчёт поможет это исправить; подробности сбоя ниже.
rp-note = Ваша заметка
rp-note-hint = Что вы сделали и что произошло?
rp-with-name = Добавить имя файла книги
rp-sent = Что будет отправлено
rp-github = Открыть на GitHub
rp-copy = Копировать
rp-copied = Скопировано. Вставьте на MobileRead или в письмо.
rp-public = Отчёт на GitHub виден всем.
about-desktop = Для компьютера
about-what = Набор инструментов EPUB для читателей и издателей, написанный на Rust: проверяйте, дополняйте метаданные, исправляйте и оптимизируйте книги.
about-license = ePubLift — свободная программа: вы можете распространять и/или изменять её на условиях GNU Affero General Public License версии 3 или (по вашему выбору) любой более поздней. Она предоставляется БЕЗ КАКИХ-ЛИБО ГАРАНТИЙ.
about-license-text = Текст лицензии
about-third-party = Сторонние лицензии
about-third-party-n = Сторонние лицензии ({ $n })
about-source = Исходный код
about-privacy-h = Конфиденциальность
about-privacy = ePubLift работает на этом компьютере; ваши книги никуда не загружаются. В сеть выходят только две вещи: проверка обновлений спрашивает у github.com, есть ли новая версия; «Заполнить» по вашему запросу отправляет ISBN книги в Open Library или Google Books. Ни одна из них не отправляет ваши книги.
about-privacy-store = ePubLift работает на этом компьютере; ваши книги никуда не загружаются. В сеть выходит только одно: «Заполнить» по вашему запросу отправляет ISBN книги в Open Library или Google Books. Ваши книги не отправляются. Приложение обновляет Microsoft Store.
about-support-h = Поддержать ePubLift
about-support = ePubLift бесплатен и останется таким, без рекламы и слежки. Если он вам полезен, вы можете поддержать его развитие.

## eReader
ere-run = Подготовить для Kobo
ere-note = Создаёт копию для Kobo (.kepub.epub) с разметкой страниц и статистики чтения Kobo; сама книга остаётся. Ничего не записывается, пока вы не сохраните.
ere-blocked-h = Пока не готово для электронной книги
ere-blocked-repair = В этой книге { $n } ошибок. Книга с ошибками не преобразуется для электронной книги: это может её ухудшить. Сначала исправьте её.
ere-blocked-meta = В этой книге { $n } ошибок, а основные метаданные неполны. Сначала дополните метаданные, затем исправьте книгу: книга с ошибками не преобразуется для электронной книги.
ere-missing = Не хватает метаданных: { $fields }. В библиотеке устройства они будут пустыми; «Метаданные» могут их добавить.
ere-worse = Не сохранено: в копии для Kobo было бы ошибок: { $n }.
ere-working = Подготовка копии для Kobo…
kobo-webp-note = Kobo показывает изображения WebP только с установленным плагином WebP; без него они пустые. Оставьте их как есть, если плагина нет.
s-book-styles = Стили книги
kobo-styles-kept = Сохранены
kobo-styles-kepubify = Как в kepubify
img-jpeg-note = Изображения WebP, AVIF и JPEG XL становятся JPEG (PNG, если они без потерь или прозрачные); JPEG и PNG остаются как есть. Книга может вырасти.
ere-start-hint = Или в «Библиотеке» выберите корректную книгу и перейдите в «Электронная книга».
opt-errors-stay = В этой книге { $n } ошибок, которые «Исправить» не может устранить: это под силу только человеку. Оптимизация их не исправляет, они остаются; результат сохраняется, только если ни один вид ошибок не растёт.
ere-errors-stay = В этой книге { $n } ошибок, которые «Исправить» не может устранить: это под силу только человеку. Копия для Kobo их сохранит; она сохраняется, только если ни один вид ошибок не растёт.
opt-run-anyway = Всё равно оптимизировать
ere-run-anyway = Всё равно подготовить для Kobo
opt-errors-left = Осталось ошибок: { $n }, все уже были в книге
opt-alt-revealed = EPUB 3 требует текст alt у { $n } изображений; EPUB 2 этого не проверял
opt-rose = Не сохранено: оптимизация добавила бы ошибки таких видов: { $kinds }
ere-rose = Не сохранено: копия для Kobo добавила бы ошибки таких видов: { $kinds }
arc-archive = Архивировать
open-archive = Открыть архив…
arc-empty-restore = Откройте архив .eparc
arc-start-hint-archive = Книга упаковывается в меньший архив .eparc; сама книга не изменяется.
arc-start-hint-restore = Книга из архива .eparc возвращается как EPUB; каждый файл сверяется с архивом.
arc-note-archive = До сохранения ничего не записывается. Прежде чем предложить архив, его снова распаковывают здесь и сравнивают каждый файл с файлом книги.
arc-note-restore = До сохранения ничего не записывается. Каждый файл сверяется с контрольной суммой, записанной в архиве.
arc-verified-archive = Распаковано для проверки: все { $n } файлов книги вернулись байт в байт.
arc-verified-restore = Все { $n } файлов совпали с контрольными суммами архива.
arc-content-exact = Содержимое то же; контейнер .epub записывается заново, поэтому файл целиком может отличаться.
arc-restored-valid = Восстановленная книга проходит проверку.
arc-restored-errors = В восстановленной книге { $n } ошибок; они были и при архивировании.
arc-working-archive = Архивирование и проверка…
arc-working-restore = Восстановление…
open-in-archive = Открыть в «Архиве»
arc-drop-restore = Перетащите сюда архив .eparc
about-engines-h = Движки
eng-epubveri = Валидатор: проверяет книгу по спецификации EPUB
eng-epubsana = Исправитель: предлагает исправления и применяет выбранные
eng-imagoverto = Изображения: преобразует их, оставляя оригинал, если он лучше
eng-kepubverto = Kobo: готовит копию для читалки (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Отмена
ok = OK
bat-key = { $n ->
    [one] Исправить эту книгу
   *[other] Исправить эти книги ({ $n })
}
bat-ask = Исправить книги ({ $n }) на месте? Оригиналы будут перемещены в { $folder }
bat-go = Безопасные исправления
bat-go-all = Все исправления
bat-running = Исправление: { $done } из { $total }…
bat-repaired = Исправлено книг: { $n }
bat-left = Ещё с ошибками: { $n }
bat-untouched = Требуют решения в «Исправить»: { $n }
bat-unchanged = Нечего исправлять: { $n }
bat-failed = Не удалось: { $n }: { $reason }
bat-stopped = остановлено
bat-show = Показать оригиналы
bat-undone = Оригиналов возвращено: { $n }
organize = Разложить по авторам
org-reading = Чтение авторов: { $done } из { $total }
org-plan = Книг: { $n } → папок авторов: { $folders }
org-in-place = Уже на месте: { $n }
org-no-author = Без автора, остаются: { $n }
org-nothing = Каждая книга лежит в папке своего автора
org-go = Переместить книги ({ $n })
org-moving = Перемещение книг…
org-moved = Перемещено книг: { $n }
org-failed = Не перемещено: { $n }: { $reason }
org-undone = Возвращено книг: { $n }
org-style-name = Имя Фамилия
org-style-sort = Фамилия, Имя
col-folder = Папка
col-file = Файл
col-now-in = Сейчас в

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Переименовать
bulk-edit-key = Изменить метаданные
bulk-scope-chosen = Выбрано книг: { $n }
bulk-scope-shown = Показано книг: { $n }
bulk-scope-all = Ничего не выбрано: все показанные книги ({ $n })
tick-row = Выбрать эту книгу; с Shift — и книги между ними
tick-all = Выбрать все показанные книги
tick-none = Снять выделение
chosen-count = Выбрано: { $n }
bulk-rename-menu = { $n ->
    [one] Переименовать…
   *[other] Переименовать книги ({ $n })…
}
bulk-edit-menu = Изменить метаданные книг ({ $n })…
bulk-reading = Чтение метаданных: { $done } из { $total }
bulk-by-title = Название - Автор
bulk-by-author = Автор - Название
bulk-rename-plan = Новых имён: { $n }
bulk-same-name = Уже так названы: { $n }
bulk-no-title = Без названия, имя не меняется: { $n }
bulk-unreadable = Не прочитаны: { $n }
bulk-rename-nothing = Все книги уже так названы
bulk-rename-go = Переименовать ({ $n })
bulk-form = Правка книг: { $n }
bulk-form-hint = Изменить эти поля во всех книгах ({ $n }). Поле на «Оставить» остаётся таким, как в каждой книге.
bulk-keep = Оставить
bulk-set = Задать
bulk-clear = Очистить
bulk-number = Нумеровать с
bulk-add = Добавить
bulk-remove = Убрать
bulk-replace = Заменить на
f-series-number = Номер в серии
bulk-hint-list = Разделяйте знаком ;
bulk-hint-language = напр. en, tr, pt-BR
bulk-rename-too = Переименовать и файлы
bulk-preview = Просмотр
bulk-back = Назад
bulk-empty = Для заданного поля нужно значение
bulk-bad-number = Первый номер серии должен быть целым числом
bulk-bad-language = Язык указан не кодом языка (en, tr, pt-BR)
bulk-nothing-chosen = Выберите поле для изменения или «Переименовать и файлы»
bulk-file-name = Имя файла
bulk-change = Изменятся книги: { $n }
bulk-same = Уже с этими значениями: { $n }
bulk-refused-n = Пропущено: { $n }
bulk-refused = пропущено
bulk-refused-required = пропущено: у книги должны быть название и язык
bulk-refused-series = пропущено: для номера нужно название серии
bulk-nothing = Нечего менять
bulk-backup = оригиналы попадут в { $folder }
bulk-save = Сохранить книги ({ $n })
bulk-saving = Сохранение: { $done } из { $total }…
bulk-saved = Сохранено книг: { $n }
bulk-renamed = Переименовано: { $n }
bulk-worse = Оставлены как были: { $n } (сохранение добавило бы ошибки)
bulk-undone = Возвращено книг: { $n }
col-new-name = Новое имя
col-now = Сейчас
col-book = Книга
col-field = Поле
col-new = Новое
