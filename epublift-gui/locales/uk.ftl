# ePubLift desktop — Українська.
# Every other file has exactly these message ids (a test checks it).
# Technical tokens (EPUB, ISBN, OCR, API, Open Library, Google Books) stay as they are.

app-title = ePubLift

## Modes (same words as the web app)
mode-validate = Перевірити
mode-library = Бібліотека
mode-repair = Виправити
mode-metadata = Метадані
mode-optimize = Оптимізувати
mode-ereader = Е-рідер
mode-archive = Архів
mode-restore = Відновити
mode-import = Створити EPUB
nav-modes = Режими
nav-settings = Налаштування
coming-soon = З’явиться в наступній версії

## Validate
choose-folder = Вибрати теку…
validate = Перевірити
stop = Зупинити
no-folder = Теку не вибрано
lib-hint = { $n ->
    [one] · { $n } книга · перетягніть сюди теку
    [few] · { $n } книги · перетягніть сюди теку
   *[other] · { $n } книг · перетягніть сюди теку
}
check-all = Перевірити всі
lib-start = Виберіть теку з книгами
lib-start-hint = Ваша бібліотека — це тека з книгами EPUB. ePubLift запам’ятовує їх і знову перевіряє лише те, що змінилося. Книги залишаються на своїх місцях.
tile-ready = Готові
tile-problems = Проблеми
tile-repair = Виправлення
repair-auto = Авто
repair-manual = Вручну
repair-auto-tip = «Виправити» може дещо виправити в цих книгах.
next-by-hand = Ручне виправлення
by-hand-tip = Автоматичного виправлення немає: вирішувати має людина. Список зауважень показує, що не так.
col-author = Автор
col-lang = Мова
col-next = Наступний крок
col-done = Зроблено
done-repaired = Виправлено
done-optimized = Оптимізовано
done-metadata = Змінено
tile-books = Книги
tile-warnings = Попередження
tile-errors = Помилки
progress-ready = Готово
progress-checking = Перевірка: { $done } з { $total }
progress-done = Готово · книг: { $total } за { $secs } с
col-title = Назва
col-format = Формат
col-size = Розмір
status-valid = Коректна
status-warnings = Попередження
status-errors = Помилки
status-unreadable = Не читається
status-checking = Перевірка
status-not-checked = Не перевірено
sev-fatal = КРИТИЧНА
sev-error = ПОМИЛКА
sev-warning = ПОПЕРЕДЖЕННЯ
detail-counts = · помилок: { $errors }, попереджень: { $warnings } · { $ms } мс
detail-none = Зауважень немає.
detail-empty = Виберіть книгу, щоб побачити зауваження.
open-in-repair = Відкрити у «Виправити»
size-mb = { $mb } МБ
val-empty = Відкрийте книгу або перетягніть її сюди
val-hint = · перетягніть іншу книгу, щоб перевірити її
val-start-hint = «Перевірити» перевіряє одну книгу й нічого не зберігає. Щоб зберігати книги й будь-коли бачити їхні проблеми, додайте їх до бібліотеки.
val-many = Перетягнуто елементів: { $n }. «Перевірити» перевіряє одну книгу за раз.
val-next = Наступний крок: { $mode }
open-in-library = Відкрити в бібліотеці
check-first = Перевірити першу
tile-epub = EPUB
tile-missing = Бракує метаданих
copy-to-library = Копіювати до бібліотеки
in-library = У бібліотеці
choose-library = Вибрати теку бібліотеки…
copied-to-library = Скопійовано до бібліотеки як { $file }
library-note = Книги в бібліотеці перевіряються знову щоразу, коли змінюються.

