# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Чтобы использовать это, обновите gasho-daemon на { $name } до 0.9.0 или новее.
dialogs-working-server = Рабочий сервер
dialogs-sessions = { $count ->
    [one] { $count } сеанс
    [few] { $count } сеанса
    [many] { $count } сеансов
   *[other] { $count } сеансов
}
dialogs-rename-run = Переименовать
dialogs-renaming = Переименование…
dialogs-not-renamed = Не удалось переименовать
dialogs-not-deleted = Не удалось удалить
dialogs-not-removed = «{ $name }»: { $error }
dialogs-session-gone = Сеанс не найден

## Registering repositories

dialogs-repos-title = Управление репозиториями
dialogs-repos-note = Worktree добавленного репозитория видны в боковой панели, даже если в Gasho нет их бесед. У каждого рабочего сервера свои репозитории.
dialogs-repos-no-server = Рабочих серверов нет.
dialogs-repos-old = gasho-daemon на этом рабочем сервере слишком старый и не может добавлять репозитории. Обновите gasho-daemon.
dialogs-repos-offline = Когда сервер подключится, здесь появятся добавленные репозитории.
dialogs-repos-none = Нет добавленных репозиториев.
dialogs-repos-worktrees = { $count } worktree
dialogs-repos-unregister = Убрать
dialogs-repos-unregistering = Удаление из списка…
dialogs-repos-not-unregistered = Не удалось убрать.
dialogs-repos-offered = Репозитории для добавления
dialogs-repos-search = Фильтр по имени или пути репозитория
dialogs-repos-no-match = Подходящих репозиториев нет.
dialogs-repos-offers-old = gasho-daemon на этом рабочем сервере слишком старый и не может предлагать репозитории. Обновите gasho-daemon, чтобы видеть варианты.
dialogs-repos-none-trusted = В папках, которым доверяет Claude Code, нет репозиториев Git.
dialogs-repos-all-registered = Все репозитории из папок, которым доверяет Claude Code, уже добавлены.
dialogs-repos-other-folder = Добавить папку, которой нет в списке (для worktree или папки с несколькими worktree будет добавлен их репозиторий)
dialogs-repos-register = Добавить
dialogs-repos-not-absolute = Введите абсолютный путь папки.
dialogs-repos-registered = Добавлено: { $path }
dialogs-repos-not-registered = Не удалось добавить.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Убрать этот репозиторий?
dialogs-repo-unregister-does = { $name } исчезнет из списка репозиториев, добавленных на { $server }. Папки и файлы не удаляются.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree с сеансами ({ $sessions }) останется в списке.
    [few] { $count } worktree с сеансами ({ $sessions }) останутся в списке.
    [many] { $count } worktree с сеансами ({ $sessions }) останутся в списке.
   *[other] { $count } worktree с сеансами ({ $sessions }) останутся в списке.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree без сеансов исчезнет из списка.
    [few] { $count } worktree без сеансов исчезнут из списка.
    [many] { $count } worktree без сеансов исчезнут из списка.
   *[other] { $count } worktree без сеансов исчезнут из списка.
}
dialogs-repo-unregister-run = Убрать
dialogs-repo-unregister-running = Удаление из списка…
dialogs-repo-unregister-failed = Не удалось убрать репозиторий.

## Naming a worktree, and several at once

