# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Файлы
files-new = Новый файл
files-new-tip = Создать новый файл в этой папке
files-edit = Изменить
files-edit-tip = Изменить этот файл
files-edit-read-only = В этот файл нельзя записывать (только чтение)
files-stop-editing = Отмена
files-save-tip = Сохранить (Ctrl+S, ⌘S)

## A new file

files-new-name = Имя нового файла (будет создан в этой папке)
files-create = Создать
files-creating = Создание…
files-not-created = Не удалось создать файл.
files-name-missing = Введите имя файла.
files-name-spaces = Имя файла не может начинаться или заканчиваться пробелом.
files-name-not-allowed = Это имя использовать нельзя.
files-name-slash = В имени нельзя использовать /. Чтобы создать файл в другой папке, сначала откройте её.
files-name-control = В имени файла нельзя использовать переносы строк и управляющие символы.
files-name-long = Слишком длинное имя файла.

## The files of a folder

files-empty-folder = Эта папка пуста.
files-truncated = Показаны первые объекты по имени: { $count }.
files-read-at = Загружено в { $time }
files-outside = Вне папки
files-outside-tip = Ссылки за пределы папки сеанса открыть нельзя.
files-broken-link = Битая ссылка
files-cannot-open = Нельзя открыть
files-unsaved = Не сохранён

## A file

files-changed = Обновлено { $time }
files-lines = { $count ->
    [one] { $count } строка
    [few] { $count } строки
    [many] { $count } строк
   *[other] { $count } строк
}
files-crlf = Переносы строк в этом файле — CRLF. При сохранении они останутся CRLF.
files-read-only = Только чтение
files-unsaved-changes = Есть несохранённые изменения
files-saved = Сохранено ({ $time })
files-view = Просмотр
files-source = Текст
files-wrap = Перенос
files-wrap-tip = Переносить длинные строки
files-too-large = Файл слишком большой для показа ({ $size }). Максимум для текста — 1 МБ, для изображений — 5 МБ.
files-not-text = Это не текстовый файл (двоичный или не в кодировке UTF-8), поэтому он не показан.
files-empty-file = Этот файл пуст.
files-encoding-auto = Автоматически
files-view-only = Только просмотр
files-view-only-tip = Изменять и сохранять можно только файлы, которые правильно читаются как UTF-8
files-crlf-view-only = В этом файле окончания строк CRLF.
files-loading = Загрузка…
files-line-too-long = Одна из строк слишком длинная, поэтому текст не показан. Если кодировка неверная, выберите другую в поле выше.
files-not-text-in-encoding = Файл не читается как текст, поэтому не показан. Попробуйте выбрать другую кодировку в поле выше.

## Saving a file

files-not-saved = Не удалось сохранить файл.
files-conflict = Этот файл изменился после того, как вы начали его редактировать (возможно, его изменил Claude). Если перезаписать его, те изменения пропадут.
files-conflict-refused = Файл не сохранён. Он изменился после того, как вы начали его редактировать (возможно, его изменил Claude). Если перезаписать его, те изменения пропадут.
files-overwrite = Перезаписать
files-discard-and-reload = Отбросить правки и перезагрузить
files-discard-and-reload-question = Отбросить правки и загрузить файл в текущем виде?
files-discard-question = Отбросить несохранённые изменения и закончить редактирование?
files-leave-title = Покинуть сайт?
files-leave-detail = Возможно, внесённые изменения не сохранятся.
files-leave = Покинуть
files-view-not-kept = Не удалось сохранить способ показа файлов. { $error }

## A picture

files-image-loading = Загрузка изображения…
files-image-format = Изображения этого формата нельзя показать ({ $type }).
files-image-unreadable = Не удалось прочитать данные изображения.
files-image-not-decoded = Не удалось декодировать изображение. { $error }
files-image-not-read = Не удалось прочитать файл как изображение, поэтому он не показан.
files-image-too-large = Изображение слишком большое для показа ({ $size }). Максимум — 5 МБ.
files-image-previous = Предыдущее изображение (←)
files-image-next = Следующее изображение (→)
files-image-scale = Масштаб
files-image-fit = Целиком
files-image-fit-tip = Вписать изображение в окно целиком

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Вернуться к сеансу
files-panel-width-not-kept = Не удалось сохранить ширину панели. { $error }
files-session-not-found = Этот сеанс не найден. Он завершён, или gasho-daemon на { $name } не подключён.
files-session-not-found-unnamed = Этот сеанс не найден. Он завершён, или gasho-daemon на этом рабочем сервере не подключён.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Терминал
files-terminal-end = Завершить оболочку
files-terminal-opening = Открытие…
files-terminal-reopen = Открыть снова
files-terminal-reconnecting = Переподключение к серверу Gasho…
files-terminal-exited = Оболочка завершилась.
files-terminal-exited-code = Оболочка завершилась (код выхода { $code }).
files-terminal-exited-error = Терминал завершился: { $error }
files-terminal-not-opened = Не удалось открыть терминал.
files-terminal-hub-old = Этот gasho-hub не поддерживает терминалы. Обновите gasho-hub.
files-terminal-not-permitted = У { $plugin } нет разрешения открывать терминал (permissions в gasho-plugin.json).
files-terminal-server-unknown = Этот рабочий сервер неизвестен.
files-terminal-daemon-old = gasho-daemon на этом рабочем сервере слишком старый и не может открыть терминал. Обновите gasho-daemon.
files-terminal-no-session = Этого сеанса нет на рабочем сервере.
