# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Aby z tego korzystać, zaktualizuj gasho-daemon na { $name } do wersji 0.9.0 lub nowszej.
dialogs-working-server = Serwer roboczy
dialogs-sessions = { $count ->
    [one] { $count } sesja
    [few] { $count } sesje
    [many] { $count } sesji
   *[other] { $count } sesji
}
dialogs-rename-run = Zmień nazwę
dialogs-renaming = Zmienianie nazwy…
dialogs-not-renamed = Nie udało się zmienić nazwy
dialogs-not-deleted = Nie udało się usunąć
dialogs-not-removed = „{ $name }”: { $error }
dialogs-session-gone = Nie znaleziono sesji

## Registering repositories

dialogs-repos-title = Zarządzanie repozytoriami
dialogs-repos-note = Worktree dodanych repozytoriów widać na pasku bocznym nawet bez rozmowy w Gasho. Każdy serwer roboczy ma własne repozytoria.
dialogs-repos-no-server = Nie ma serwerów roboczych.
dialogs-repos-old = gasho-daemon na tym serwerze roboczym jest za stary, aby dodawać repozytoria. Zaktualizuj gasho-daemon.
dialogs-repos-offline = Dodane repozytoria pojawią się tu po połączeniu.
dialogs-repos-none = Nie dodano żadnych repozytoriów.
dialogs-repos-worktrees = { $count } worktree
dialogs-repos-unregister = Usuń z listy
dialogs-repos-unregistering = Usuwanie z listy…
dialogs-repos-not-unregistered = Nie udało się usunąć z listy.
dialogs-repos-offered = Repozytoria do dodania
dialogs-repos-search = Filtruj według nazwy lub ścieżki repozytorium
dialogs-repos-no-match = Brak pasujących repozytoriów.
dialogs-repos-offers-old = gasho-daemon na tym serwerze roboczym jest za stary, aby podpowiadać repozytoria. Zaktualizuj gasho-daemon, aby zobaczyć propozycje.
dialogs-repos-none-trusted = W folderach, którym ufa Claude Code, nie ma repozytoriów Git.
dialogs-repos-all-registered = Wszystkie repozytoria z folderów, którym ufa Claude Code, są już dodane.
dialogs-repos-other-folder = Dodaj folder spoza listy (jeśli to worktree lub folder z worktree, zostanie dodane ich repozytorium)
dialogs-repos-register = Dodaj
dialogs-repos-not-absolute = Podaj ścieżkę bezwzględną folderu.
dialogs-repos-registered = Dodano { $path }
dialogs-repos-not-registered = Nie udało się dodać.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Usunąć to repozytorium z listy?
dialogs-repo-unregister-does = Usuwa { $name } z listy repozytoriów dodanych na { $server }. Foldery i pliki pozostają na dysku.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree z sesjami ({ $sessions }) pozostanie potem na liście.
    [few] { $count } worktree z sesjami ({ $sessions }) pozostaną potem na liście.
    [many] { $count } worktree z sesjami ({ $sessions }) pozostanie potem na liście.
   *[other] { $count } worktree z sesjami ({ $sessions }) pozostanie potem na liście.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree bez sesji zniknie z listy.
    [few] { $count } worktree bez sesji znikną z listy.
    [many] { $count } worktree bez sesji zniknie z listy.
   *[other] { $count } worktree bez sesji zniknie z listy.
}
dialogs-repo-unregister-run = Usuń z listy
dialogs-repo-unregister-running = Usuwanie z listy…
dialogs-repo-unregister-failed = Nie udało się usunąć repozytorium z listy.

## Naming a worktree, and several at once