## Metadata
open-book = Відкрити книгу…
prev-book = Попередня книга
next-book = Наступна книга
step-unsaved = Зміни ще не збережено: спершу збережіть або скасуйте їх
meta-empty = Відкрийте книгу або виберіть її в бібліотеці
meta-drop = Перетягніть EPUB сюди
meta-pick-validate = Вибрати в бібліотеці
meta-start-hint = Або в бібліотеці клацніть книгу правою кнопкою й виберіть «Відкрити в метаданих». Перехід до «Метадані» відкриває вибрану там книгу.
meta-file = · EPUB { $version } · { $mb } МБ
no-cover = Немає обкладинки
replace-cover = Замінити обкладинку…
f-title = Назва
f-subtitle = Підзаголовок
subtitle-epub3 = Лише EPUB 3
f-author = Автор
f-translator = Перекладач
f-editor = Редактор
f-illustrator = Ілюстратор
f-sort-as = Сортувати як
f-language = Мова
blang-none = Не вказано
blang-use = Використати «{ $tag }»
f-published = Опубліковано
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = січень лютий березень квітень травень червень липень серпень вересень жовтень листопад грудень
cal-months-day = січня лютого березня квітня травня червня липня серпня вересня жовтня листопада грудня
cal-weekdays = пн вт ср чт пт сб нд
date-day = { $d } { $month } { $y }
date-month = { $month } { $y }
date-none = Не вказано
date-year = Лише рік
date-month-only = Лише місяць
date-clear = Очистити
f-publisher = Видавництво
f-series = Серія
f-isbn = ISBN
f-identifier = Ідентифікатор
f-subjects = Теми
f-description = Опис
desc-rich-note = Показано як простий текст: курсив, жирний шрифт і посилання буде вилучено, якщо ви його зміните
fill-gaps = Заповнити з Open Library
fill-gaps-google = Заповнити з Google Books
enrich-busy = Пошук ISBN { $isbn }…
enrich-no-isbn = Спершу введіть правильний ISBN: пошук ведеться за ISBN
enrich-isbn-digit = Остання цифра ISBN не збігається з іншими: з цими цифрами він має закінчуватися на { $digit }
enrich-off = Open Library і Google Books вимкнено в налаштуваннях
enrich-done = Заповнено з { $provider }: { $fields }. Перевірте й збережіть.
enrich-nothing = { $provider }: нічого для порожніх полів
enrich-lang = деякі поля пропущено: знайдене видання іншою мовою
enrich-failed = Пошук не вдався: { $reason }
missing = Бракує полів: { $n }
revert = Скасувати
save = Зберегти

