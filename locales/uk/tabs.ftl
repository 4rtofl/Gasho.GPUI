# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] { $count } розмова відкрита поза Gasho
    [few] { $count } розмови відкриті поза Gasho
    [many] { $count } розмов відкрито поза Gasho
   *[other] { $count } розмов відкрито поза Gasho
}
tabs-outside-move = Перенести в Gasho

## The tabs

tabs-header-hide = Сховати верхню панель
tabs-header-show = Показати верхню панель
tabs-launch = Запустити новий сеанс у цьому worktree
tabs-delete-asks = Видалити…
tabs-session-of-account = { $session } ({ $account })
tabs-account = Акаунт: { $account }
tabs-background = { $count ->
    [one] { $count } завдання виконується у фоні
    [few] { $count } завдання виконуються у фоні
    [many] { $count } завдань виконується у фоні
   *[other] { $count } завдань виконується у фоні
}
tabs-order-not-saved = Не вдалося зберегти порядок вкладок. { $error }
tabs-not-pinned = Не вдалося закріпити вкладку.
tabs-not-unpinned = Не вдалося відкріпити вкладку.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Знову відкрити минулу розмову
tabs-history = Минулі розмови
tabs-history-agent-account = Акаунт { $agent }
tabs-history-own-account = Той самий, що й раніше
tabs-history-loading = Завантаження…
tabs-history-untitled = (Розмова без назви)
tabs-history-empty = Немає минулих розмов, які можна відкрити знову.
tabs-history-open = Відкрити

## The header

tabs-home = Головна
tabs-session-account = Акаунт цього сеансу (не типовий)
tabs-session-api = Підключення API цього сеансу ({ $model })
tabs-header-account = Акаунт: { $account }
tabs-files = Файли
tabs-files-tip = Відкрити файли в папці цього сеансу
tabs-last-active = Остання активність: { $ago }
tabs-cost = Вартість ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = Кілька репозиторіїв…
tabs-repos-tip = Вибрати репозиторій, щоб відкрити на GitHub
tabs-repos-count = Репозиторії ({ $count })
tabs-repo-on-github = Відкрити на GitHub
tabs-repo-without-github = Немає на GitHub
tabs-repo-without-github-tip = Немає віддаленого репозиторію GitHub (origin)
tabs-branches = Гілки…
tabs-branches-tip = Відкрити граф гілок і перемикатися між репозиторіями
tabs-branch-tip = Відкрити граф гілок
tabs-branch-on-github = Відкрити на GitHub

tabs-island-more = Панелі плагінів
tabs-island-close = Згорнути верхню панель