dialogs-worktree-name-note = Pasek boczny pokazuje tę nazwę zamiast gałęzi, na każdym urządzeniu. Wyczyść nazwę, aby wrócić do gałęzi.
dialogs-worktree-name-clear = Wyczyść nazwę
dialogs-worktree-names-title = { $count ->
    [one] Zmień nazwę { $count } worktree
    [few] Zmień nazwy { $count } worktree
    [many] Zmień nazwy { $count } worktree
   *[other] Zmień nazwy { $count } worktree
}
dialogs-worktree-names-note = Zamienia szukany tekst wszędzie w bieżących nazwach (lub w gałęzi, jeśli nie ma nazwy).
dialogs-worktree-names-search = Szukany tekst
dialogs-worktree-names-replace = Zamień na
dialogs-worktree-names-cleared = { $branch } (bez nazwy)
dialogs-worktree-names-unchanged = Bez zmian
dialogs-worktree-names-run = Zmień nazwy ({ $count })

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Usunąć ten worktree?
dialogs-worktree-remove-does = Usuwa pliki z dysku (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Kończy { $count } działającą tu sesję i usuwa pliki z dysku (git worktree remove).
    [few] Kończy { $count } działające tu sesje i usuwa pliki z dysku (git worktree remove).
    [many] Kończy { $count } działających tu sesji i usuwa pliki z dysku (git worktree remove).
   *[other] Kończy { $count } działających tu sesji i usuwa pliki z dysku (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Zamyka Claude Code w { $count } działającej tu sesji i usuwa pliki z dysku (git worktree remove).
    [few] Zamyka Claude Code w { $count } działających tu sesjach i usuwa pliki z dysku (git worktree remove).
    [many] Zamyka Claude Code w { $count } działających tu sesjach i usuwa pliki z dysku (git worktree remove).
   *[other] Zamyka Claude Code w { $count } działających tu sesjach i usuwa pliki z dysku (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }Sesje, które jeszcze pracują, zatrzymają się w trakcie pracy.
dialogs-worktree-remove-kept = Rozmowy pozostaną na { $server }.
dialogs-worktree-remove-branch = Usuń też lokalną gałąź { $branch }
dialogs-worktree-remove-forced = Odrzuć zmiany i usuń
dialogs-worktree-no-branch = (brak)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } niezatwierdzona zmiana
    [few] { $count } niezatwierdzone zmiany
    [many] { $count } niezatwierdzonych zmian
   *[other] { $count } niezatwierdzonych zmian
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } niewypchnięty commit
    [few] { $count } niewypchnięte commity
    [many] { $count } niewypchniętych commitów
   *[other] { $count } niewypchniętych commitów
}
dialogs-worktree-kept = Nie usunięto, bo są tu: { $changes }. Usunięcie spowoduje ich utratę.
dialogs-worktree-removing = Trwa usuwanie.
dialogs-worktree-server-gone = Jego serwera roboczego nie ma już na liście.
dialogs-bulk-remove-title = Usunąć { $count } worktree?
dialogs-bulk-remove-kept = Rozmowy pozostaną na swoich serwerach roboczych.
dialogs-bulk-remove-left-out = Worktree, które nie zostaną usunięte
dialogs-bulk-remove-branches = Usuń też ich lokalne gałęzie
dialogs-bulk-remove-has = Zawiera: { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree nie został usunięty, bo ma niezatwierdzone zmiany lub niewypchnięte commity. Usunięcie spowoduje ich utratę.
    [few] { $count } worktree nie zostały usunięte, bo mają niezatwierdzone zmiany lub niewypchnięte commity. Usunięcie spowoduje ich utratę.
    [many] { $count } worktree nie zostało usuniętych, bo mają niezatwierdzone zmiany lub niewypchnięte commity. Usunięcie spowoduje ich utratę.
   *[other] { $count } worktree nie zostało usuniętych, bo mają niezatwierdzone zmiany lub niewypchnięte commity. Usunięcie spowoduje ich utratę.
}
dialogs-bulk-remove-done = Usunięto
dialogs-bulk-remove-run = Usuń { $count } worktree
dialogs-bulk-remove-running = Usuwanie… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Przenieść rozmowy z tego worktree do Gasho?
dialogs-end-outside-note = Zamyka Claude Code w tych rozmowach, otwartych poza Gasho (w Orca lub terminalu).
dialogs-end-outside-working = Zamyka Claude Code w tych rozmowach, otwartych poza Gasho (w Orca lub terminalu). Rozmowy, w których jeszcze trwa praca, zatrzymają się w jej trakcie.
dialogs-end-outside-kept = Rozmowy pozostaną na { $server }. Te, które chcesz kontynuować, możesz ponownie otworzyć w Gasho z poprzednich rozmów po lewej stronie kart.
dialogs-end-outside-run = Zamknij Claude Code
dialogs-end-outside-running = Zamykanie…
dialogs-end-outside-failed = Nie udało się zamknąć Claude Code
dialogs-end-outside-changed = Zmieniły się rozmowy lub to, czy trwa w nich praca. Sprawdź listę i ponownie naciśnij „Zamknij Claude Code”.
dialogs-end-outside-none-left = Poza Gasho nie ma już sesji do zakończenia.
dialogs-end-outside-no-server = Nie znaleziono serwera roboczego.
dialogs-end-outside-offline = Serwer roboczy jest offline.
dialogs-end-outside-old = Ten serwer roboczy nie może kończyć sesji poza Gasho.