## Settings
settings = Налаштування
restore-defaults = Скинути налаштування
apply-at-once = Зміни застосовуються одразу
sec-appearance = Вигляд
s-theme = Тема
theme-system = Системна
theme-light = Світла
theme-dark = Темна
theme-rosegold = Рожева
theme-gold = Золота
s-text-size = Розмір тексту
size-small = Малий
size-normal = Звичайний
size-large = Великий
s-language = Мова
lang-system = Системна ({ $name })
sec-updates = Оновлення
s-check = Перевіряти
upd-launch = Під час запуску
upd-daily = Щодня
upd-weekly = Щотижня
upd-never = Ніколи
upd-note = Читає список випусків на github.com; нічого не надсилає ні про вас, ні про ваші книги. Нова версія встановлюється лише на ваш запит і лише тоді, коли її підпис дійсний: «Оновити й перезапустити» ставить її на місце програми; якщо в теку програми не можна писати, «Завантажити» зберігає її в «Завантаження». «За цією версією»: тестова збірка стежить за Beta, випуск — за Stable.
upd-store = Ця програма з Microsoft Store, і оновлення встановлює Store. Сам ePubLift їх не шукає.
s-channel = Канал
upd-ch-build = За цією версією
upd-ch-stable = Stable
upd-ch-beta = Beta
upd-check-now = Перевірити зараз
upd-checking = Перевірка…
upd-newest = { $version } — найновіша версія.
upd-failed = Не вдалося перевірити: { $reason }
upd-available = Вийшов ePubLift { $version }
upd-beta = бета
upd-notes = Що нового
upd-download = Завантажити
upd-install = Оновити й перезапустити
upd-installing = Оновлення…
upd-install-failed = Не вдалося замінити програму ({ $reason }); збережено в «Завантаження»: { $file }
upd-restart = ePubLift оновлено. Закрийте й відкрийте його знову.
upd-move-app = Перемістіть ePubLift до «Програми», щоб оновлювати його на місці.
upd-page = Сторінка випуску
upd-later = Пізніше
upd-skip = Пропустити цю версію
upd-close = Закрити
upd-downloading = Завантаження…
upd-downloaded = Завантажено: { $file }
upd-dl-failed = Не вдалося завантажити: { $reason }
upd-bad-sig = Підпис завантаженого файлу недійсний; його не збережено.
upd-no-file = Для цього комп’ютера ще немає підписаного файлу цієї версії; він є на сторінці випуску.
upd-replace = Закрийте ePubLift і замініть його новим.
upd-no-notes = До цього випуску немає нотаток.
sec-processing = Обробка
s-cores = Ядра
cores-note = Пакетна робота за замовчуванням використовує всі ядра, крім двох.
sec-output = Результат
s-save-to = Зберігати
save-next = Поруч із книгою
save-folder = У цю теку
s-folder = Тека
s-file-name = Ім’я файлу
name-keep = Як у файлу
name-title-author = Назва - Автор
name-author-title = Автор - Назва
name-isbn = Наприкінці імені
s-ascii = Імена ASCII
name-example = Приклад: { $file }
choose = Вибрати…
s-target = Ціль
s-image-format = Формат зображень
s-quality = Якість зображень
s-compression = Стиснення
comp-balanced = Збалансоване
comp-smallest = Найменше (повільно)
comp-smallest-note = Найменші файли ціною значно довшого кодування: для AVIF приблизно всемеро довше, для книжки з багатьма ілюстраціями — хвилини. Якість зображень не змінюється. «Оптимізувати» показує поступ, а «Зупинити» перериває роботу, нічого не записуючи.
s-fonts = Шрифти
fonts-cut = Урізати під книгу
fonts-cut-note = Кожен вбудований шрифт зберігає лише ті символи, які використовує книга. Шрифт, що намалював би книгу інакше або ліцензія якого це забороняє, лишається як є. Деякі ліцензії шрифтів забороняють змінювати шрифт.
img-keep = Залишити як є
opt-34-note = EPUB 3.4 — це чернетка: експериментально, і не всі рідери її підтримують.
sec-metadata = Метадані
s-on-save = Під час збереження
msave-keep = Зберегти оригінал
msave-over = Перезаписати оригінал
s-open-library = Open Library
s-google-books = Google Books
look-up = Шукати відсутні поля
s-api-key = Ключ API
api-key-hint = Необов’язково, для більшої кількості запитів
sec-ocr = Розпізнавання тексту (OCR)
s-models = Моделі
models-ready = Завантажено · { $mb } МБ
delete-models = Видалити моделі

## Save
save-done = Збережено як { $file }
save-updated = Оновлено { $file }
save-over-note = Збереження перезаписує оригінал
save-over-name = Збереження перезаписує оригінал і називає його { $file }
save-renamed = Перейменовано: { $file }
save-nothing = Нічого зберігати: жодне поле не змінено
save-required = Поле «{ $field }» не може бути порожнім: цього вимагає EPUB
save-removes = Збереження вилучає з книги: { $fields }
save-bad-isbn = Не збережено: ISBN недійсний
save-isbn-digit = Не збережено: остання цифра ISBN не збігається з іншими; з цими цифрами він має закінчуватися на { $digit }
save-isbn-uid = Не збережено: ISBN також є ідентифікатором книги. Виберіть інший ідентифікатор і збережіть, а потім очистьте ISBN.
save-bad-series = Не збережено: номер у серії має бути числом (4, 2.5, 1-6) і потребує назви серії
save-bad-cover = Не збережено: обкладинка має бути JPEG або PNG до 10 МБ
save-worse = Не збережено: у результаті було б більше помилок, ніж у книзі
save-failed = Не збережено: { $reason }
cover-new = Нова обкладинка: { $file } · { $kb } КБ
folder-none = Теку не вибрано

## Report
all-findings = Усі зауваження ({ $n })
save-report = Зберегти звіт…
filter-all = Усі
filter-errors = Помилки
filter-warnings = Попередження
report-saved = Звіт збережено як { $file }
more-kinds = + ще видів: { $n }

## Table
search-hint = Пошук
search-clear = Очистити пошук
shown = Показано { $shown } з { $total }

## Book actions
reveal-finder = Показати у Finder
reveal-folder = Показати в теці
revalidate = Перевірити знову
move-to-trash = Перемістити до Кошика
move-to-bin = Перемістити до Кошика
trashed = { $file } переміщено до Кошика
binned = { $file } переміщено до Кошика
undo = Повернути
trash-failed = Не переміщено: { $reason }
put-back-failed = Не повернуто: { $reason }
open-in-metadata = Відкрити в метаданих

