# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count ->
    [one] { $count } вызов инструмента
    [few] { $count } вызова инструмента
    [many] { $count } вызовов инструмента
   *[other] { $count } вызовов инструмента
}
conversation-tool-input = Входные данные
conversation-tool-result = { $count ->
    [one] Результат ({ $count } символ)
    [few] Результат ({ $count } символа)
    [many] Результат ({ $count } символов)
   *[other] Результат ({ $count } символов)
}
conversation-tool-error = { $count ->
    [one] Ошибка ({ $count } символ)
    [few] Ошибка ({ $count } символа)
    [many] Ошибка ({ $count } символов)
   *[other] Ошибка ({ $count } символов)
}
conversation-tool-result-label = Результат
conversation-tool-no-result = (Пока нет)
conversation-tool-no-output = (Нет вывода)
conversation-tool-failed = Ошибка
conversation-tools-failed = { $count ->
    [one] { $count } ошибка
    [few] { $count } ошибки
    [many] { $count } ошибок
   *[other] { $count } ошибок
}
conversation-subagent = Субагент
conversation-copy = Копировать
conversation-copied = Скопировано

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Рабочий сервер «{ $server }» не в сети. Остальное загрузится, когда он подключится.
conversation-not-loaded = Не удалось загрузить беседу: { $error }
conversation-empty = Сообщений пока нет
conversation-loading-older = Загрузка предыдущих сообщений…

## Lines of the conversation

conversation-unreadable = Не удаётся показать эту строку
conversation-interrupted = Прервано
conversation-summarized = Беседа сжата до краткого изложения
conversation-link-disabled = Ссылка отключена из соображений безопасности

## What the person sent

conversation-sent = Отправленные вами сообщения
conversation-image = Изображение
conversation-pending-command = Ожидает выполнения (после завершения работы)
conversation-pending-running = Выполняется…
conversation-pending-message = Ожидает отправки (после завершения работы)
conversation-pending-step = Ожидает отправки (после текущего шага)

## Files and images

conversation-press-to-show = { $name } (нажмите, чтобы посмотреть)
conversation-press-to-save = { $name } (нажмите, чтобы сохранить)
conversation-press-to-enlarge = { $name } (нажмите, чтобы увеличить)
conversation-files-offline = Рабочий сервер не в сети, поэтому сохранить файлы нельзя.
conversation-media-offline = Рабочий сервер не в сети, поэтому показать изображения и видео нельзя.
conversation-media-files-offline = Рабочий сервер не в сети, поэтому нельзя ни показать изображения и видео, ни сохранить файлы.
conversation-files-not-sent = Не удалось отправить: { $error }
conversation-no-reason = (причина не записана)
conversation-image-named = Изображение: { $name }
conversation-image-unsupported = { $name }: этот формат нельзя показать ({ $type })
conversation-image-missing = { $name }: нельзя показать (возможно, файл удалён или перемещён)
conversation-type-unknown = неизвестный тип

## An image over the whole window

conversation-viewer-previous = Предыдущее (←)
conversation-viewer-next = Следующее (→)
conversation-viewer-unsupported = Этот формат нельзя показать ({ $type })
conversation-viewer-missing = Нельзя показать (возможно, файл удалён или перемещён)
conversation-viewer-unreadable = Не удалось прочитать изображение. Возможно, файла больше нет или рабочий сервер не подключён.
conversation-viewer-scale = Масштаб
conversation-viewer-fit = Целиком
conversation-viewer-fit-tip = Вписать изображение в окно целиком
conversation-subtasks = Порученная работа
conversation-subtask-open = Открыть
conversation-subtask-stop = Остановить
conversation-subtask-stopping = Остановка…
conversation-subtask-stop-tip = Прерывает эту работу. Беседа сохранится, её можно будет открыть позже
conversation-subtask-not-stopped = Не удалось остановить
conversation-subtask-full = Открыть на весь экран
conversation-subtasks-given = Поручено задач: { $count }
conversation-subtask-working = Работает
conversation-subtask-done = Готово
conversation-subtask-stopped = Остановлено
conversation-subtask-unfinished = Не завершено
conversation-subtask-not-started = Не удалось запустить: { $error }
conversation-subtasks-used = Агенты, получившие задачи
conversation-subtasks-more = Ещё { $count }
