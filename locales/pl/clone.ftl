# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Uruchom nową sesję
clone-launch-note = Uruchamia sesję na serwerze roboczym. Można do niej pisać z Gasho.
clone-launch-note-claude = Uruchamia { $command } na serwerze roboczym. Do sesji można pisać z Gasho i korzystać z niej w oficjalnej aplikacji.
clone-launch-no-server = Żaden serwer roboczy nie może uruchomić sesji. Potrzebny jest serwer roboczy, który jest połączony i może otwierać terminale dla sesji (zobacz wiersz o terminalach w gasho-daemon doctor).
clone-launch-server = Serwer roboczy
clone-launch-name = Nazwa (opcjonalnie)
clone-launch-name-claude = Nazwa w oficjalnej aplikacji (opcjonalnie)
clone-launch-name-by-codex = Domyślnie nadaje ją Codex
clone-launch-name-by-message = Domyślnie z pierwszej wiadomości
clone-launch-name-example = Przykład: analiza Boberta
clone-launch-agent = Agent
clone-launch-account-default = { $name } (domyślne)
clone-launch-other-folder = Podaj inny folder…
clone-launch-folder-example = /home/rg/repos/… (ścieżka bezwzględna)
clone-launch-folders-note = Na liście są foldery, którym ufa Claude Code, oraz ich foldery nadrzędne. Jeśli Claude Code jeszcze nie ufa folderowi, przed uruchomieniem sesji pojawi się pytanie, czy mu zaufać.
clone-launch-folders-note-old = Na liście są foldery, którym Claude Code już ufa. Aby użyć innego folderu, uruchom w nim raz claude w terminalu i mu zaufaj.
clone-launch-start = Uruchom
clone-launch-starting = Uruchamianie… (do 30 sekund)
clone-launch-started = Sesja została uruchomiona.
clone-launch-open = Otwórz sesję

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Aby tworzyć foldery i klonować repozytoria, zaktualizuj gasho-daemon na { $server } do wersji 0.10.0 lub nowszej.
clone-launch-new-folder = Nowy folder
clone-launch-from-github = Sklonuj z GitHub
clone-launch-new-folder-name = Nazwa folderu do utworzenia w wybranym folderze
clone-launch-make = Utwórz
clone-launch-making = Tworzenie…
clone-launch-made = Utworzono i wybrano folder
clone-launch-not-made = Nie udało się utworzyć folderu.
clone-launch-repo = Repozytorium (owner/name lub adres URL z GitHub)
clone-launch-repo-example = Przykład: owner/repo
clone-launch-clone-name = Nazwa folderu (opcjonalnie; jeśli puste, nazwa repozytorium)
clone-launch-clone-name-empty = Podaj nazwę folderu, do którego chcesz klonować.
clone-launch-clone-note = Uruchamia { $command } w GitHub CLI na { $server }. Wymaga zalogowania w gh. Klonowanie dużych repozytoriów trwa kilka minut.
clone-launch-clone = Sklonuj
clone-launch-cloning = Klonowanie…
clone-launch-cloned = Sklonowano { $repo }
clone-launch-pick-made = Użyj tego folderu

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code jeszcze nie ufa temu folderowi
clone-trust-note = Jeśli mu zaufasz, Claude Code będzie móc odczytywać i zapisywać pliki w tym folderze oraz uruchamiać polecenia. Będą też używane ustawienia z folderu (na przykład uprawnienia i hooki z .claude/settings.json). Ufaj tylko własnym plikom i repozytoriom, które dobrze znasz. Claude Code zapamięta ten wybór i nie zapyta ponownie.
clone-trust-warnings = Ostrzeżenia od Claude Code
clone-trust-mcp = Jeśli plik .mcp.json w folderze zawiera serwery MCP, Gasho ich nie włączy (sesja uruchomi się bez nich).
clone-trust-start = Zaufaj i uruchom

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Podaj nazwę folderu.
clone-folder-name-spaces = Nazwa folderu nie może zaczynać się ani kończyć spacją.
clone-folder-name-reserved = Nie można użyć tej nazwy.
clone-folder-name-slash = Nazwa folderu nie może zawierać znaku /.
clone-folder-name-control = Nazwa folderu nie może zawierać podziałów wiersza ani znaków sterujących.
clone-folder-name-dash = Nazwa nie może zaczynać się od „-”.
clone-folder-name-long = Nazwa folderu jest za długa.
clone-repo-empty = Podaj repozytorium do sklonowania.
clone-repo-long = Nazwa repozytorium lub jego adres URL są za długie.
clone-repo-form = Podaj repozytorium jako „owner/name” lub jego adres URL z GitHub.
clone-parent-empty = Podaj folder, w którym ma powstać klon.
clone-parent-not-absolute = Podaj ścieżkę bezwzględną folderu, w którym ma powstać klon.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Repozytorium do sklonowania (owner/name lub URL)
clone-search-place = Znajdź folder lub wpisz ścieżkę od /
clone-search-name = Nazwa folderu
clone-step-repo = Repozytorium
clone-step-place = Lokalizacja
clone-step-name = Nazwa
clone-step-clone = Klonowanie
clone-status-cloning = Klonowanie
clone-status-registering = Dodawanie do paska bocznego
clone-status-done = Ukończono
clone-status-not-registered = Nie udało się dodać

