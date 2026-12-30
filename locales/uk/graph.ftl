# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Граф гілок
graph-branches-not-kept = Не вдалося зберегти, чи розгорнуто список гілок. { $error }

## The folder as it is now, under the title

graph-detached = Не на гілці (detached HEAD)
graph-read-at = Завантажено: { $time }
graph-changes = Незакомічені зміни: { $changes }
graph-staged = { $count } в індексі
graph-unstaged = { $count } поза індексом
graph-untracked = { $count } без відстеження
graph-no-changes = Немає незакомічених змін

## Branches

graph-branches = Гілки ({ $count })
graph-checked-out = Поточна
graph-open-on-github = Відкрити на GitHub
graph-no-upstream = Без upstream
graph-upstream-gone = Upstream видалено
graph-upstream-gone-tip = { $upstream } видалено
graph-in-sync = Синхронізовано
graph-in-sync-tip = Збігається з { $upstream }
graph-ahead = { $count ->
    [one] { $count } коміт ще не надіслано (push) до { $upstream }
    [few] { $count } коміти ще не надіслано (push) до { $upstream }
    [many] { $count } комітів ще не надіслано (push) до { $upstream }
   *[other] { $count } комітів ще не надіслано (push) до { $upstream }
}
graph-behind = { $count ->
    [one] { $count } коміт із { $upstream } ще не отримано (pull)
    [few] { $count } коміти з { $upstream } ще не отримано (pull)
    [many] { $count } комітів із { $upstream } ще не отримано (pull)
   *[other] { $count } комітів із { $upstream } ще не отримано (pull)
}

## Commits

graph-commits = Коміти
graph-no-commits = Комітів ще немає.
graph-truncated = Показано останні { $count }.
graph-open-commit = Відкрити коміт на GitHub
graph-head-detached = HEAD (не на гілці)
graph-ref-checked-out = { $name } (поточна)
graph-ref-synced = { $name }. Той самий коміт, що в { $upstream }
graph-ref-checked-out-synced = { $name } (поточна). Той самий коміт, що в { $upstream }
graph-ref-remote = { $name } (віддалена)
graph-ref-tag = Тег { $name }