## Validation profile
sec-validation = Перевірка
s-profile = Профіль
profile-none = Стандартний
profile-dict = Словник
profile-edupub = EDUPUB
profile-idx = Покажчик
profile-preview = Попередній перегляд
profile-note = Також перевіряє книги, написані за специфікацією розширення EPUB. Більшості книг потрібен «Стандартний».
profile-on = Профіль: { $name }

## Next step
go-repair = Продовжити у «Виправити»
missing-fields = Бракує: { $fields }

## Unique identifier
uid-none = Немає
uid-new-isbn = Створити новий з ISBN
uid-new-short = Новий:
uid-new-random = Створити новий випадковий (під час збереження)

## Library
summary-checked = Перевірено нових: { $new }, змінених: { $changed }
summary-moved = переміщено: { $n }
summary-gone = більше немає: { $n }
up-to-date = Усе актуально · книг: { $total }
rules-changed = Правила змінилися (epubveri { $version }): перевірити всі { $n } книг знову? Близько { $secs } с
recheck-all = Перевірити знову
later = Пізніше

## Repair (texts shared with the web page)
rep-working = Обробка…
rep-h-nothing = Нічого виправити автоматично
rep-h-nothing-valid = Нічого виправляти
rep-nothing = У цій книзі є проблеми, але для жодної немає виправлення, яке напевно було б правильним, — вирішувати має людина. Запустіть «Перевірити», щоб їх побачити.
rep-nothing-valid = Цей EPUB уже проходить перевірку. ✓
rep-plan = Доступно виправлень: { $n } — безпечних: { $s }, на ваш вибір: { $d }.
rep-select-all = Вибрати всі
rep-select-safe = Лише безпечні
rep-apply = Застосувати вибрані виправлення ({ $n })
rep-tier-safe = Безпечне
rep-tier-decide = На ваш вибір
rep-out-applied = Виправлено
rep-out-skipped = Пропущено
rep-out-reverted = Скасовано
rep-reverted-for = Скасовано автоматично: додало зауваження { $f }.
rep-none-applied = Жодне виправлення не застосовано, тож книга не змінилася.
rep-valid = Виправлена книга проходить перевірку.
rep-revealed = З’явилися зауваження, які завжди були в книзі: { $n }. Виправлення дозволило валідатору вперше перевірити її частину.
rep-again = Знайти ще виправлення →
tile-fatal = Критичні
rep-planning = Пошук виправлень…
rep-not-valid = Лишилися проблеми, про які має вирішити людина: їх показує «Перевірити».
rep-start-hint = Або в бібліотеці виберіть книгу з помилками й перейдіть до «Виправити».

## Optimize
open-in-optimize = Відкрити в «Оптимізувати»
open-in-ereader = Відкрити в «Е-рідер»
go-optimize = Продовжити в «Оптимізувати»
go-metadata = Продовжити в метаданих
tile-size = Розмір
tile-size-after = Після
tile-change = Зміна
opt-blocked-h = Ще не оптимізовано
opt-blocked-repair = У цій книзі помилок: { $n }. Книга з помилками не оптимізується: перетворення може її погіршити. Спершу виправте її.
opt-blocked-meta = У цій книзі помилок: { $n }, і її основні метадані неповні. Спершу доповніть метадані, потім виправте книгу: книга з помилками не оптимізується, бо перетворення може її погіршити.
opt-copy-note = Нічого не записується, доки ви не збережете; тоді як новий файл, а оригінал лишається.
opt-over-note = Нічого не записується, доки ви не збережете; тоді поверх оригіналу.
opt-warnings = Попереджень: { $n }; вони не заважають оптимізації.
opt-missing = Бракує метаданих: { $fields }. «Оптимізувати» не може їх додати, а «Метадані» може.
opt-settings = Змінити в налаштуваннях
opt-checking = Перевірка книги…
opt-working = Оптимізація…
opt-images = Перетворено зображень: { $n } з { $total }
opt-stop = Зупинити
opt-stopped = Зупинено. Нічого не записано.
opt-images-progress = зображення: { $n } з { $total }
opt-warnings-after = Лишилося попереджень: { $n }
opt-worse = Не збережено: в оптимізованій книзі було б помилок: { $n }.
opt-start-hint = Або в бібліотеці виберіть коректну книгу й виберіть «Оптимізувати».
why-h = Чому змінився розмір
why-images = Зображення: перетворено { $n } з { $total }
why-images-kept = Зображення залишено як є й запаковано знову
why-added = Файли, яких вимагає EPUB 3: { $files }
why-removed = Файли, що більше не потрібні: { $files }
why-changed = Текст, стилі й файли пакета оновлено до EPUB 3
why-changed-kobo = Текстові файли з розміткою сторінок і статистики Kobo, оновлені до EPUB 3
why-packaging = Незмінені файли, стиснуті знову
save-copy = Зберегти як копію
cancel = Скасувати
preview-ready = Ще не збережено: збережіть або скасуйте
opt-nothing-h = Цю книгу вже оптимізовано
opt-nothing = З поточними налаштуваннями в ній нічого не зміниться; зберігати нічого.

