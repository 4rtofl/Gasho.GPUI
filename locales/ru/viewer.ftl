# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Открыть в окне просмотра
viewer-close = Закрыть (Esc)
viewer-open-elsewhere = Открыть в другом приложении
viewer-open-elsewhere-tip = Сохранить на этом устройстве только для чтения и открыть в приложении ОС по умолчанию
viewer-opening = Открытие…
viewer-opened = Файл передан другому приложению. Если он не откроется, откройте сохранённый файл сами: { $file }
viewer-not-opened = Не удалось открыть файл в другом приложении: { $error }
viewer-folder-not-made = Не удалось создать папку для сохранения: { $error }
viewer-save = Сохранить
viewer-save-tip = Сохранить на этом устройстве
viewer-save-tip-busy = Сохраняется другой файл. Когда он сохранится, можно будет сохранить этот.
viewer-saving = Сохранение…
viewer-kind = Файл { $extension }
viewer-kind-unknown = Файл
viewer-loading = Загрузка…
viewer-empty = Файл пустой.
viewer-offline = Рабочий сервер не в сети, поэтому файл нельзя прочитать. Откройте его снова, когда сервер подключится.
viewer-too-large = Файл больше 50 МБ, поэтому его содержимое не показано. Нажмите «Сохранить», чтобы сохранить его на этом устройстве.
viewer-text-too-large = Файл слишком большой, поэтому его содержимое не показано. Максимум для текста — 1 МБ.
viewer-not-shown = Содержимое файлов этого формата нельзя показать.
viewer-not-shown-large = Содержимое файлов этого формата нельзя показать. (Максимум для текстовых файлов — 1 МБ.)
viewer-not-text = Содержимое нельзя показать: оно не читается как текст в UTF-8. У файла другая кодировка, или это не текст.
viewer-reader-stopped = Не удалось открыть файл. Процесс, который читает содержимое, прервался.
viewer-timed-out = Не удалось открыть файл. За 30 секунд содержимое не прочиталось, поэтому чтение остановлено.
viewer-given-up = Чтение файла остановлено.

## A 3D model

