# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Главная
home-server-count = { $count ->
    [one] { $count } рабочий сервер
    [few] { $count } рабочих сервера
    [many] { $count } рабочих серверов
   *[other] { $count } рабочих серверов
}
home-session-count = { $count ->
    [one] { $count } сеанс
    [few] { $count } сеанса
    [many] { $count } сеансов
   *[other] { $count } сеансов
}
home-new-session = Новый сеанс
home-reset-order = Сбросить порядок
home-reset-order-tip = Возвращает плитки в исходный порядок
home-order-not-saved = Не удалось сохранить порядок плиток. { $error }
home-tile-move = Перетащите, чтобы переместить (можно и стрелками)

## The numbers at the top

home-busy = Работают
home-waiting = Ждут вас
home-idle = Свободны
home-sent = Отправлено промптов
home-tokens = Токены
home-names-more = { $names } и ещё { $count }
home-names-none = Нет
home-last-day = За последние 24 часа
home-last-day-both = За 24 часа (Claude Code и Codex)
home-last-day-subagents = За 24 часа (с субагентами)
home-day-before = По сравнению с предыдущими 24 часами
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Сеансы
home-sessions-none = Из Gasho ещё не запущено ни одного сеанса.
home-sessions-loading = Ожидание списка…
home-start-session = Запустить сеанс
home-show-less = Показать меньше
home-show-all = Показать все ({ $count })
home-queued = В очереди: { $count }
home-session-tokens = Токены: { $total }
home-session-tokens-with = Токены, израсходованные в этом сеансе (вместе с субагентами)
home-session-tokens-without = Токены, израсходованные в этом сеансе (без субагентов)
home-cost = ${ $cost }
home-needs-permission = Запрос разрешения
home-needs-answer = Ждёт ответа
home-waits-for-answer = Ждёт вашего ответа на вопрос
home-waits-for-plan = Ждёт одобрения плана
home-waits = Ждёт вас

## The notifications

home-notifications = Уведомления
home-notifications-count = { " " }({ $count })
home-notifications-spread = Показать
home-notifications-stack = Свернуть
home-notifications-read = Прочитать все
home-notifications-none = Новых уведомлений нет

## The tokens

home-breakdown = Токены по видам (последние 24 часа)
home-breakdown-none = За последние 24 часа токены не расходовались.
home-tokens-input = Ввод
home-tokens-output = Вывод
home-tokens-cache-write = Запись в кэш
home-tokens-cache-read = Чтение из кэша
home-tokens-cache-read-note = Чтение из кэша — это прежняя часть беседы, которая каждый раз читается заново.
home-heatmap = Тепловая карта токенов
home-heatmap-loading = Загрузка…
home-heatmap-none = Токены ещё не расходовались. Когда их израсходует сеанс, запущенный из Gasho, здесь появится расход по дням.
home-heatmap-outdated = Ни один gasho-daemon не передаёт расход токенов по дням. Обновите gasho-daemon, чтобы увидеть его здесь.
home-heatmap-note = Дни считаются по японскому времени. Субагенты учтены.
home-heatmap-note-both = Дни считаются по японскому времени. Для Claude Code субагенты учтены, для Codex — нет.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = токенов
home-heatmap-less = Меньше
home-heatmap-more = Больше
home-heatmap-best = Максимум: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } за последний год
home-heatmap-months = { $count ->
    [one] { $total } { $unit } за последний { $count } месяц
    [few] { $total } { $unit } за последние { $count } месяца
    [many] { $total } { $unit } за последние { $count } месяцев
   *[other] { $total } { $unit } за последние { $count } месяцев
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } за последнюю { $count } неделю
    [few] { $total } { $unit } за последние { $count } недели
    [many] { $total } { $unit } за последние { $count } недель
   *[other] { $total } { $unit } за последние { $count } недель
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] Отправлен { $count } файл
    [few] Отправлено { $count } файла
    [many] Отправлено { $count } файлов
   *[other] Отправлено { $count } файлов
}
home-did-send-prompt = Отправлен промпт
home-did-what = { $did }: { $what }
home-did-allow = Разрешено
home-did-allow-always = Разрешено навсегда
home-did-deny = Отклонено
home-did-answer = Дан ответ на вопрос
home-did-approve = Одобрен план
home-did-revise = Запрошены изменения плана
home-did-answer-permission = Дан ответ на запрос разрешения
home-did-stop-at-question = Остановлено без ответа на вопрос
home-did-stop-at-plan = Остановлено без одобрения плана
home-did-screen = Действие на экране
home-did-screen-times = { $count ->
    [one] { $count } действие на экране
    [few] { $count } действия на экране
    [many] { $count } действий на экране
   *[other] { $count } действий на экране
}
home-did-screen-times-on = { $count ->
    [one] { $count } действие на экране · { $device }
    [few] { $count } действия на экране · { $device }
    [many] { $count } действий на экране · { $device }
   *[other] { $count } действий на экране · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } действие на экране · { $device } и другие
    [few] { $count } действия на экране · { $device } и другие
    [many] { $count } действий на экране · { $device } и другие
   *[other] { $count } действий на экране · { $device } и другие
}
home-did-enable-plugin = Включён плагин
home-did-disable-plugin = Отключён плагин
home-did-move-plugin = Изменены рабочие серверы плагина
home-did-set-plugin = Изменена настройка плагина
home-did-add-plugin = Добавлен плагин
home-did-update-plugin = Обновлён плагин
home-did-remove-plugin = Удалён плагин
home-did-update-daemon = Обновлён gasho-daemon
home-did-open-terminal = Открыт терминал
home-did-close-terminal = Закрыт терминал
home-did-end-terminal = Завершён терминал
home-did-create-folder = Создана папка
home-did-start = Запущено
home-did-trust-and-start = Запущено с доверием к папке
home-did-clone = Клонировано
home-did-add-repo = Добавлен репозиторий
home-did-remove-repo = Убран репозиторий
home-did-create-file = Создан файл
home-did-save-file = Сохранён файл
home-did-interrupt = Работа остановлена
home-did-stop-task = Остановлена фоновая задача
home-did-stop-tasks = Остановлены все фоновые задачи
home-did-rename = Переименовано
home-did-rename-unnamed = Переименован сеанс
home-did-fork = Создан форк
home-did-fork-unnamed = Создан форк сеанса
home-did-delete = Удалено
home-did-delete-unnamed = Удалён сеанс
home-did-pin = Закреплена вкладка
home-did-unpin = Откреплена вкладка
home-did-end-outside = Завершена беседа вне Gasho
home-did-delete-worktree = Удалён worktree
home-did-delete-worktree-force = Удалён worktree (без сохранения изменений)
home-operations = Последние действия
home-operations-none = Действий пока нет.
home-operation-of-plugin = Плагин
home-operation-of-ended = Завершённый сеанс

## The working servers

home-machines = Рабочие серверы
home-machines-none = Нет зарегистрированных рабочих серверов.
home-machine-sessions = { $count ->
    [one] { $count } сеанс
    [few] { $count } сеанса
    [many] { $count } сеансов
   *[other] { $count } сеансов
}
home-machine-can-update = { $facts } (есть обновление)
home-machine-offline = Не в сети · Последнее подключение: { $when }

## The memory

home-memory = Память
home-memory-caution = Внимание
home-memory-warning = Критично
home-memory-unsupported = Не поддерживается
