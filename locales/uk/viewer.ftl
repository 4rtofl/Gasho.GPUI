# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Відкрити у вікні перегляду
viewer-close = Закрити (Esc)
viewer-open-elsewhere = Відкрити в іншій програмі
viewer-open-elsewhere-tip = Зберегти на цьому пристрої лише для читання й відкрити в типовій програмі ОС
viewer-opening = Відкриття…
viewer-opened = Файл передано іншій програмі. Якщо він не відкриється, відкрийте збережений файл самі: { $file }
viewer-not-opened = Не вдалося відкрити файл в іншій програмі: { $error }
viewer-folder-not-made = Не вдалося створити папку для збереження: { $error }
viewer-save = Зберегти
viewer-save-tip = Зберегти на цьому пристрої
viewer-save-tip-busy = Зберігається інший файл. Коли він збережеться, можна буде зберегти цей.
viewer-saving = Збереження…
viewer-kind = Файл { $extension }
viewer-kind-unknown = Файл
viewer-loading = Завантаження…
viewer-empty = Файл порожній.
viewer-offline = Робочий сервер офлайн, тож файл не можна прочитати. Відкрийте його знову, коли сервер підключиться.
viewer-too-large = Файл більший за 50 МБ, тож його вміст не показано. Натисніть «Зберегти», щоб зберегти його на цьому пристрої.
viewer-text-too-large = Файл завеликий, тож його вміст не показано. Текст може мати до 1 МБ.
viewer-not-shown = Вміст файлів цього формату не можна показати.
viewer-not-shown-large = Вміст файлів цього формату не можна показати. (Текстові файли можуть мати до 1 МБ.)
viewer-not-text = Вміст не можна показати, бо він не читається як текст UTF-8. Файл має інше кодування, або це не текст.
viewer-reader-stopped = Не вдалося відкрити файл. Процес, що читає вміст, зупинився на півдорозі.
viewer-timed-out = Не вдалося відкрити файл. За 30 секунд вміст не прочитано, тож читання зупинено.
viewer-given-up = Читання файлу зупинено.

## A 3D model

