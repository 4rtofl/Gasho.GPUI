# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count ->
    [one] { $count } виклик інструмента
    [few] { $count } виклики інструментів
    [many] { $count } викликів інструментів
   *[other] { $count } викликів інструментів
}
conversation-tool-input = Вхідні дані
conversation-tool-result = { $count ->
    [one] Результат ({ $count } символ)
    [few] Результат ({ $count } символи)
    [many] Результат ({ $count } символів)
   *[other] Результат ({ $count } символів)
}
conversation-tool-error = { $count ->
    [one] Помилка ({ $count } символ)
    [few] Помилка ({ $count } символи)
    [many] Помилка ({ $count } символів)
   *[other] Помилка ({ $count } символів)
}
conversation-tool-result-label = Результат
conversation-tool-no-result = (Ще немає)
conversation-tool-no-output = (Без виводу)
conversation-tool-failed = Помилка
conversation-tools-failed = { $count ->
    [one] { $count } помилка
    [few] { $count } помилки
    [many] { $count } помилок
   *[other] { $count } помилок
}
conversation-subagent = Субагент
conversation-copy = Копіювати
conversation-copied = Скопійовано

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Робочий сервер «{ $server }» офлайн. Решта завантажиться, коли він підключиться.
conversation-not-loaded = Не вдалося завантажити розмову: { $error }
conversation-empty = Повідомлень ще немає
conversation-loading-older = Завантаження попередніх повідомлень…

## Lines of the conversation

conversation-unreadable = Не вдається показати цей рядок
conversation-interrupted = Перервано
conversation-summarized = Розмову підсумовано
conversation-link-disabled = Посилання вимкнено з міркувань безпеки

## What the person sent

conversation-sent = Надіслані вами повідомлення
conversation-image = Зображення
conversation-pending-command = У черзі (буде виконано, коли робота завершиться)
conversation-pending-running = Виконується…
conversation-pending-message = У черзі (буде надіслано, коли робота завершиться)
conversation-pending-step = У черзі (надійде після поточного кроку)

## Files and images

conversation-press-to-show = { $name } (клацніть, щоб переглянути)
conversation-press-to-save = { $name } (клацніть, щоб зберегти)
conversation-press-to-enlarge = { $name } (клацніть, щоб збільшити)
conversation-files-offline = Робочий сервер офлайн, тож файли не можна зберегти.
conversation-media-offline = Робочий сервер офлайн, тож зображення й відео не можна показати.
conversation-media-files-offline = Робочий сервер офлайн, тож не можна показати зображення й відео та зберегти файли.
conversation-files-not-sent = Не вдалося надіслати: { $error }
conversation-no-reason = (причину не записано)
conversation-image-named = Зображення: { $name }
conversation-image-unsupported = { $name }: цей формат не можна показати ({ $type })
conversation-image-missing = { $name }: не вдається показати (можливо, файл видалено чи переміщено)
conversation-type-unknown = невідомий тип

## An image over the whole window

conversation-viewer-previous = Попереднє (←)
conversation-viewer-next = Наступне (→)
conversation-viewer-unsupported = Цей формат не можна показати ({ $type })
conversation-viewer-missing = Не вдається показати (можливо, файл видалено чи переміщено)
conversation-viewer-unreadable = Не вдалося прочитати зображення. Можливо, файлу вже немає або робочий сервер не підключено.
conversation-viewer-scale = Масштаб
conversation-viewer-fit = Вмістити
conversation-viewer-fit-tip = Показати все зображення повністю
conversation-subtasks = Доручена робота
conversation-subtask-open = Відкрити
conversation-subtask-stop = Зупинити
conversation-subtask-stopping = Зупинення…
conversation-subtask-stop-tip = Перериває цю роботу. Розмова збережеться, її можна буде відкрити пізніше
conversation-subtask-not-stopped = Не вдалося зупинити
conversation-subtask-full = Відкрити на весь екран
conversation-subtasks-given = Доручено завдань: { $count }
conversation-subtask-working = У роботі
conversation-subtask-done = Готово
conversation-subtask-stopped = Зупинено
conversation-subtask-unfinished = Не завершено
conversation-subtask-not-started = Не вдалося запустити: { $error }
conversation-subtasks-used = Агенти, що отримали завдання
conversation-subtasks-more = Ще { $count }
