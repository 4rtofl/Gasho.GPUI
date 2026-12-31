# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] { $count } rozmowa jest otwarta poza Gasho
    [few] { $count } rozmowy są otwarte poza Gasho
    [many] { $count } rozmów jest otwartych poza Gasho
   *[other] { $count } rozmów jest otwartych poza Gasho
}
tabs-outside-move = Przenieś do Gasho

## The tabs

tabs-header-hide = Ukryj nagłówek
tabs-header-show = Pokaż nagłówek
tabs-launch = Uruchom nową sesję w tym worktree
tabs-delete-asks = Usuń…
tabs-session-of-account = { $session } ({ $account })
tabs-account = Konto: { $account }
tabs-background = { $count ->
    [one] { $count } zadanie działa w tle
    [few] { $count } zadania działają w tle
    [many] { $count } zadań działa w tle
   *[other] { $count } zadań działa w tle
}
tabs-order-not-saved = Nie udało się zapisać kolejności kart. { $error }
tabs-not-pinned = Nie udało się przypiąć karty.
tabs-not-unpinned = Nie udało się odpiąć karty.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Otwórz ponownie poprzednią rozmowę
tabs-history = Poprzednie rozmowy
tabs-history-agent-account = Konto { $agent }
tabs-history-own-account = Takie jak poprzednio
tabs-history-loading = Wczytywanie…
tabs-history-untitled = (Rozmowa bez tytułu)
tabs-history-empty = Nie ma poprzednich rozmów do otwarcia.
tabs-history-open = Otwórz

## The header

tabs-home = Strona główna
tabs-session-account = Konto tej sesji (inne niż domyślne)
tabs-session-api = Połączenie API tej sesji ({ $model })
tabs-header-account = Konto: { $account }
tabs-files = Pliki
tabs-files-tip = Otwórz pliki z folderu tej sesji
tabs-last-active = Ostatnia aktywność: { $ago }
tabs-cost = Koszt ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = Kilka repozytoriów…
tabs-repos-tip = Wybierz repozytorium do otwarcia w GitHub
tabs-repos-count = Repozytoria ({ $count })
tabs-repo-on-github = Otwórz w GitHub
tabs-repo-without-github = Brak w GitHub
tabs-repo-without-github-tip = Nie ma zdalnego repozytorium GitHub (origin)
tabs-branches = Gałęzie…
tabs-branches-tip = Otwórz graf gałęzi i przełączaj się między repozytoriami
tabs-branch-tip = Otwórz graf gałęzi
tabs-branch-on-github = Otwórz w GitHub

tabs-island-more = Panele wtyczek
tabs-island-close = Zwiń nagłówek