dialogs-worktree-name-note = В боковой панели на всех устройствах вместо ветки показывается это имя. Очистите его, чтобы снова показывать ветку.
dialogs-worktree-name-clear = Очистить имя
dialogs-worktree-names-title = Переименовать { $count } worktree
dialogs-worktree-names-note = Заменяет искомый текст везде в текущих именах (или в названиях веток, если имени нет).
dialogs-worktree-names-search = Найти
dialogs-worktree-names-replace = Заменить на
dialogs-worktree-names-cleared = { $branch } (имя очищено)
dialogs-worktree-names-unchanged = Без изменений
dialogs-worktree-names-run = Переименовать ({ $count })

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Удалить этот worktree?
dialogs-worktree-remove-does = Файлы на диске будут удалены (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] { $count } сеанс внутри завершится, а файлы на диске будут удалены (git worktree remove).
    [few] { $count } сеанса внутри завершатся, а файлы на диске будут удалены (git worktree remove).
    [many] { $count } сеансов внутри завершатся, а файлы на диске будут удалены (git worktree remove).
   *[other] { $count } сеансов внутри завершатся, а файлы на диске будут удалены (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Claude Code завершится в { $count } сеансе внутри, а файлы на диске будут удалены (git worktree remove).
    [few] Claude Code завершится в { $count } сеансах внутри, а файлы на диске будут удалены (git worktree remove).
    [many] Claude Code завершится в { $count } сеансах внутри, а файлы на диске будут удалены (git worktree remove).
   *[other] Claude Code завершится в { $count } сеансах внутри, а файлы на диске будут удалены (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }Работа в активных сеансах прервётся.
dialogs-worktree-remove-kept = Беседы останутся на { $server }.
dialogs-worktree-remove-branch = Удалить и локальную ветку { $branch }
dialogs-worktree-remove-forced = Удалить без сохранения изменений
dialogs-worktree-no-branch = (нет)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } незафиксированное изменение
    [few] { $count } незафиксированных изменения
    [many] { $count } незафиксированных изменений
   *[other] { $count } незафиксированных изменений
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } неотправленный коммит
    [few] { $count } неотправленных коммита
    [many] { $count } неотправленных коммитов
   *[other] { $count } неотправленных коммитов
}
dialogs-worktree-kept = Не удалено, потому что есть { $changes }. При удалении всё это будет потеряно.
dialogs-worktree-removing = Удаляется.
dialogs-worktree-server-gone = Его рабочего сервера больше нет в списке.
dialogs-bulk-remove-title = Удалить { $count } worktree?
dialogs-bulk-remove-kept = Беседы останутся на своих рабочих серверах.
dialogs-bulk-remove-left-out = Не будут удалены
dialogs-bulk-remove-branches = Удалить и их локальные ветки
dialogs-bulk-remove-has = Есть { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree не удалён из-за незафиксированных изменений или неотправленных коммитов. При удалении они будут потеряны.
    [few] { $count } worktree не удалены, потому что в них есть незафиксированные изменения или неотправленные коммиты. При удалении они будут потеряны.
    [many] { $count } worktree не удалены, потому что в них есть незафиксированные изменения или неотправленные коммиты. При удалении они будут потеряны.
   *[other] { $count } worktree не удалены, потому что в них есть незафиксированные изменения или неотправленные коммиты. При удалении они будут потеряны.
}
dialogs-bulk-remove-done = Удалён
dialogs-bulk-remove-run = Удалить { $count } worktree
dialogs-bulk-remove-running = Удаление… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Перенести беседы этого worktree в Gasho?
dialogs-end-outside-note = Claude Code завершится в этих беседах, открытых вне Gasho (в Orca или терминале).
dialogs-end-outside-working = Claude Code завершится в этих беседах, открытых вне Gasho (в Orca или терминале). Там, где работа ещё идёт, она прервётся.
dialogs-end-outside-kept = Беседы останутся на { $server }. Те, что хотите продолжить, можно снова открыть в Gasho из прошлых бесед слева от вкладок.
dialogs-end-outside-run = Завершить Claude Code
dialogs-end-outside-running = Завершение…
dialogs-end-outside-failed = Не удалось завершить Claude Code
dialogs-end-outside-changed = Список бесед или их состояние изменились. Проверьте список и снова нажмите «Завершить Claude Code».
dialogs-end-outside-none-left = Сеансов вне Gasho, которые можно завершить, больше нет.
dialogs-end-outside-no-server = Рабочий сервер не найден.
dialogs-end-outside-offline = Рабочий сервер не в сети.
dialogs-end-outside-old = Этот рабочий сервер не может завершать сеансы вне Gasho.

