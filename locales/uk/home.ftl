# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Головна
home-server-count = { $count ->
    [one] { $count } робочий сервер
    [few] { $count } робочі сервери
    [many] { $count } робочих серверів
   *[other] { $count } робочих серверів
}
home-session-count = { $count ->
    [one] { $count } сеанс
    [few] { $count } сеанси
    [many] { $count } сеансів
   *[other] { $count } сеансів
}
home-new-session = Новий сеанс
home-reset-order = Скинути розташування
home-reset-order-tip = Повертає плиткам початковий порядок
home-order-not-saved = Не вдалося зберегти порядок плиток. { $error }
home-tile-move = Перетягніть, щоб перемістити (можна й клавішами зі стрілками)

## The numbers at the top

home-busy = У роботі
home-waiting = Чекають на вас
home-idle = Вільні
home-sent = Надіслано промптів
home-tokens = Токени
home-names-more = { $names } і ще { $count }
home-names-none = Немає
home-last-day = За 24 години
home-last-day-both = За 24 години (Claude Code і Codex)
home-last-day-subagents = За 24 години (із субагентами)
home-day-before = Порівняно з попередніми 24 годинами
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Сеанси
home-sessions-none = Сеансів, запущених із Gasho, ще немає.
home-sessions-loading = Очікування списку…
home-start-session = Запустити сеанс
home-show-less = Показати менше
home-show-all = Показати всі ({ $count })
home-queued = У черзі: { $count }
home-session-tokens = Токени: { $total }
home-session-tokens-with = Токени, використані цим сеансом досі (із субагентами)
home-session-tokens-without = Токени, використані цим сеансом досі (без субагентів)
home-cost = ${ $cost }
home-needs-permission = Запит дозволу
home-needs-answer = Чекає на відповідь
home-waits-for-answer = Чекає, доки ви відповісте на запитання
home-waits-for-plan = Чекає, доки ви схвалите план
home-waits = Чекає на вас

## The notifications

home-notifications = Сповіщення
home-notifications-count = { " " }({ $count })
home-notifications-spread = Розгорнути
home-notifications-stack = Згорнути
home-notifications-read = Прочитати всі
home-notifications-none = Нових сповіщень немає

## The tokens

home-breakdown = Розподіл токенів (за 24 години)
home-breakdown-none = За останні 24 години токени не використовувалися.
home-tokens-input = Вхідні
home-tokens-output = Вихідні
home-tokens-cache-write = Запис у кеш
home-tokens-cache-read = Читання з кешу
home-tokens-cache-read-note = Читання з кешу — це вся попередня розмова, яку щоразу зчитують наново.
home-heatmap = Теплова карта токенів
home-heatmap-loading = Завантаження…
home-heatmap-none = Токени ще не використовувалися. Коли їх використає сеанс, запущений із Gasho, тут з’явиться кількість за кожен день.
home-heatmap-outdated = Жоден gasho-daemon не надсилає кількість токенів за днями. Оновіть gasho-daemon, щоб бачити її тут.
home-heatmap-note = Дні — за японським часом. Субагентів ураховано.
home-heatmap-note-both = Дні — за японським часом. Субагентів ураховано для Claude Code, але не для Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = токенів
home-heatmap-less = Менше
home-heatmap-more = Більше
home-heatmap-best = Найбільше: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } за останній рік
home-heatmap-months = { $count ->
    [one] { $total } { $unit } за останній { $count } місяць
    [few] { $total } { $unit } за останні { $count } місяці
    [many] { $total } { $unit } за останні { $count } місяців
   *[other] { $total } { $unit } за останні { $count } місяців
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } за останній { $count } тиждень
    [few] { $total } { $unit } за останні { $count } тижні
    [many] { $total } { $unit } за останні { $count } тижнів
   *[other] { $total } { $unit } за останні { $count } тижнів
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] Надіслано { $count } файл
    [few] Надіслано { $count } файли
    [many] Надіслано { $count } файлів
   *[other] Надіслано { $count } файлів
}
home-did-send-prompt = Надіслано промпт
home-did-what = { $did }: { $what }
home-did-allow = Дозволено
home-did-allow-always = Дозволено надалі
home-did-deny = Відхилено
home-did-answer = Дано відповідь на запитання
home-did-approve = Схвалено план
home-did-revise = Надіслано побажання до плану
home-did-answer-permission = Дано відповідь на запит дозволу
home-did-stop-at-question = Зупинено без відповіді на запитання
home-did-stop-at-plan = Зупинено без схвалення плану
home-did-screen = Дія на екрані
home-did-screen-times = { $count ->
    [one] { $count } дія на екрані
    [few] { $count } дії на екрані
    [many] { $count } дій на екрані
   *[other] { $count } дій на екрані
}
home-did-screen-times-on = { $count ->
    [one] { $count } дія на екрані · { $device }
    [few] { $count } дії на екрані · { $device }
    [many] { $count } дій на екрані · { $device }
   *[other] { $count } дій на екрані · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } дія на екрані · { $device } та інші
    [few] { $count } дії на екрані · { $device } та інші
    [many] { $count } дій на екрані · { $device } та інші
   *[other] { $count } дій на екрані · { $device } та інші
}
home-did-enable-plugin = Увімкнено плагін
home-did-disable-plugin = Вимкнено плагін
home-did-move-plugin = Змінено робочі сервери плагіна
home-did-set-plugin = Змінено налаштування плагіна
home-did-add-plugin = Додано плагін
home-did-update-plugin = Оновлено плагін
home-did-remove-plugin = Вилучено плагін
home-did-update-daemon = Оновлено gasho-daemon
home-did-open-terminal = Відкрито термінал
home-did-close-terminal = Закрито термінал
home-did-end-terminal = Завершено роботу термінала
home-did-create-folder = Створено папку
home-did-start = Запущено
home-did-trust-and-start = Довірено й запущено
home-did-clone = Клоновано
home-did-add-repo = Додано репозиторій
home-did-remove-repo = Вилучено репозиторій
home-did-create-file = Створено файл
home-did-save-file = Збережено файл
home-did-interrupt = Зупинено роботу
home-did-stop-task = Зупинено фонове завдання
home-did-stop-tasks = Зупинено всі фонові завдання
home-did-rename = Перейменовано
home-did-rename-unnamed = Перейменовано сеанс
home-did-fork = Створено форк
home-did-fork-unnamed = Створено форк сеансу
home-did-delete = Видалено
home-did-delete-unnamed = Видалено сеанс
home-did-pin = Закріплено вкладку
home-did-unpin = Відкріплено вкладку
home-did-end-outside = Завершено розмову поза Gasho
home-did-delete-worktree = Видалено worktree
home-did-delete-worktree-force = Видалено worktree (зміни відкинуто)
home-operations = Останні дії
home-operations-none = Дій ще немає.
home-operation-of-plugin = Плагін
home-operation-of-ended = Завершений сеанс

## The working servers

home-machines = Робочі сервери
home-machines-none = Немає зареєстрованих робочих серверів.
home-machine-sessions = { $count ->
    [one] { $count } сеанс
    [few] { $count } сеанси
    [many] { $count } сеансів
   *[other] { $count } сеансів
}
home-machine-can-update = { $facts } (є оновлення)
home-machine-offline = Офлайн · Останнє підключення: { $when }

## The memory

home-memory = Пам’ять
home-memory-caution = Увага
home-memory-warning = Попередження
home-memory-unsupported = Не підтримується
