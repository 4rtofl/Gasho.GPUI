# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Strona główna
sidebar-devices = Urządzenia
sidebar-devices-update = Zaktualizuj
sidebar-plugins = Wtyczki
sidebar-automations = Automatyzacje
sidebar-more = Więcej narzędzi
sidebar-more-plugin = Wtyczka { $name }
sidebar-more-settings = Dostosuj pasek boczny
sidebar-settings = Ustawienia
sidebar-accounts = Konta
sidebar-accounts-login = Zaloguj się
sidebar-mark-updates = { $count ->
    [one] { $count } dostępna aktualizacja
    [few] { $count } dostępne aktualizacje
    [many] { $count } dostępnych aktualizacji
   *[other] { $count } dostępnych aktualizacji
}
sidebar-mark-notices = { $count ->
    [one] { $count } powiadomienie
    [few] { $count } powiadomienia
    [many] { $count } powiadomień
   *[other] { $count } powiadomień
}
sidebar-mark-update = Dostępna aktualizacja
sidebar-reconnecting = Ponowne łączenie…

## The Reactions

sidebar-reactions-none = Nie ma jeszcze Reactions
sidebar-reactions-unfold = Rozwiń
sidebar-reactions-fold = Zwiń
sidebar-reactions-by-run = Od ostatnio uruchomionej
sidebar-reactions-not-run = Jeszcze nie uruchomiono

## The list of worktrees

sidebar-worktrees = Worktree
sidebar-worktrees-of = Worktree · { $repos }
sidebar-clone = Sklonuj repozytorium
sidebar-order-reset = Przywróć kolejność od ostatnio używanych
sidebar-list-not-started = Wtyczka nie została jeszcze uruchomiona
sidebar-list-not-shown = Wyświetlane są worktree, bo nie można pokazać listy { $plugin } (powód na ekranie wtyczki).
sidebar-list-trouble = Lista sesji na pasku bocznym: { $why }
sidebar-worktree-deleting = Usuwanie
sidebar-worktree-waiting = Czeka
sidebar-worktree-unfold = Rozwiń
sidebar-worktree-fold = Zwiń
sidebar-worktree-branch = Gałąź { $branch }
sidebar-worktree-folder = Folder { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Filtruj według repozytorium
sidebar-filter-grouping = Grupowanie
sidebar-filter-flat = Bez grupowania
sidebar-filter-by-repo = Według repozytorium
sidebar-filter-by-status = Według stanu pracy
sidebar-filter-by-hand = Własne statusy
sidebar-filter-view = Widok
sidebar-filter-nest = Zagnieżdżaj worktree
sidebar-filter-manage = Zarządzaj repozytoriami…
sidebar-filter-button = Filtruj i grupuj
sidebar-filter-button-on = Filtruj i grupuj ({ $states })
sidebar-filter-on-repos = filtr: { $repos }
sidebar-filter-on-grouping = grupowanie: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Czekają na Ciebie
sidebar-group-waiting-tip = Worktree z sesją, która czeka na odpowiedź na prośbę o zgodę lub pytanie albo na zatwierdzenie planu
sidebar-group-busy = Pracują
sidebar-group-busy-tip = Worktree z sesją, w której pracuje Claude
sidebar-group-idle = Bezczynne
sidebar-group-idle-tip = Worktree, w których Claude jest gotowy na następny prompt
sidebar-group-offline-tip = Worktree z sesjami na serwerze roboczym, który nie jest połączony
sidebar-group-none = Bez sesji
sidebar-group-none-tip = Worktree bez sesji (te, których sesje się zakończyły, oraz te z dodanych repozytoriów, także na niepołączonym serwerze roboczym)
sidebar-group-other = Inne
sidebar-group-outside = Poza repozytoriami
sidebar-group-outside-tip = { $machine } · Foldery poza repozytoriami
sidebar-group-folder-unknown = Nieznany folder
sidebar-group-waiting-count = { $count ->
    [one] { $count } czeka
    [few] { $count } czekają
    [many] { $count } czeka
   *[other] { $count } czeka
}

## Starting a session from a heading

sidebar-launch-in = Uruchom nową sesję w { $group }
sidebar-launch-with-agent = Uruchom z wybranym agentem
sidebar-launch-with-account = Uruchom z wybranym agentem i kontem
sidebar-launch-failed = Nie udało się uruchomić sesji.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Wznawianie
sidebar-state-waiting = Czeka
sidebar-state-failed = Błąd
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = Jeszcze { $count }

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Podaj nazwę.
sidebar-name-too-long = Nazwa może mieć do { $count } znaków.
sidebar-name-control = Nazwa nie może zawierać podziałów wiersza ani znaków sterujących.
sidebar-delete-outside = Folderów poza repozytorium Git nie można usuwać z Gasho.
sidebar-delete-main = Nie można usunąć głównego worktree repozytorium (czyli samego folderu repozytorium).
sidebar-delete-outdated = gasho-daemon na { $machine } jest za stary, aby usuwać worktree. Zaktualizuj gasho-daemon.
sidebar-remove-outdated = gasho-daemon na { $machine } jest za stary, aby usuwać repozytoria z listy. Zaktualizuj gasho-daemon.
sidebar-remove-not-added = To repozytorium nie zostało dodane na { $machine }.