## Its list where no working server can clone

clone-no-server = Żaden serwer roboczy nie może klonować
clone-no-server-note = Potrzebny jest połączony serwer roboczy z gasho-daemon w wersji 0.10.0 lub nowszej.
clone-servers = Serwery robocze
clone-server-old = gasho-daemon jest starszy niż 0.10.0

## Its list of the repositories

clone-repos-mine = Twoje repozytoria w GitHub
clone-repos-loading = Wczytywanie
clone-repos-matching = Pasujące repozytoria
clone-repos-no-match = Brak pasujących repozytoriów. Wpisz owner/name lub adres URL, aby od razu sklonować repozytorium.
clone-repos-failed = Nie udało się pobrać Twoich repozytoriów
clone-repos-failed-hint = Wpisz owner/name lub adres URL, aby od razu sklonować repozytorium.
clone-repo-typed = Klonuje dokładnie to, co wpisano

## Its list of the folders to clone into

clone-place-typed = Wpisany folder
clone-place-repos = { $count ->
    [one] Zawiera { $count } dodane repozytorium
    [few] Zawiera { $count } dodane repozytoria
    [many] Zawiera { $count } dodanych repozytoriów
   *[other] Zawiera { $count } dodanych repozytoriów
}
clone-place-holder = { $count ->
    [one] Zawiera { $count } zaufany folder
    [few] Zawiera { $count } zaufane foldery
    [many] Zawiera { $count } zaufanych folderów
   *[other] Zawiera { $count } zaufanych folderów
}
clone-place-trusted = Claude Code ufa temu folderowi
clone-place-no-match = Brak pasujących folderów. Wpisz ścieżkę zaczynającą się od /, aby klonować do tego folderu.
clone-place-server-offline = Offline, więc nie można teraz klonować
clone-place-server-old = Nie można teraz klonować: gasho-daemon jest starszy niż 0.10.0

## Its folder's name

clone-name-at = Miejsce klonowania
clone-name-does = Klonuje { $repo } na { $server }
clone-name-taken = Ten folder już istnieje. Użyj innej nazwy.
clone-name-server-offline = Nie można teraz klonować na { $server }, bo jest offline. Wybierz inną lokalizację.
clone-name-server-old = Nie można teraz klonować na { $server }, bo tamtejszy gasho-daemon jest starszy niż 0.10.0. Wybierz inną lokalizację.

## The clone as it goes, and how it ended