## Forking a session

dialogs-fork-title = Форк
dialogs-fork-note = Запускает в той же папке новый сеанс с беседой до этого места. Исходный сеанс можно продолжать как прежде.
dialogs-fork-name = Имя нового сеанса (видно и в официальном приложении)
dialogs-fork-name-codex = Имя нового сеанса (видно и в Codex)
dialogs-fork-name-of = { $name } (форк)
dialogs-fork-name-empty = Введите имя.
dialogs-fork-name-long = Имя может содержать не больше 60 символов.
dialogs-fork-name-control = В имени нельзя использовать переносы строк и управляющие символы.
dialogs-fork-account-own = { $name } (как в исходном сеансе)
dialogs-fork-run = Создать форк
dialogs-fork-running = Запуск…
dialogs-fork-failed = Не удалось создать форк сеанса.
dialogs-fork-opened = Форк открыт.

## Renaming a session

dialogs-session-rename-claude = Изменяет имя в Gasho и официальном приложении. Claude Code узнаёт о нём через /rename (если занят, то после завершения работы).
dialogs-session-rename-codex = Изменяет имя в Gasho и Codex.
dialogs-session-rename-antigravity = Изменяет имя в Gasho. Название беседы в Antigravity останется прежним.
dialogs-session-rename-qwen = Изменяет имя в Gasho. Название беседы в Qwen Code останется прежним.
dialogs-session-renamed = Имя изменено.
dialogs-session-not-renamed = Не удалось изменить имя.

## Deleting a session

dialogs-session-remove-title = Удалить этот сеанс?
dialogs-session-remove-does = Сеанс «{ $name }» исчезнет из списка Gasho.
dialogs-session-remove-does-claude = Claude Code в сеансе «{ $name }» завершится, и сеанс исчезнет из списка Gasho.
dialogs-session-remove-stops = { " " }Его работа прервётся.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } сообщение из очереди не будет отправлено.
    [few] { " " }{ $count } сообщения из очереди не будут отправлены.
    [many] { " " }{ $count } сообщений из очереди не будут отправлены.
   *[other] { " " }{ $count } сообщений из очереди не будут отправлены.
}
dialogs-session-remove-kept = Беседа останется на { $server }. Её можно снова открыть из прошлых бесед слева от вкладок.
dialogs-session-remove-kept-terminal = Беседа останется на { $server }. Её можно снова открыть в терминале командой { $command }.
dialogs-session-remove-kept-codex = Беседа останется в Codex. Её можно открыть командой codex resume на { $server }.
dialogs-session-remove-kept-agent = Беседа останется в { $agent } на { $server }. Её можно снова открыть из прошлых бесед слева от вкладок (без отправленных изображений).

## The menus a right click opens

dialogs-menu-rename = Переименовать…
dialogs-menu-delete = Удалить…
dialogs-menu-unregister = Убрать…
dialogs-menu-unregister-named = Убрать { $name }…
dialogs-menu-worktrees = Выбрано worktree: { $count }
dialogs-menu-worktrees-kept = Ни один из выбранных worktree нельзя удалить.
dialogs-menu-fork = Создать форк…
dialogs-menu-pin = Закрепить вкладку
dialogs-menu-unpin = Открепить вкладку
dialogs-menu-account-add = Добавить на { $server }
dialogs-menu-account-add-old = Сначала обновите gasho-daemon
dialogs-menu-account-default = Сделать основным: { $provider }
dialogs-menu-account-cvp = CVP включена
dialogs-menu-account-cvp-note = Показывать «CVP» рядом с названием модели в сеансах Opus, Sonnet и Mythos
dialogs-menu-account-remove = Удалить…
dialogs-menu-account-logout = Выйти…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Подтверждение
dialogs-plugin-button-yes = Продолжить