## About
about = Про програму
about-back = Назад
rp-title = Повідомити про проблему
rp-intro = Розкажіть, що ви робили й що пішло не так. Нижче — усе, що піде разом із нотаткою: версія програми, ваша система, налаштування, що впливають на результат, будова відкритої книги (але не її текст) і помилки, показані від запуску програми. Ніщо не залишає ваш комп’ютер, доки ви не відкриєте звіт на GitHub або не скопіюєте його.
rp-crash = Минулого разу ePubLift несподівано закрився. Повідомлення допоможе це виправити; подробиці збою нижче.
rp-note = Ваша нотатка
rp-note-hint = Що ви зробили і що сталося?
rp-with-name = Додати ім’я файлу книги
rp-sent = Що буде надіслано
rp-github = Відкрити на GitHub
rp-copy = Копіювати
rp-copied = Скопійовано. Вставте на MobileRead або в лист.
rp-public = Звіт на GitHub бачать усі.
about-desktop = Настільна програма
about-what = Набір інструментів EPUB для читачів і видавців, написаний на Rust: перевіряйте, доповнюйте метадані, виправляйте й оптимізуйте свої книги.
about-license = ePubLift — вільне програмне забезпечення: ви можете поширювати та/або змінювати його на умовах GNU Affero General Public License версії 3 або (на ваш вибір) будь-якої пізнішої версії. Воно постачається БЕЗ БУДЬ-ЯКИХ ГАРАНТІЙ.
about-license-text = Текст ліцензії
about-third-party = Ліцензії сторонніх компонентів
about-third-party-n = Ліцензії сторонніх компонентів ({ $n })
about-source = Вихідний код
about-privacy-h = Приватність
about-privacy = ePubLift працює на цьому комп’ютері; ваші книги ніколи не вивантажуються. В інтернет іде лише дві речі: перевірка оновлень питає github.com, чи є новіша версія; «Заповнити» надсилає ISBN книги до Open Library або Google Books, коли ви просите. Жодна з них не надсилає ваших книг.
about-privacy-store = ePubLift працює на цьому комп’ютері; ваші книги ніколи не вивантажуються. В інтернет іде лише одне: «Заповнити» надсилає ISBN книги до Open Library або Google Books, коли ви просите. Ваші книги не надсилаються. Програму оновлює Microsoft Store.
about-support-h = Підтримати ePubLift
about-support = ePubLift безкоштовний і лишиться безкоштовним, без реклами й стеження. Якщо він вам допомагає, ви можете підтримати його розробку.

