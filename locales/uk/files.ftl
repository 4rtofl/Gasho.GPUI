# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Файли
files-new = Новий файл
files-new-tip = Створити новий файл у цій папці
files-edit = Редагувати
files-edit-tip = Редагувати цей файл
files-edit-read-only = У цей файл не можна записувати (лише для читання)
files-stop-editing = Скасувати
files-save-tip = Зберегти (Ctrl+S, ⌘S)

## A new file

files-new-name = Назва нового файлу (його буде створено в цій папці)
files-create = Створити
files-creating = Створення…
files-not-created = Не вдалося створити файл.
files-name-missing = Введіть назву файлу.
files-name-spaces = Назва файлу не може починатися чи закінчуватися пробілом.
files-name-not-allowed = Цю назву не можна використати.
files-name-slash = Назва не може містити /. Щоб створити файл в іншій папці, спершу відкрийте її.
files-name-control = Назва файлу не може містити розривів рядка чи символів керування.
files-name-long = Назва файлу задовга.

## The files of a folder

files-empty-folder = Ця папка порожня.
files-truncated = Показано перші { $count } за назвою.
files-read-at = Завантажено: { $time }
files-outside = Поза папкою
files-outside-tip = Не можна відкрити посилання, яке веде за межі папки сеансу.
files-broken-link = Недійсне посилання
files-cannot-open = Не відкривається
files-unsaved = Не збережено

## A file

files-changed = Оновлено { $time }
files-lines = { $count ->
    [one] { $count } рядок
    [few] { $count } рядки
    [many] { $count } рядків
   *[other] { $count } рядків
}
files-crlf = У цьому файлі розриви рядків — CRLF. Після збереження вони лишаться CRLF.
files-read-only = Лише для читання
files-unsaved-changes = Є незбережені зміни
files-saved = Збережено ({ $time })
files-view = Перегляд
files-source = Текст
files-wrap = Переносити
files-wrap-tip = Переносити довгі рядки
files-too-large = Файл завеликий, щоб його показати ({ $size }). Текст може мати до 1 МБ, зображення — до 5 МБ.
files-not-text = Це не текстовий файл (він двійковий або його кодування не UTF-8), тож його не показано.
files-empty-file = Цей файл порожній.
files-encoding-auto = Автоматично
files-view-only = Лише перегляд
files-view-only-tip = Змінювати й зберігати можна лише файли, які правильно читаються як UTF-8
files-crlf-view-only = У цьому файлі закінчення рядків CRLF.
files-loading = Завантаження…
files-line-too-long = Один із рядків задовгий, тож текст не показано. Якщо кодування неправильне, виберіть інше в полі вище.
files-not-text-in-encoding = Файл не читається як текст, тож його не показано. Спробуйте вибрати інше кодування в полі вище.

## Saving a file

files-not-saved = Не вдалося зберегти файл.
files-conflict = Цей файл змінився після початку редагування (можливо, його змінив Claude). Якщо перезаписати файл, ті зміни буде втрачено.
files-conflict-refused = Файл не збережено. Він змінився після початку редагування (можливо, його змінив Claude). Якщо перезаписати файл, ті зміни буде втрачено.
files-overwrite = Перезаписати
files-discard-and-reload = Відкинути правки й перезавантажити
files-discard-and-reload-question = Відкинути ваші правки й завантажити файл у його поточному стані?
files-discard-question = Відкинути незбережені зміни й припинити редагування?
files-leave-title = Покинути сайт?
files-leave-detail = Внесені зміни можуть не зберегтися.
files-leave = Покинути
files-view-not-kept = Не вдалося зберегти спосіб показу файлів. { $error }

## A picture

files-image-loading = Завантаження зображення…
files-image-format = Зображення цього формату не можна показати ({ $type }).
files-image-unreadable = Не вдалося прочитати дані зображення.
files-image-not-decoded = Не вдалося декодувати зображення. { $error }
files-image-not-read = Не вдалося прочитати файл як зображення, тож його не показано.
files-image-too-large = Зображення завелике, щоб його показати ({ $size }). Зображення може мати до 5 МБ.
files-image-previous = Попереднє зображення (←)
files-image-next = Наступне зображення (→)
files-image-scale = Масштаб
files-image-fit = Вмістити
files-image-fit-tip = Повернути розмір, за якого видно все зображення

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Назад до сеансу
files-panel-width-not-kept = Не вдалося зберегти ширину панелі. { $error }
files-session-not-found = Сеанс не знайдено. Він завершився, або gasho-daemon на { $name } не підключено.
files-session-not-found-unnamed = Сеанс не знайдено. Він завершився, або gasho-daemon на цьому робочому сервері не підключено.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Термінал
files-terminal-end = Завершити оболонку
files-terminal-opening = Відкриття…
files-terminal-reopen = Відкрити знову
files-terminal-reconnecting = Відновлення з’єднання із сервером Gasho…
files-terminal-exited = Роботу оболонки завершено.
files-terminal-exited-code = Роботу оболонки завершено (код виходу { $code }).
files-terminal-exited-error = Роботу термінала завершено: { $error }
files-terminal-not-opened = Не вдалося відкрити термінал.
files-terminal-hub-old = Цей gasho-hub не підтримує терміналів. Оновіть gasho-hub.
files-terminal-not-permitted = { $plugin } не має дозволу відкривати термінал (permissions у gasho-plugin.json).
files-terminal-server-unknown = Цей робочий сервер невідомий.
files-terminal-daemon-old = gasho-daemon на цьому робочому сервері застарів і не може відкрити термінал. Оновіть gasho-daemon.
files-terminal-no-session = Цього сеансу немає на робочому сервері.