viewer-model-broken = Не удалось открыть файл: он повреждён.
viewer-model-empty = Не отображается: в файле нет 3D-поверхностей.
viewer-model-too-fine = Не отображается: модель слишком подробная.
viewer-model-too-complex = Не отображается: модель слишком сложная.
viewer-model-version = Файлы glTF { $version } не отображаются. Поддерживается только версия 2.
viewer-model-needs = Не отображается: файл использует неподдерживаемое расширение { $name }.
viewer-model-elsewhere = Не отображается: часть содержимого находится в другом файле.
viewer-model-size = Глубина { $depth } × ширина { $width } × высота { $height }
viewer-model-size-meters = Глубина { $depth } × ширина { $width } × высота { $height } м
viewer-model-size-tip = В файле не указаны единица длины и направление вверх. Большинство программ для 3D-печати читают длины в мм. Модель показана так, что вверх направлена ось { $up }.
viewer-model-size-meters-tip = Длины читаются в метрах, как задано в glTF. Некоторые программы экспортируют их в мм без пересчёта.
viewer-model-triangles = Треугольников: { $count }
viewer-model-pictures-missing = Текстуры, которые не удалось прочитать, заменены сплошным цветом.
viewer-model-front = Спереди
viewer-model-front-tip = Вид спереди, модель видна целиком
viewer-model-top = Сверху
viewer-model-top-tip = Вид сверху, модель видна целиком
viewer-model-side = Сбоку
viewer-model-side-tip = Вид справа, модель видна целиком
viewer-model-flat-tip = Модель плоская, с этой стороны её не видно

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Название не указано
viewer-font-weight = Насыщенность
viewer-font-weights = { $min }–{ $max } (показано: { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Автор
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Лицензия
viewer-font-not-said = Не указано
viewer-font-field = Введите текст для образца
viewer-font-absent = Нет в этом шрифте: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = латинские буквы
viewer-font-digits = цифры
viewer-font-hiragana = хирагана
viewer-font-kanji = кандзи
viewer-font-missing = □ — символ, которого нет в этом шрифте.
viewer-font-colored = Символы, нарисованные цветом или в виде изображений, нельзя показать правильно.
viewer-font-broken = Не удалось открыть файл. Он повреждён, или это не файл шрифта.
viewer-font-only-images = Шрифты, символы которых — изображения, показать нельзя.
viewer-font-too-detailed = Этот шрифт нельзя показать: его символы слишком детализированы.
viewer-font-text-too-long = Такой длинный текст нельзя показать: символы шрифта сильно детализированы. Попробуйте текст покороче.

viewer-book-broken = Не удалось открыть файл. Он повреждён, или это не файл EPUB.
viewer-book-drm = Эта электронная книга не открывается: она защищена DRM — технологией, которая не даёт копировать.
viewer-book-no-chapter = Не удаётся показать текст: файл этой главы не читается.
viewer-book-empty-chapter = В этой главе нет текста для показа.
viewer-book-broken-chapter = Файл этой главы повреждён, поэтому показана только та часть, которую удалось прочитать.
viewer-book-long-chapter = Эта глава длинная, поэтому показана только первая часть.
viewer-book-many-pictures = Некоторые изображения не показаны: в этой главе их много или они слишком долго рисуются.
viewer-book-no-picture = Изображение нельзя показать
viewer-book-no-picture-named = Изображение нельзя показать: { $name }
viewer-book-chapter = Глава { $number }
viewer-book-contents = Содержание
viewer-book-text = Текст
viewer-book-previous = Предыдущая глава
viewer-book-next = Следующая глава
viewer-book-smaller = Уменьшить текст
viewer-book-larger = Увеличить текст

viewer-json-search = Поиск по именам и значениям
viewer-json-not-found = Не найдено
viewer-json-previous = Назад
viewer-json-next = Далее
viewer-json-copy-path = Копировать путь
viewer-json-copy-value = Копировать значение
viewer-json-copied = Скопировано
viewer-json-line-broken = Не удаётся прочитать как JSON
viewer-json-broken = Ошибка синтаксиса JSON в строке { $line }. Файл показан как текст.
viewer-json-broken-large = Ошибка синтаксиса JSON в строке { $line }. Как текст можно показать только файлы до 1 МБ.
viewer-json-too-many = В файле больше 600 000 элементов, поэтому его содержимое не показывается.
viewer-json-too-large = Файл слишком большой, поэтому его содержимое не показывается. JSON может быть не больше 10 МБ.
viewer-diagram-name = Схема Mermaid
viewer-diagram-reading = Построение схемы…
viewer-diagram-scale = Масштаб
viewer-diagram-fit = Целиком
viewer-diagram-fit-tip = Вписать схему в окно целиком
viewer-diagram-large = Увеличить
viewer-diagram-large-tip = Показать во всё окно
viewer-diagram-save = Сохранить как изображение
viewer-diagram-save-tip = Сохранить схему на этом устройстве как изображение PNG
viewer-diagram-saved = Сохранено: { $file }
viewer-diagram-not-saved = Не удалось сохранить: { $error }
viewer-diagram-no-picture = Не удалось сделать из неё изображение
viewer-diagram-no-dialog = Не удалось открыть окно сохранения: { $error }
viewer-diagram-not-painted = Не удалось построить схему.
viewer-diagram-too-large = Схема слишком большая, её нельзя построить. Показано как текст.
viewer-diagram-too-long = Построение схемы заняло слишком много времени и было остановлено. Показано как текст.
viewer-diagram-failed = Не удалось построить схему. Показано как текст.
viewer-mermaid-no-kind = Нельзя построить схему: в начале не указан её тип, например flowchart. Показано как текст.
viewer-mermaid-other-kind = Построить можно только блок-схемы и диаграммы последовательности. Эта схема ({ $kind }) показана как текст.
viewer-mermaid-not-yet = Нельзя построить схему: в ней есть синтаксис, который пока не поддерживается. Показано как текст.
viewer-mermaid-broken = Ошибка синтаксиса Mermaid. Показано как текст.
viewer-mermaid-broken-at = Ошибка синтаксиса Mermaid в строке { $line }. Показано как текст.
viewer-mermaid-too-large = Файл слишком большой, поэтому его содержимое не показывается. Схема Mermaid может быть не больше 1 МБ.
viewer-notebook-not-one = Это не Jupyter Notebook: структура файла неверна. Файл показан как текст.
viewer-notebook-not-one-large = Это не Jupyter Notebook: структура файла неверна. Как текст можно показать только файлы до 1 МБ.
viewer-notebook-old = Этот Jupyter Notebook в старом формате (nbformat 3 или раньше), поэтому его нельзя показать по ячейкам. Файл показан как текст.
viewer-notebook-old-large = Этот Jupyter Notebook в старом формате (nbformat 3 или раньше), поэтому его нельзя показать по ячейкам. Как текст можно показать только файлы до 1 МБ.
viewer-notebook-empty = В этом блокноте нет ячеек.
viewer-notebook-more-cells = { $count ->
    [one] Блокнот большой, поэтому не показана ещё { $count } ячейка.
    [few] Блокнот большой, поэтому не показаны ещё { $count } ячейки.
    [many] Блокнот большой, поэтому не показано ещё { $count } ячеек.
   *[other] Блокнот большой, поэтому не показано ещё { $count } ячейки.
}
viewer-notebook-large-cell = Эта ячейка слишком большая, поэтому не показана.
viewer-notebook-more-results = { $count ->
    [one] Результатов слишком много, поэтому не показан ещё { $count } результат.
    [few] Результатов слишком много, поэтому не показаны ещё { $count } результата.
    [many] Результатов слишком много, поэтому не показано ещё { $count } результатов.
   *[other] Результатов слишком много, поэтому не показано ещё { $count } результата.
}
viewer-notebook-more-lines = { $count ->
    [one] Текст слишком длинный, поэтому не показана ещё { $count } строка.
    [few] Текст слишком длинный, поэтому не показаны ещё { $count } строки.
    [many] Текст слишком длинный, поэтому не показано ещё { $count } строк.
   *[other] Текст слишком длинный, поэтому не показано ещё { $count } строки.
}
viewer-notebook-html-cell = Эта ячейка — HTML, поэтому здесь нельзя показать содержимое.
viewer-notebook-html-cell-pictures = Эта ячейка — HTML, поэтому здесь показаны только изображения.
viewer-notebook-html-attachment = Это вложение — HTML, поэтому здесь нельзя показать содержимое.
viewer-notebook-html-attachment-pictures = Это вложение — HTML, поэтому здесь показаны только изображения.
viewer-notebook-html-result = Этот результат — HTML, поэтому здесь нельзя показать содержимое.
viewer-notebook-html-result-pictures = Этот результат — HTML, поэтому здесь показаны только изображения.
viewer-notebook-attachment-not-shown = Это вложение ({ $type }) нельзя показать здесь.
viewer-notebook-result-not-shown = Этот результат ({ $type }) нельзя показать здесь.
viewer-notebook-picture-too-large = Изображение слишком большое, его нельзя показать.
viewer-notebook-picture-not-read = Не удалось показать изображение.
viewer-frames-play = Воспроизвести
viewer-frames-stop = Остановить
viewer-frame-previous = Предыдущий кадр
viewer-frame-next = Следующий кадр

viewer-play = Воспроизвести
viewer-pause = Приостановить
viewer-sound-not-played = Не удаётся воспроизвести звук. { $why }
viewer-sound-broken = Этот звук нельзя воспроизвести. Файл повреждён, или его формат не поддерживается.
viewer-sound-timed-out = За 30 секунд звук не прочитался, поэтому чтение остановлено.
viewer-sound-reader-stopped = Процесс, который читает звук, прервался.
viewer-sound-no-device = Устройство вывода звука не найдено.
viewer-sound-device-busy = Устройство вывода звука занято другим приложением.
viewer-sound-device-failed = Не удалось использовать устройство вывода звука ({ $error }).
viewer-sound-no-library = На этом устройстве нет библиотеки для воспроизведения звука (libasound.so.2).
viewer-archive-facts = Файлов: { $count } · после распаковки { $size }
viewer-archive-cut = Файлов слишком много, поэтому показаны только строки 1–{ $count }.
viewer-archive-empty = В этом архиве нет файлов.
viewer-archive-password = Не открывается: файл защищён паролем.
viewer-archive-unsupported = Не открывается: файл сжат неподдерживаемым способом.
viewer-archive-too-much-memory = Не открывается: понадобилось бы слишком много памяти.
viewer-archive-split = Не открывается: это только часть разделённого архива.
viewer-archive-broken = Не удалось открыть файл. Он не читается как архив и, возможно, повреждён.
viewer-archive-broken-file = Не удалось извлечь файл из архива. Возможно, он повреждён.
viewer-archive-no-file = Не открывается: это ссылка или другой объект без собственного содержимого.
viewer-mail-facts = Вложений: { $count }
viewer-mail-no-subject = (Без темы)
viewer-mail-from = От
viewer-mail-to = Кому
viewer-mail-cc = Cc
viewer-mail-date = Дата
viewer-mail-unnamed = Вложение { $number }{ $extension }
viewer-mail-no-body = В этом письме нет текста.
viewer-mail-only-rtf = Текст письма нельзя показать: его формат (RTF) не поддерживается.
viewer-mail-sealed = Текст письма нельзя показать: он зашифрован или подписан цифровой подписью (S/MIME или PGP).
viewer-mail-cut = Текст длинный, поэтому показан только первый 1 МБ.
viewer-mail-broken = Не удалось открыть файл. Он не читается как письмо и, возможно, повреждён.
viewer-mail-broken-file = Не удалось извлечь файл из письма. Возможно, он повреждён.
viewer-mail-no-contents = Содержимого этого файла нет в письме.
viewer-mail-embedded = Нельзя извлечь: это рисунок или таблица, встроенные в текст.
viewer-image-broken = Не удалось показать изображение. Возможно, оно повреждено.
viewer-image-too-large = Изображение слишком большое, поэтому оно не показано.
viewer-inner-save-timed-out = Сохранение не завершилось за 10 минут, поэтому остановлено.
viewer-inner-save-stopped = Процесс, который извлекает файл, прервался.
viewer-video-press = { $name } (нажмите, чтобы воспроизвести)
viewer-full-screen = Во весь экран
viewer-full-screen-leave = Выйти из полноэкранного режима
viewer-video-broken = Это видео нельзя воспроизвести. Файл повреждён, или его формат не поддерживается.
viewer-video-no-picture = В этом файле нет видео.
viewer-video-codec = Это видео нельзя воспроизвести. Видео { $what } не поддерживается.
viewer-video-codec-in-webm = Это видео нельзя воспроизвести. Видео { $what } в файле webm не поддерживается.
viewer-video-h264-not-here = Это видео нельзя воспроизвести. В этой ОС нельзя воспроизвести видео H.264. Возможно, его откроет другое приложение.
viewer-video-h264-no-media-foundation = Это видео нельзя воспроизвести. В этой Windows нет компонента для воспроизведения видео H.264 (Media Foundation).
viewer-video-h264-refused = Это видео нельзя воспроизвести. macOS не может воспроизвести это видео H.264 ({ $what }).
viewer-video-timed-out = За 30 секунд видео не прочиталось, поэтому чтение остановлено.
viewer-video-reader-stopped = Процесс, который читает видео, прервался.
viewer-video-silent = Не удаётся воспроизвести звук. { $why }
viewer-video-sound-codec = Звука нет. Звук { $what } не поддерживается.
viewer-video-sound-unknown = Звука нет. Звук в этом формате не поддерживается.
viewer-video-sound-aac = Звука нет. Этот вид звука AAC не поддерживается.
viewer-video-sound-aac-channels = Звука нет. Звук AAC с 3 и более каналами не поддерживается.
viewer-video-sound-not-aac = Звука нет. Поддерживается только звук AAC.
viewer-video-sound-opus = Звука нет. Этот звук Opus не поддерживается.
viewer-video-sound-opus-channels = Звука нет. Звук Opus с 3 и более каналами не поддерживается.
viewer-video-sound-vorbis = Звука нет. Этот звук Vorbis не поддерживается.
viewer-video-sound-in-webm = Звука нет. Поддерживается только звук Opus и Vorbis.
viewer-part-whole = Сервер Gasho не разрешил читать файл с середины
viewer-part-changed = Файл изменился во время чтения
viewer-pdf-broken = Не удалось открыть файл. Он не читается как PDF и, возможно, повреждён.
viewer-pdf-locked = Не открывается: файл защищён паролем.
viewer-pdf-unknown-lock = Этот PDF не открывается: его способ шифрования не поддерживается.
viewer-page-not-shown = Эту страницу нельзя показать. { $why }
viewer-page-not-shown-zoomed = Эту страницу нельзя показать в этом масштабе. { $why }
viewer-page-timed-out = Страница не нарисовалась за 30 секунд, поэтому рисование остановлено.
viewer-page-stopped = Процесс, который рисует страницу, прервался.
viewer-page-drawing = Страница рисуется…
viewer-page-not-shown-short = Не нарисовать
viewer-page-drawing-short = Рисуется…
viewer-word-broken = Не удалось открыть файл. Он не читается как файл Word и, возможно, повреждён или имеет другой формат.
viewer-word-no-text = Не удалось открыть файл. Из него не удаётся прочитать текст. Возможно, он повреждён или содержит только изображения.
viewer-word-95 = Не удалось открыть файл. Текст файлов, созданных в Word 95 на японском и некоторых других языках, прочитать нельзя.
viewer-word-doc-note = Файл в старом формате Word, поэтому показаны только текст и таблицы. Оригинал выглядит иначе.
viewer-powerpoint-broken = Не удалось открыть файл. Он не читается как файл PowerPoint и, возможно, повреждён или имеет другой формат.
viewer-powerpoint-empty = В файле нет ни одного слайда.
viewer-powerpoint-ppt-note = Файл в старом формате PowerPoint, поэтому показан только текст слайдов. Оригинал выглядит иначе.
viewer-chart-not-shown = Не удаётся показать эту диаграмму.
viewer-chart-title = Название диаграммы
viewer-chart-axis-title = Название оси
viewer-chart-series = Ряд { $number }
viewer-chart-hundreds = Сотни
viewer-chart-thousands = Тысячи
viewer-chart-ten-thousands = Десятки тысяч
viewer-chart-hundred-thousands = Сотни тысяч
viewer-chart-millions = Миллионы
viewer-chart-ten-millions = Десятки миллионов
viewer-chart-hundred-millions = Сотни миллионов
viewer-chart-billions = Миллиарды
viewer-chart-trillions = Триллионы
viewer-zoom = Масштаб
viewer-zoom-in = Увеличить
viewer-zoom-out = Уменьшить
viewer-zoom-width = По ширине
viewer-zoom-width-tip = Подогнать ширину страниц под рамку
viewer-zoom-whole = Весь слайд
viewer-zoom-whole-tip = Подогнать весь слайд под рамку
viewer-slide-previous = Предыдущий слайд
viewer-slide-next = Следующий слайд
viewer-excel-locked = Не открывается: файл защищён, например паролем.
viewer-excel-broken = Не удалось открыть файл. Он повреждён, или это не файл Excel.
viewer-excel-too-wide = Нельзя показать: ячейки занимают слишком большой диапазон. Нажмите «Открыть в другом приложении», чтобы открыть файл в Excel или похожем приложении.
viewer-sheet-empty = На этом листе нет ячеек для показа.
viewer-sheet-not-read = Не удалось прочитать этот лист. Нажмите «Открыть в другом приложении», чтобы посмотреть его.
viewer-sheet-timed-out = За 30 секунд этот лист не прочитался, поэтому чтение остановлено. Нажмите «Открыть в другом приложении», чтобы посмотреть его.
viewer-table-cut = Таблица большая, поэтому показаны только строки 1–{ $count }.
viewer-table-cut-in-row = Таблица большая, поэтому показаны только строки 1–{ $count }, последняя — частично.
viewer-table-cell = Строка { $row } · { $column }

viewer-database-not-sqlite = Не удалось открыть файл. Он зашифрован или не является базой данных SQLite.
viewer-database-broken = Не удалось открыть файл. Он повреждён, поэтому его нельзя прочитать.
viewer-database-no-tables = В этой базе данных нет таблиц.
viewer-database-table-unread = Не удалось прочитать строки этой таблицы.
viewer-database-wal = Эта база данных в режиме WAL. Только что записанные строки могут пока не отображаться.
viewer-database-rows = { $count ->
    [one] { $count } строка
    [few] { $count } строки
    [many] { $count } строк
   *[other] { $count } строки
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ строка
    [few] { $count }+ строки
    [many] { $count }+ строк
   *[other] { $count }+ строки
}
viewer-database-rows-cut = Некоторые строки не показаны, так как содержат большие значения.
viewer-database-rows-unread = Некоторые строки не удалось прочитать.
viewer-database-cell-unread = Не читается
viewer-database-cell-text = Текст, { $size }
viewer-database-cell-binary = Двоичные данные, { $size }