clone-stage-register = Dodanie do paska bocznego
clone-stage-wait = Klonowanie dużych repozytoriów może potrwać do 10 minut. Do zakończenia nie można zamknąć tego okna.
clone-done-start = Uruchom tutaj sesję
clone-failed = Nie udało się sklonować
clone-failed-unknown = Nie udało się sklonować.
clone-failed-again = Wybierz inne repozytorium
clone-not-registered = Sklonowano, ale nie udało się dodać
clone-not-registered-unknown = Przyczyna jest nieznana.
clone-not-registered-again = Spróbuj dodać ponownie

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Nie wiadomo, czy klonowanie się udało
clone-lost-cloning-hub = Podczas klonowania utracono połączenie z serwerem Gasho. Klonowanie może nadal trwać na serwerze roboczym.
clone-lost-cloning-server = Podczas klonowania serwer roboczy utracił połączenie z serwerem Gasho. Klonowanie może tam nadal trwać.
clone-lost-cloning-hint = Ten folder pojawi się po zakończeniu klonowania. { $register }
clone-lost-cloning-server-hint = Ten folder pojawi się po zakończeniu klonowania. Poczekaj, aż serwer roboczy znów się połączy. { $register }
clone-lost-registering = Sklonowano, ale nie wiadomo, czy udało się dodać
clone-lost-registering-hub = Podczas dodawania utracono połączenie z serwerem Gasho.
clone-lost-registering-server = Podczas dodawania serwer roboczy utracił połączenie z serwerem Gasho.
clone-lost-registering-hint = Nie ma go na liście na pasku bocznym? { $register }
clone-lost-registering-server-hint = Serwer roboczy znów jest połączony, a na liście na pasku bocznym nadal go nie ma? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Utworzono folder: { $path }
clone-left-folder-not-made = Nie udało się utworzyć folderu: { $why }
clone-left-cloned = Sklonowano do { $path }
clone-left-not-cloned = Nie udało się sklonować: { $why }
clone-left-needs-trust = Claude Code pyta, czy zaufać folderowi. Uruchom sesję ponownie, aby odpowiedzieć.

## The panel that adds a repository, beside the worktrees' title

clone-add = Dodaj repozytorium
clone-add-search = Szukaj lub wpisz ścieżkę od /
clone-add-from-github = Sklonuj z GitHub…
clone-add-offered = Repozytoria do dodania
clone-add-typed = Wpisany folder
clone-add-unreadable = Repozytoria, których nie można odczytać
clone-add-unregister = Usuń z listy
clone-add-done = Dodano
clone-add-start = Uruchom sesję
clone-add-registered = Już dodane
clone-add-failed = Nie udało się dodać.
clone-add-refused = Dodawanie { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = Nie ma serwerów roboczych.
clone-add-none-connected = Żaden serwer roboczy nie jest połączony.
clone-add-server-offline = { $server } jest offline. Repozytoria będzie można dodać po ponownym połączeniu.
clone-add-server-old = gasho-daemon na { $server } jest za stary, aby dodawać repozytoria. Zaktualizuj gasho-daemon.
clone-add-offers-old = gasho-daemon na { $server } jest za stary, aby podpowiadać repozytoria. Zaktualizuj gasho-daemon, aby zobaczyć propozycje.
clone-add-no-match =
    Brak pasujących repozytoriów.
    Wpisz ścieżkę zaczynającą się od /, aby dodać folder spoza listy.
clone-add-none-trusted =
    W folderach, którym ufa Claude Code, nie ma repozytoriów Git.
    Wpisz ścieżkę zaczynającą się od /, aby dodać inny folder.
clone-add-all-registered =
    Wszystkie znalezione repozytoria są już dodane.
    Wpisz ścieżkę zaczynającą się od /, aby dodać inny folder.

## The sidebar's list while it is empty

clone-add-none-yet = Nie ma jeszcze repozytoriów.
clone-add-none-shown = Brak repozytoriów do wyświetlenia.
