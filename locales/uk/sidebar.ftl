# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Головна
sidebar-devices = Пристрої
sidebar-devices-update = Оновити
sidebar-plugins = Плагіни
sidebar-automations = Автоматизації
sidebar-more = Інші інструменти
sidebar-more-plugin = Плагін { $name }
sidebar-more-settings = Налаштувати бічну панель
sidebar-settings = Налаштування
sidebar-accounts = Акаунти
sidebar-accounts-login = Увійти
sidebar-mark-updates = { $count ->
    [one] Доступне { $count } оновлення
    [few] Доступні { $count } оновлення
    [many] Доступно { $count } оновлень
   *[other] Доступно { $count } оновлень
}
sidebar-mark-notices = { $count ->
    [one] { $count } сповіщення
    [few] { $count } сповіщення
    [many] { $count } сповіщень
   *[other] { $count } сповіщень
}
sidebar-mark-update = Доступне оновлення
sidebar-reconnecting = Відновлення з’єднання…

## The Reactions

sidebar-reactions-none = Reactions ще немає
sidebar-reactions-unfold = Розгорнути
sidebar-reactions-fold = Згорнути
sidebar-reactions-by-run = Спершу останні запуски
sidebar-reactions-not-run = Ще не запускалася

## The list of worktrees

sidebar-worktrees = Worktree
sidebar-worktrees-of = Worktree · { $repos }
sidebar-clone = Клонувати репозиторій
sidebar-order-reset = Відновити порядок за останнім використанням
sidebar-list-not-started = Плагін ще не запущено
sidebar-list-not-shown = Показано worktree: список { $plugin } показати не можна (причина — на екрані плагіна).
sidebar-list-trouble = Список сеансів на бічній панелі: { $why }
sidebar-worktree-deleting = Видалення
sidebar-worktree-waiting = Чекає
sidebar-worktree-unfold = Розгорнути
sidebar-worktree-fold = Згорнути
sidebar-worktree-branch = Гілка { $branch }
sidebar-worktree-folder = Папка { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Фільтр за репозиторієм
sidebar-filter-grouping = Групування
sidebar-filter-flat = Без групування
sidebar-filter-by-repo = За репозиторієм
sidebar-filter-by-status = У роботі чи вільні
sidebar-filter-by-hand = Власні статуси
sidebar-filter-view = Вигляд
sidebar-filter-nest = Вкладати worktree
sidebar-filter-manage = Керувати репозиторіями…
sidebar-filter-button = Фільтр і групування
sidebar-filter-button-on = Фільтр і групування ({ $states })
sidebar-filter-on-repos = фільтр: { $repos }
sidebar-filter-on-grouping = групування: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Чекають на вас
sidebar-group-waiting-tip = Worktree із сеансом, який чекає, доки ви відповісте на запит дозволу чи запитання або схвалите план
sidebar-group-busy = У роботі
sidebar-group-busy-tip = Worktree із сеансом, у якому працює Claude
sidebar-group-idle = Вільні
sidebar-group-idle-tip = Worktree, де Claude готовий до вашого наступного промпту
sidebar-group-offline-tip = Worktree із сеансами на робочому сервері, який не підключено
sidebar-group-none = Без сеансів
sidebar-group-none-tip = Worktree без сеансів (ті, чиї сеанси завершилися, і worktree доданих репозиторіїв, зокрема на робочому сервері, який не підключено)
sidebar-group-other = Інше
sidebar-group-outside = Поза репозиторіями
sidebar-group-outside-tip = { $machine } · Папки поза репозиторіями
sidebar-group-folder-unknown = Невідома папка
sidebar-group-waiting-count = Чекають: { $count }

## Starting a session from a heading

sidebar-launch-in = Запустити новий сеанс у «{ $group }»
sidebar-launch-with-agent = Вибрати агента й запустити
sidebar-launch-with-account = Вибрати агента й акаунт і запустити
sidebar-launch-failed = Не вдалося запустити сеанс.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Відновлення
sidebar-state-waiting = Чекає
sidebar-state-failed = Помилка
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = Ще { $count }

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Введіть назву.
sidebar-name-too-long = Назва може містити до { $count } символів.
sidebar-name-control = Назва не може містити розривів рядка чи символів керування.
sidebar-delete-outside = Папки поза репозиторієм Git не можна видалити з Gasho.
sidebar-delete-main = Головне worktree репозиторію (саму папку репозиторію) не можна видалити.
sidebar-delete-outdated = gasho-daemon на { $machine } застарів і не може видаляти worktree. Оновіть gasho-daemon.
sidebar-remove-outdated = gasho-daemon на { $machine } застарів і не може вилучати репозиторії. Оновіть gasho-daemon.
sidebar-remove-not-added = Цей репозиторій не додано на { $machine }.