## eReader
ere-run = Підготувати для Kobo
ere-note = Створює копію для Kobo (.kepub.epub) з розміткою сторінок і статистики читання Kobo; сама книга лишається. Нічого не записується, доки ви не збережете.
ere-blocked-h = Ще не готова для е-рідера
ere-blocked-repair = У цій книзі помилок: { $n }. Книга з помилками не перетворюється для е-рідера: перетворення може її погіршити. Спершу виправте її.
ere-blocked-meta = У цій книзі помилок: { $n }, і її основні метадані неповні. Спершу доповніть метадані, потім виправте книгу: книга з помилками не перетворюється для е-рідера.
ere-missing = Бракує метаданих: { $fields }. У бібліотеці рідера на їхньому місці буде порожньо; «Метадані» можуть їх додати.
ere-worse = Не збережено: у копії для Kobo було б помилок: { $n }.
ere-working = Підготовка копії для Kobo…
kobo-webp-note = Kobo показує зображення WebP лише з установленим плагіном WebP; без нього вони порожні. Залишайте як є, якщо на вашому Kobo його немає.
s-book-styles = Стилі книги
kobo-styles-kept = Збережені
kobo-styles-kepubify = Як у kepubify
img-jpeg-note = Зображення WebP, AVIF і JPEG XL стають JPEG (PNG, якщо без втрат або з прозорістю); зображення JPEG і PNG лишаються як є. Книга може збільшитися.
ere-start-hint = Або в бібліотеці виберіть коректну книгу й виберіть «Е-рідер».
opt-errors-stay = У цій книзі помилок, які «Виправити» не може виправити: { $n }; це може зробити лише людина. «Оптимізувати» їх не виправляє, і вони лишаються в книзі; результат зберігається, лише якщо жоден вид помилок не зростає.
ere-errors-stay = У цій книзі помилок, які «Виправити» не може виправити: { $n }; це може зробити лише людина. Копія для Kobo їх зберігає; її буде збережено, лише якщо жоден вид помилок не зростає.
opt-run-anyway = Однаково оптимізувати
ere-run-anyway = Однаково підготувати для Kobo
opt-errors-left = Лишилося помилок: { $n }, усі вже були в книзі
opt-alt-revealed = EPUB 3 вимагає альтернативний текст для зображень ({ $n }), чого EPUB 2 не перевіряв
opt-rose = Не збережено: оптимізація додала б помилки таких видів: { $kinds }
ere-rose = Не збережено: копія для Kobo додала б помилки таких видів: { $kinds }
arc-archive = Архівувати
open-archive = Відкрити архів…
arc-empty-restore = Відкрийте архів .eparc
arc-start-hint-archive = Книгу пакують у менший архів .eparc; саму книгу не змінюють.
arc-start-hint-restore = Книгу з архіву .eparc повертають як EPUB, і кожен файл звіряють з архівом.
arc-note-archive = Нічого не записується, доки ви не збережете. Перш ніж архів запропонують, його знову відкривають тут і кожен файл порівнюють із файлом книги.
arc-note-restore = Нічого не записується, доки ви не збережете. Кожен файл звіряють із контрольною сумою, яку записав архів.
arc-verified-archive = Відкрито знову для перевірки: усі файли книги ({ $n }) повернулися байт у байт.
arc-verified-restore = Усі файли ({ $n }) збіглися з контрольними сумами архіву.
arc-content-exact = Вміст той самий; контейнер .epub записано наново, тож файл загалом може не бути ідентичним.
arc-restored-valid = Відновлена книга проходить перевірку.
arc-restored-errors = У відновленій книзі помилок: { $n }; вони були в ній під час архівування.
arc-working-archive = Архівування й перевірка…
arc-working-restore = Відновлення…
open-in-archive = Відкрити в архіві
arc-drop-restore = Перетягніть архів .eparc сюди
about-engines-h = Рушії
eng-epubveri = Валідатор: перевіряє книгу на відповідність специфікації EPUB
eng-epubsana = Виправляч: пропонує виправлення й застосовує вибрані вами
eng-imagoverto = Зображення: перетворює їх, зберігаючи оригінал, коли він кращий
eng-kepubverto = Kobo: готує копію для е-рідера (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Скасувати
ok = OK
bat-key = { $n ->
    [one] Виправити цю книгу
   *[other] Виправити ці книги ({ $n })
}
bat-ask = Виправити книги ({ $n }) на місці? Оригінали буде переміщено до { $folder }
bat-go = Безпечні виправлення
bat-go-all = Усі виправлення
bat-running = Виправлення: { $done } з { $total }…
bat-repaired = Виправлено книг: { $n }
bat-left = досі з помилками: { $n }
bat-untouched = потребують рішення у «Виправити»: { $n }
bat-unchanged = нічого виправляти: { $n }
bat-failed = Не вдалося: { $n }: { $reason }
bat-stopped = зупинено
bat-show = Показати оригінали
bat-undone = Повернуто оригіналів: { $n }
organize = Упорядкувати за автором
org-reading = Читання авторів: { $done } з { $total }
org-plan = Книг: { $n } → тек авторів: { $folders }
org-in-place = уже на місці: { $n }
org-no-author = без автора лишаються: { $n }
org-nothing = Кожна книга вже в теці свого автора
org-go = Перемістити книги ({ $n })
org-moving = Переміщення книг…
org-moved = Переміщено книг: { $n }
org-failed = Не переміщено: { $n }: { $reason }
org-undone = Повернуто книг: { $n }
org-style-name = Ім’я Прізвище
org-style-sort = Прізвище, Ім’я
col-folder = Тека
col-file = Файл
col-now-in = Тепер у

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Перейменувати
bulk-edit-key = Змінити метадані
bulk-scope-chosen = { $n ->
    [one] Вибрана книга
   *[other] Вибрані книги ({ $n })
}
bulk-scope-shown = { $n ->
    [one] Показана книга
   *[other] Показані книги ({ $n })
}
bulk-scope-all = Нічого не вибрано: усі показані книги ({ $n })
tick-row = Вибрати цю книгу; із Shift — і книги між ними
tick-all = Вибрати всі показані книги
tick-none = Скасувати вибір
chosen-count = Вибрано: { $n }
bulk-rename-menu = { $n ->
    [one] Перейменувати…
   *[other] Перейменувати книги ({ $n })…
}
bulk-edit-menu = { $n ->
    [one] Змінити метадані 1 книги…
   *[other] Змінити метадані книг ({ $n })…
}
bulk-reading = Читання метаданих: { $done } з { $total }
bulk-by-title = Назва - Автор
bulk-by-author = Автор - Назва
bulk-rename-plan = Нових імен: { $n }
bulk-same-name = уже так названо: { $n }
bulk-no-title = без назви зберігають ім’я: { $n }
bulk-unreadable = не вдалося прочитати: { $n }
bulk-rename-nothing = Кожна книга вже так названа
bulk-rename-go = Перейменувати книги ({ $n })
bulk-form = { $n ->
    [one] Змінити 1 книгу
   *[other] Змінити книги ({ $n })
}
bulk-form-hint = { $n ->
    [one] Змініть ці поля в цій книзі. Поле на «Залишити» лишається як є.
   *[other] Змініть ці поля в усіх книгах ({ $n }). Поле на «Залишити» лишається таким, як у кожній книзі.
}
bulk-keep = Залишити
bulk-set = Встановити
bulk-clear = Очистити
bulk-number = Нумерувати з
bulk-add = Додати
bulk-remove = Вилучити
bulk-replace = Замінити на
f-series-number = Номер у серії
bulk-hint-list = Розділяйте знаком ;
bulk-hint-language = напр. en, uk, pt-BR
bulk-rename-too = Також перейменувати файли
bulk-preview = Попередній перегляд
bulk-back = Назад
bulk-empty = Полю, якому задано значення, потрібне значення
bulk-bad-number = Номер у серії, з якого почати, має бути цілим числом
bulk-bad-language = Мова не є мовним тегом (en, uk, pt-BR)
bulk-nothing-chosen = Виберіть поле для зміни або «Також перейменувати файли»
bulk-file-name = Ім’я файлу
bulk-change = Змінюється книг: { $n }
bulk-same = уже мають ці значення: { $n }
bulk-refused-n = пропущено: { $n }
bulk-refused = пропущено
bulk-refused-required = пропущено: книзі потрібні назва й мова
bulk-refused-series = пропущено: номеру потрібна назва серії
bulk-nothing = Нічого змінювати
bulk-backup = оригінали буде переміщено до { $folder }
bulk-save = Зберегти книги ({ $n })
bulk-saving = Збереження: { $done } з { $total }…
bulk-saved = Збережено книг: { $n }
bulk-renamed = перейменовано: { $n }
bulk-worse = лишилися як були: { $n }; збереження додало б помилки
bulk-undone = Повернуто книг: { $n }
col-new-name = Нове ім’я
col-now = Зараз
col-book = Книга
col-field = Поле
col-new = Нове