viewer-model-broken = Не вдалося відкрити файл: він пошкоджений.
viewer-model-empty = Не відображається: у файлі немає 3D-поверхонь.
viewer-model-too-fine = Не відображається: модель надто детальна.
viewer-model-too-complex = Не відображається: модель надто складна.
viewer-model-version = Файли glTF { $version } не відображаються. Підтримується лише версія 2.
viewer-model-needs = Не відображається: файл використовує непідтримуване розширення { $name }.
viewer-model-elsewhere = Не відображається: частина вмісту міститься в іншому файлі.
viewer-model-size = Глибина { $depth } × ширина { $width } × висота { $height }
viewer-model-size-meters = Глибина { $depth } × ширина { $width } × висота { $height } м
viewer-model-size-tip = У файлі не вказано одиницю довжини та напрямок угору. Більшість програм для 3D-друку читають довжини в мм. Модель показано так, що вгору спрямована вісь { $up }.
viewer-model-size-meters-tip = Довжини читаються в метрах, як визначає glTF. Деякі програми експортують їх у мм без перерахунку.
viewer-model-triangles = Трикутників: { $count }
viewer-model-pictures-missing = Текстури, які не вдалося прочитати, замінено суцільним кольором.
viewer-model-front = Спереду
viewer-model-front-tip = Вигляд спереду, модель видно повністю
viewer-model-top = Згори
viewer-model-top-tip = Вигляд згори, модель видно повністю
viewer-model-side = Збоку
viewer-model-side-tip = Вигляд справа, модель видно повністю
viewer-model-flat-tip = Модель пласка, з цього боку її не видно

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Назву не вказано
viewer-font-weight = Насиченість
viewer-font-weights = { $min }–{ $max } (показано: { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Автор
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Ліцензія
viewer-font-not-said = Не вказано
viewer-font-field = Введіть текст для зразка
viewer-font-absent = Немає в цьому шрифті: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = латинські літери
viewer-font-digits = цифри
viewer-font-hiragana = хірагана
viewer-font-kanji = кандзі
viewer-font-missing = □ — символ, якого немає в цьому шрифті.
viewer-font-colored = Символи, намальовані кольором або у вигляді зображень, не можна показати правильно.
viewer-font-broken = Не вдалося відкрити файл. Він пошкоджений, або це не файл шрифту.
viewer-font-only-images = Шрифти, символи яких є зображеннями, не можна показати.
viewer-font-too-detailed = Цей шрифт не можна показати, бо його символи надто деталізовані.
viewer-font-text-too-long = Такий довгий текст не можна показати, бо символи шрифту дуже деталізовані. Спробуйте коротший текст.

viewer-book-broken = Не вдалося відкрити файл. Він пошкоджений, або це не файл EPUB.
viewer-book-drm = Ця електронна книга не відкривається: її захищено DRM — технологією, яка не дає копіювати.
viewer-book-no-chapter = Не вдається показати текст: файл цього розділу не читається.
viewer-book-empty-chapter = У цьому розділі немає тексту для показу.
viewer-book-broken-chapter = Файл цього розділу пошкоджений, тому показано лише ту частину, яку вдалося прочитати.
viewer-book-long-chapter = Цей розділ довгий, тому показано лише першу частину.
viewer-book-many-pictures = Деякі зображення не показано: у цьому розділі їх багато або вони надто довго малюються.
viewer-book-no-picture = Зображення не можна показати
viewer-book-no-picture-named = Зображення не можна показати: { $name }
viewer-book-chapter = Розділ { $number }
viewer-book-contents = Зміст
viewer-book-text = Текст
viewer-book-previous = Попередній розділ
viewer-book-next = Наступний розділ
viewer-book-smaller = Зменшити текст
viewer-book-larger = Збільшити текст

viewer-json-search = Пошук за назвами та значеннями
viewer-json-not-found = Не знайдено
viewer-json-previous = Назад
viewer-json-next = Далі
viewer-json-copy-path = Копіювати шлях
viewer-json-copy-value = Копіювати значення
viewer-json-copied = Скопійовано
viewer-json-line-broken = Не вдається прочитати як JSON
viewer-json-broken = Помилка синтаксису JSON у рядку { $line }. Файл показано як текст.
viewer-json-broken-large = Помилка синтаксису JSON у рядку { $line }. Як текст можна показати лише файли до 1 МБ.
viewer-json-too-many = У файлі понад 600 000 елементів, тому його вміст не показано.
viewer-json-too-large = Файл завеликий, тому його вміст не показано. JSON може бути не більшим за 10 МБ.
viewer-diagram-name = Схема Mermaid
viewer-diagram-reading = Побудова схеми…
viewer-diagram-scale = Масштаб
viewer-diagram-fit = Вмістити
viewer-diagram-fit-tip = Повернути розмір, за якого видно всю схему
viewer-diagram-large = Збільшити
viewer-diagram-large-tip = Показати на все вікно
viewer-diagram-save = Зберегти як зображення
viewer-diagram-save-tip = Зберегти схему на цьому пристрої як зображення PNG
viewer-diagram-saved = Збережено: { $file }
viewer-diagram-not-saved = Не вдалося зберегти: { $error }
viewer-diagram-no-picture = Не вдалося зробити з неї зображення
viewer-diagram-no-dialog = Не вдалося відкрити вікно збереження: { $error }
viewer-diagram-not-painted = Не вдалося побудувати схему.
viewer-diagram-too-large = Схема завелика, тому її не можна побудувати. Показано як текст.
viewer-diagram-too-long = Побудова схеми тривала надто довго, тож її зупинено. Показано як текст.
viewer-diagram-failed = Не вдалося побудувати схему. Показано як текст.
viewer-mermaid-no-kind = Не можна побудувати схему: на початку не вказано її тип, наприклад flowchart. Показано як текст.
viewer-mermaid-other-kind = Побудувати можна лише блок-схеми та діаграми послідовності. Цю схему ({ $kind }) показано як текст.
viewer-mermaid-not-yet = Не можна побудувати схему: у ній є синтаксис, який ще не підтримується. Показано як текст.
viewer-mermaid-broken = Помилка синтаксису Mermaid. Показано як текст.
viewer-mermaid-broken-at = Помилка синтаксису Mermaid у рядку { $line }. Показано як текст.
viewer-mermaid-too-large = Файл завеликий, тому його вміст не показано. Схема Mermaid може бути не більшою за 1 МБ.
viewer-notebook-not-one = Це не Jupyter Notebook: структура файлу неправильна. Файл показано як текст.
viewer-notebook-not-one-large = Це не Jupyter Notebook: структура файлу неправильна. Як текст можна показати лише файли до 1 МБ.
viewer-notebook-old = Цей Jupyter Notebook у старому форматі (nbformat 3 або раніше), тож його не можна показати за комірками. Файл показано як текст.
viewer-notebook-old-large = Цей Jupyter Notebook у старому форматі (nbformat 3 або раніше), тож його не можна показати за комірками. Як текст можна показати лише файли до 1 МБ.
viewer-notebook-empty = У цьому блокноті немає комірок.
viewer-notebook-more-cells = { $count ->
    [one] Блокнот великий, тож не показано ще { $count } комірку.
    [few] Блокнот великий, тож не показано ще { $count } комірки.
    [many] Блокнот великий, тож не показано ще { $count } комірок.
   *[other] Блокнот великий, тож не показано ще { $count } комірки.
}
viewer-notebook-large-cell = Ця комірка завелика, тож її не показано.
viewer-notebook-more-results = { $count ->
    [one] Результатів забагато, тож не показано ще { $count } результат.
    [few] Результатів забагато, тож не показано ще { $count } результати.
    [many] Результатів забагато, тож не показано ще { $count } результатів.
   *[other] Результатів забагато, тож не показано ще { $count } результату.
}
viewer-notebook-more-lines = { $count ->
    [one] Текст задовгий, тож не показано ще { $count } рядок.
    [few] Текст задовгий, тож не показано ще { $count } рядки.
    [many] Текст задовгий, тож не показано ще { $count } рядків.
   *[other] Текст задовгий, тож не показано ще { $count } рядка.
}
viewer-notebook-html-cell = Ця комірка — HTML, тож тут не можна показати вміст.
viewer-notebook-html-cell-pictures = Ця комірка — HTML, тож тут показано лише зображення.
viewer-notebook-html-attachment = Це вкладення — HTML, тож тут не можна показати вміст.
viewer-notebook-html-attachment-pictures = Це вкладення — HTML, тож тут показано лише зображення.
viewer-notebook-html-result = Цей результат — HTML, тож тут не можна показати вміст.
viewer-notebook-html-result-pictures = Цей результат — HTML, тож тут показано лише зображення.
viewer-notebook-attachment-not-shown = Це вкладення ({ $type }) не можна показати тут.
viewer-notebook-result-not-shown = Цей результат ({ $type }) не можна показати тут.
viewer-notebook-picture-too-large = Зображення завелике, його не можна показати.
viewer-notebook-picture-not-read = Не вдалося показати зображення.
viewer-frames-play = Відтворити
viewer-frames-stop = Зупинити
viewer-frame-previous = Попередній кадр
viewer-frame-next = Наступний кадр

viewer-play = Відтворити
viewer-pause = Призупинити
viewer-sound-not-played = Не вдається відтворити звук. { $why }
viewer-sound-broken = Цей звук не можна відтворити. Файл пошкоджений, або його формат не підтримується.
viewer-sound-timed-out = За 30 секунд звук не прочитано, тож читання зупинено.
viewer-sound-reader-stopped = Процес, який читає звук, перервався.
viewer-sound-no-device = Пристрій виведення звуку не знайдено.
viewer-sound-device-busy = Пристрій виведення звуку зайнятий іншою програмою.
viewer-sound-device-failed = Не вдалося використати пристрій виведення звуку ({ $error }).
viewer-sound-no-library = На цьому пристрої немає бібліотеки для відтворення звуку (libasound.so.2).
viewer-archive-facts = Файлів: { $count } · після розпакування { $size }
viewer-archive-cut = Файлів забагато, тож показано лише рядки 1–{ $count }.
viewer-archive-empty = У цьому архіві немає файлів.
viewer-archive-password = Не відкривається: файл захищено паролем.
viewer-archive-unsupported = Не відкривається: файл стиснуто непідтримуваним способом.
viewer-archive-too-much-memory = Не відкривається: знадобилося б забагато пам’яті.
viewer-archive-split = Не відкривається: це лише частина розділеного архіву.
viewer-archive-broken = Не вдалося відкрити файл. Він не читається як архів і, можливо, пошкоджений.
viewer-archive-broken-file = Не вдалося видобути файл з архіву. Можливо, він пошкоджений.
viewer-archive-no-file = Не відкривається: це посилання або інший об’єкт без власного вмісту.
viewer-mail-facts = Вкладень: { $count }
viewer-mail-no-subject = (Без теми)
viewer-mail-from = Від
viewer-mail-to = Кому
viewer-mail-cc = Cc
viewer-mail-date = Дата
viewer-mail-unnamed = Вкладення { $number }{ $extension }
viewer-mail-no-body = У цьому листі немає тексту.
viewer-mail-only-rtf = Текст листа не можна показати: його формат (RTF) не підтримується.
viewer-mail-sealed = Текст листа не можна показати: він зашифрований або підписаний цифровим підписом (S/MIME або PGP).
viewer-mail-cut = Текст довгий, тож показано лише перший 1 МБ.
viewer-mail-broken = Не вдалося відкрити файл. Він не читається як лист і, можливо, пошкоджений.
viewer-mail-broken-file = Не вдалося видобути файл із листа. Можливо, він пошкоджений.
viewer-mail-no-contents = Вмісту цього файлу немає в листі.
viewer-mail-embedded = Не можна видобути: це рисунок або таблиця, вбудовані в текст.
viewer-image-broken = Не вдалося показати зображення. Можливо, воно пошкоджене.
viewer-image-too-large = Зображення завелике, тож його не показано.
viewer-inner-save-timed-out = Збереження не завершилося за 10 хвилин, тож його зупинено.
viewer-inner-save-stopped = Процес, який видобуває файл, перервався.
viewer-video-press = { $name } (натисніть, щоб відтворити)
viewer-full-screen = На весь екран
viewer-full-screen-leave = Вийти з повноекранного режиму
viewer-video-broken = Це відео не можна відтворити. Файл пошкоджений, або його формат не підтримується.
viewer-video-no-picture = У цьому файлі немає відео.
viewer-video-codec = Це відео не можна відтворити. Відео { $what } не підтримується.
viewer-video-codec-in-webm = Це відео не можна відтворити. Відео { $what } у файлі webm не підтримується.
viewer-video-h264-not-here = Це відео не можна відтворити. У цій ОС не можна відтворити відео H.264. Можливо, його відкриє інша програма.
viewer-video-h264-no-media-foundation = Це відео не можна відтворити. У цій Windows немає компонента для відтворення відео H.264 (Media Foundation).
viewer-video-h264-refused = Це відео не можна відтворити. macOS не може відтворити це відео H.264 ({ $what }).
viewer-video-timed-out = За 30 секунд відео не прочитано, тож читання зупинено.
viewer-video-reader-stopped = Процес, який читає відео, перервався.
viewer-video-silent = Не вдається відтворити звук. { $why }
viewer-video-sound-codec = Звуку немає. Звук { $what } не підтримується.
viewer-video-sound-unknown = Звуку немає. Звук у цьому форматі не підтримується.
viewer-video-sound-aac = Звуку немає. Цей різновид звуку AAC не підтримується.
viewer-video-sound-aac-channels = Звуку немає. Звук AAC із 3 і більше каналами не підтримується.
viewer-video-sound-not-aac = Звуку немає. Підтримується лише звук AAC.
viewer-video-sound-opus = Звуку немає. Цей звук Opus не підтримується.
viewer-video-sound-opus-channels = Звуку немає. Звук Opus із 3 і більше каналами не підтримується.
viewer-video-sound-vorbis = Звуку немає. Цей звук Vorbis не підтримується.
viewer-video-sound-in-webm = Звуку немає. Підтримується лише звук Opus і Vorbis.
viewer-part-whole = Сервер Gasho не дозволив читати файл із середини
viewer-part-changed = Файл змінився під час читання
viewer-pdf-broken = Не вдалося відкрити файл. Він не читається як PDF і, можливо, пошкоджений.
viewer-pdf-locked = Не відкривається: файл захищено паролем.
viewer-pdf-unknown-lock = Цей PDF не відкривається: його спосіб шифрування не підтримується.
viewer-page-not-shown = Цю сторінку не можна показати. { $why }
viewer-page-not-shown-zoomed = Цю сторінку не можна показати в цьому масштабі. { $why }
viewer-page-timed-out = Сторінку не намальовано за 30 секунд, тож малювання зупинено.
viewer-page-stopped = Процес, який малює сторінку, перервався.
viewer-page-drawing = Сторінка малюється…
viewer-page-not-shown-short = Не намалювати
viewer-page-drawing-short = Малюється…
viewer-word-broken = Не вдалося відкрити файл. Він не читається як файл Word і, можливо, пошкоджений або має інший формат.
viewer-word-no-text = Не вдалося відкрити файл. З нього не вдається прочитати текст. Можливо, він пошкоджений або містить лише зображення.
viewer-word-95 = Не вдалося відкрити файл. Текст файлів, створених у Word 95 японською та деякими іншими мовами, прочитати не можна.
viewer-word-doc-note = Файл у старому форматі Word, тож показано лише текст і таблиці. Оригінал має інший вигляд.
viewer-powerpoint-broken = Не вдалося відкрити файл. Він не читається як файл PowerPoint і, можливо, пошкоджений або має інший формат.
viewer-powerpoint-empty = У файлі немає жодного слайда.
viewer-powerpoint-ppt-note = Файл у старому форматі PowerPoint, тож показано лише текст слайдів. Оригінал має інший вигляд.
viewer-chart-not-shown = Не вдається показати цю діаграму.
viewer-chart-title = Назва діаграми
viewer-chart-axis-title = Назва осі
viewer-chart-series = Ряд { $number }
viewer-chart-hundreds = Сотні
viewer-chart-thousands = Тисячі
viewer-chart-ten-thousands = Десятки тисяч
viewer-chart-hundred-thousands = Сотні тисяч
viewer-chart-millions = Мільйони
viewer-chart-ten-millions = Десятки мільйонів
viewer-chart-hundred-millions = Сотні мільйонів
viewer-chart-billions = Мільярди
viewer-chart-trillions = Трильйони
viewer-zoom = Масштаб
viewer-zoom-in = Збільшити
viewer-zoom-out = Зменшити
viewer-zoom-width = За шириною
viewer-zoom-width-tip = Підігнати ширину сторінок під рамку
viewer-zoom-whole = Увесь слайд
viewer-zoom-whole-tip = Підігнати весь слайд під рамку
viewer-slide-previous = Попередній слайд
viewer-slide-next = Наступний слайд
viewer-excel-locked = Не відкривається: файл захищено, наприклад паролем.
viewer-excel-broken = Не вдалося відкрити файл. Він пошкоджений, або це не файл Excel.
viewer-excel-too-wide = Не можна показати: клітинки займають завеликий діапазон. Натисніть «Відкрити в іншій програмі», щоб відкрити файл в Excel або схожій програмі.
viewer-sheet-empty = На цьому аркуші немає клітинок для показу.
viewer-sheet-not-read = Не вдалося прочитати цей аркуш. Натисніть «Відкрити в іншій програмі», щоб переглянути його.
viewer-sheet-timed-out = За 30 секунд цей аркуш не прочитано, тож читання зупинено. Натисніть «Відкрити в іншій програмі», щоб переглянути його.
viewer-table-cut = Таблиця велика, тож показано лише рядки 1–{ $count }.
viewer-table-cut-in-row = Таблиця велика, тож показано лише рядки 1–{ $count }, останній — частково.
viewer-table-cell = Рядок { $row } · { $column }

viewer-database-not-sqlite = Не вдалося відкрити файл. Він зашифрований або не є базою даних SQLite.
viewer-database-broken = Не вдалося відкрити файл. Він пошкоджений, тому його неможливо прочитати.
viewer-database-no-tables = У цій базі даних немає таблиць.
viewer-database-table-unread = Не вдалося прочитати рядки цієї таблиці.
viewer-database-wal = Ця база даних у режимі WAL. Щойно записані рядки можуть ще не відображатися.
viewer-database-rows = { $count ->
    [one] { $count } рядок
    [few] { $count } рядки
    [many] { $count } рядків
   *[other] { $count } рядка
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ рядок
    [few] { $count }+ рядки
    [many] { $count }+ рядків
   *[other] { $count }+ рядка
}
viewer-database-rows-cut = Деякі рядки не показано, бо вони містять великі значення.
viewer-database-rows-unread = Деякі рядки не вдалося прочитати.
viewer-database-cell-unread = Не читається
viewer-database-cell-text = Текст, { $size }
viewer-database-cell-binary = Двійкові дані, { $size }
