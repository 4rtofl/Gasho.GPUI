# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Главная
sidebar-devices = Устройства
sidebar-devices-update = Обновить
sidebar-plugins = Плагины
sidebar-automations = Автоматизации
sidebar-more = Ещё инструменты
sidebar-more-plugin = Плагин { $name }
sidebar-more-settings = Настроить боковую панель
sidebar-settings = Настройки
sidebar-accounts = Аккаунты
sidebar-accounts-login = Войти
sidebar-mark-updates = { $count ->
    [one] Доступно { $count } обновление
    [few] Доступны { $count } обновления
    [many] Доступно { $count } обновлений
   *[other] Доступно { $count } обновлений
}
sidebar-mark-notices = { $count ->
    [one] { $count } уведомление
    [few] { $count } уведомления
    [many] { $count } уведомлений
   *[other] { $count } уведомлений
}
sidebar-mark-update = Доступно обновление
sidebar-reconnecting = Переподключение…

## The Reactions

sidebar-reactions-none = Reactions пока нет
sidebar-reactions-unfold = Развернуть
sidebar-reactions-fold = Свернуть
sidebar-reactions-by-run = По последнему запуску
sidebar-reactions-not-run = Ещё не запускалась

## The list of worktrees

sidebar-worktrees = Worktree
sidebar-worktrees-of = Worktree · { $repos }
sidebar-clone = Клонировать репозиторий
sidebar-order-reset = Вернуть порядок по последнему использованию
sidebar-list-not-started = Плагин ещё не запущен
sidebar-list-not-shown = Показаны worktree: список { $plugin } показать нельзя (причина — на экране плагина).
sidebar-list-trouble = Список сеансов в боковой панели: { $why }
sidebar-worktree-deleting = Удаляется
sidebar-worktree-waiting = Ждёт вас
sidebar-worktree-unfold = Развернуть
sidebar-worktree-fold = Свернуть
sidebar-worktree-branch = Ветка { $branch }
sidebar-worktree-folder = Папка { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Фильтр по репозиторию
sidebar-filter-grouping = Группировка
sidebar-filter-flat = Без группировки
sidebar-filter-by-repo = По репозиторию
sidebar-filter-by-status = По состоянию сеансов
sidebar-filter-by-hand = Свои статусы
sidebar-filter-view = Вид
sidebar-filter-nest = Вложенные worktree
sidebar-filter-manage = Управлять репозиториями…
sidebar-filter-button = Фильтр и группировка
sidebar-filter-button-on = Фильтр и группировка ({ $states })
sidebar-filter-on-repos = фильтр: { $repos }
sidebar-filter-on-grouping = группировка: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Ждут вас
sidebar-group-waiting-tip = Worktree с сеансом, который ждёт вашего ответа на запрос разрешения или вопрос либо одобрения плана
sidebar-group-busy = Работают
sidebar-group-busy-tip = Worktree с сеансом, в котором работает Claude
sidebar-group-idle = Свободны
sidebar-group-idle-tip = Worktree, где Claude готов к следующему промпту
sidebar-group-offline-tip = Worktree с сеансами на рабочем сервере, который не подключён
sidebar-group-none = Без сеансов
sidebar-group-none-tip = Worktree без сеансов: те, где сеансы завершились, и те, что из добавленных репозиториев, в том числе на неподключённом рабочем сервере
sidebar-group-other = Другое
sidebar-group-outside = Вне репозиториев
sidebar-group-outside-tip = { $machine } · Папки вне репозиториев
sidebar-group-folder-unknown = Папка неизвестна
sidebar-group-waiting-count = Ждут: { $count }

## Starting a session from a heading

sidebar-launch-in = Запустить новый сеанс в «{ $group }»
sidebar-launch-with-agent = Запустить, выбрав агента
sidebar-launch-with-account = Запустить, выбрав агента и аккаунт
sidebar-launch-failed = Не удалось запустить сеанс.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Возобновление
sidebar-state-waiting = Ждёт вас
sidebar-state-failed = Ошибка
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = Ещё { $count }

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Введите имя.
sidebar-name-too-long = Имя может содержать не больше { $count } символов.
sidebar-name-control = В имени нельзя использовать переносы строк и управляющие символы.
sidebar-delete-outside = Папки вне репозитория Git нельзя удалить из Gasho.
sidebar-delete-main = Основной worktree репозитория (саму папку репозитория) нельзя удалить.
sidebar-delete-outdated = gasho-daemon на { $machine } слишком старый и не может удалять worktree. Обновите gasho-daemon.
sidebar-remove-outdated = gasho-daemon на { $machine } слишком старый и не может убирать репозитории. Обновите gasho-daemon.
sidebar-remove-not-added = Этот репозиторий не добавлен на { $machine }.
