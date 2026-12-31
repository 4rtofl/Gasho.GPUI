# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Граф веток
graph-branches-not-kept = Не удалось сохранить, открыт ли список веток. { $error }

## The folder as it is now, under the title

graph-detached = Не на ветке (detached HEAD)
graph-read-at = Загружено в { $time }
graph-changes = Незафиксированные изменения: { $changes }
graph-staged = { $count } в индексе
graph-unstaged = { $count } вне индекса
graph-untracked = { $count } не отслеживается
graph-no-changes = Нет незафиксированных изменений

## Branches

graph-branches = Ветки ({ $count })
graph-checked-out = Текущая
graph-open-on-github = Открыть на GitHub
graph-no-upstream = Нет upstream
graph-upstream-gone = Upstream удалён
graph-upstream-gone-tip = Ветка { $upstream } удалена
graph-in-sync = Синхронизировано
graph-in-sync-tip = Совпадает с { $upstream }
graph-ahead = { $count ->
    [one] { $count } коммит ещё не отправлен в { $upstream }
    [few] { $count } коммита ещё не отправлены в { $upstream }
    [many] { $count } коммитов ещё не отправлено в { $upstream }
   *[other] { $count } коммитов ещё не отправлено в { $upstream }
}
graph-behind = { $count ->
    [one] { $count } коммит из { $upstream } ещё не получен
    [few] { $count } коммита из { $upstream } ещё не получены
    [many] { $count } коммитов из { $upstream } ещё не получено
   *[other] { $count } коммитов из { $upstream } ещё не получено
}

## Commits

graph-commits = Коммиты
graph-no-commits = Коммитов пока нет.
graph-truncated = Показаны последние коммиты: { $count }.
graph-open-commit = Открыть коммит на GitHub
graph-head-detached = HEAD (не на ветке)
graph-ref-checked-out = { $name } (текущая)
graph-ref-synced = { $name }. Тот же коммит, что и { $upstream }
graph-ref-checked-out-synced = { $name } (текущая). Тот же коммит, что и { $upstream }
graph-ref-remote = { $name } (remote)
graph-ref-tag = Тег { $name }