## Forking a session

dialogs-fork-title = Fork sesji
dialogs-fork-note = Uruchamia w tym samym folderze nową sesję z dotychczasową rozmową. Z pierwotnej sesji nadal można korzystać.
dialogs-fork-name = Nazwa nowej sesji (widoczna też w oficjalnej aplikacji)
dialogs-fork-name-codex = Nazwa nowej sesji (widoczna też w Codex)
dialogs-fork-name-of = { $name } (fork)
dialogs-fork-name-empty = Podaj nazwę.
dialogs-fork-name-long = Nazwa może mieć do 60 znaków.
dialogs-fork-name-control = Nazwa nie może zawierać podziałów wiersza ani znaków sterujących.
dialogs-fork-account-own = { $name } (jak w pierwotnej sesji)
dialogs-fork-run = Utwórz fork
dialogs-fork-running = Uruchamianie…
dialogs-fork-failed = Nie udało się utworzyć forka sesji.
dialogs-fork-opened = Fork sesji jest otwarty.

## Renaming a session

dialogs-session-rename-claude = Zmienia nazwę w Gasho i oficjalnej aplikacji. Claude Code dowie się o tym przez /rename (jeśli pracuje, to po zakończeniu pracy).
dialogs-session-rename-codex = Zmienia nazwę w Gasho i Codex.
dialogs-session-rename-antigravity = Zmienia nazwę w Gasho. Tytuł rozmowy w Antigravity pozostaje bez zmian.
dialogs-session-rename-qwen = Zmienia nazwę w Gasho. Tytuł rozmowy w Qwen Code pozostaje bez zmian.
dialogs-session-renamed = Zmieniono nazwę.
dialogs-session-not-renamed = Nie udało się zmienić nazwy.

## Deleting a session

dialogs-session-remove-title = Usunąć tę sesję?
dialogs-session-remove-does = Usuwa „{ $name }” z listy Gasho.
dialogs-session-remove-does-claude = Zamyka Claude Code w „{ $name }” i usuwa tę sesję z listy Gasho.
dialogs-session-remove-stops = { " " }Sesja zatrzyma się w trakcie pracy.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } wiadomość czekająca na wysłanie nie zostanie wysłana.
    [few] { " " }{ $count } wiadomości czekające na wysłanie nie zostaną wysłane.
    [many] { " " }{ $count } wiadomości czekających na wysłanie nie zostanie wysłanych.
   *[other] { " " }{ $count } wiadomości czekających na wysłanie nie zostanie wysłanych.
}
dialogs-session-remove-kept = Rozmowa pozostanie na { $server }. Można ją ponownie otworzyć z poprzednich rozmów po lewej stronie kart.
dialogs-session-remove-kept-terminal = Rozmowa pozostanie na { $server }. Można ją ponownie otworzyć w terminalu poleceniem { $command }.
dialogs-session-remove-kept-codex = Rozmowa pozostanie w Codex. Można ją otworzyć na { $server } poleceniem codex resume.
dialogs-session-remove-kept-agent = Rozmowa pozostanie w { $agent } na { $server }. Można ją ponownie otworzyć z poprzednich rozmów po lewej stronie kart (bez wysłanych obrazów).

## The menus a right click opens

dialogs-menu-rename = Zmień nazwę…
dialogs-menu-delete = Usuń…
dialogs-menu-unregister = Usuń z listy…
dialogs-menu-unregister-named = Usuń { $name } z listy…
dialogs-menu-worktrees = Zaznaczono { $count } worktree
dialogs-menu-worktrees-kept = Żadnego z zaznaczonych worktree nie można usunąć.
dialogs-menu-fork = Utwórz fork…
dialogs-menu-pin = Przypnij kartę
dialogs-menu-unpin = Odepnij kartę
dialogs-menu-account-add = Dodaj na { $server }
dialogs-menu-account-add-old = Wymaga aktualizacji gasho-daemon
dialogs-menu-account-default = Ustaw domyślne dla { $provider }
dialogs-menu-account-cvp = CVP włączone
dialogs-menu-account-cvp-note = Pokazuje „CVP” obok nazwy modelu w sesjach Opus, Sonnet i Mythos
dialogs-menu-account-remove = Usuń…
dialogs-menu-account-logout = Wyloguj…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Potwierdzenie
dialogs-plugin-button-yes = Kontynuuj
