# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] Вне Gasho открыта { $count } беседа
    [few] Вне Gasho открыты { $count } беседы
    [many] Вне Gasho открыто { $count } бесед
   *[other] Вне Gasho открыто { $count } бесед
}
tabs-outside-move = Перенести в Gasho

## The tabs

tabs-header-hide = Скрыть верхнюю панель
tabs-header-show = Показать верхнюю панель
tabs-launch = Запустить новый сеанс в этом worktree
tabs-delete-asks = Удалить…
tabs-session-of-account = { $session } ({ $account })
tabs-account = Аккаунт: { $account }
tabs-background = { $count ->
    [one] В фоне выполняется { $count } задача
    [few] В фоне выполняются { $count } задачи
    [many] В фоне выполняется { $count } задач
   *[other] В фоне выполняется { $count } задач
}
tabs-order-not-saved = Не удалось сохранить порядок вкладок. { $error }
tabs-not-pinned = Не удалось закрепить вкладку.
tabs-not-unpinned = Не удалось открепить вкладку.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Снова открыть прошлую беседу
tabs-history = Прошлые беседы
tabs-history-agent-account = Аккаунт { $agent }
tabs-history-own-account = Тот же, что раньше
tabs-history-loading = Загрузка…
tabs-history-untitled = (Беседа без названия)
tabs-history-empty = Нет прошлых бесед, которые можно открыть.
tabs-history-open = Открыть

## The header

tabs-home = Главная
tabs-session-account = Аккаунт этого сеанса (не основной)
tabs-session-api = API-подключение этого сеанса ({ $model })
tabs-header-account = Аккаунт: { $account }
tabs-files = Файлы
tabs-files-tip = Открыть файлы из папки этого сеанса
tabs-last-active = Последняя активность: { $ago }
tabs-cost = Стоимость ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = Несколько репозиториев…
tabs-repos-tip = Выбрать репозиторий, чтобы открыть на GitHub
tabs-repos-count = Репозитории ({ $count })
tabs-repo-on-github = Открыть на GitHub
tabs-repo-without-github = Нет на GitHub
tabs-repo-without-github-tip = Нет remote на GitHub (origin)
tabs-branches = Ветки…
tabs-branches-tip = Открыть граф веток и переключаться между репозиториями
tabs-branch-tip = Открыть граф веток
tabs-branch-on-github = Открыть на GitHub

tabs-island-more = Панели плагинов
tabs-island-close = Свернуть верхнюю панель
