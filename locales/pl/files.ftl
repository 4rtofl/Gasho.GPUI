# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Pliki
files-new = Nowy plik
files-new-tip = Utwórz nowy plik w tym folderze
files-edit = Edytuj
files-edit-tip = Edytuj ten plik
files-edit-read-only = Nie można zapisywać w tym pliku (tylko do odczytu)
files-stop-editing = Anuluj
files-save-tip = Zapisz (Ctrl+S, ⌘S)

## A new file

files-new-name = Nazwa nowego pliku (powstanie w tym folderze)
files-create = Utwórz
files-creating = Tworzenie…
files-not-created = Nie udało się utworzyć pliku.
files-name-missing = Podaj nazwę pliku.
files-name-spaces = Nazwa pliku nie może zaczynać się ani kończyć spacją.
files-name-not-allowed = Nie można użyć tej nazwy.
files-name-slash = Nazwa nie może zawierać znaku /. Aby utworzyć plik w innym folderze, najpierw otwórz ten folder.
files-name-control = Nazwa pliku nie może zawierać podziałów wiersza ani znaków sterujących.
files-name-long = Nazwa pliku jest za długa.

## The files of a folder

files-empty-folder = Ten folder jest pusty.
files-truncated = { $count ->
    [one] Wyświetlono { $count } pierwszą pozycję według nazwy.
    [few] Wyświetlono { $count } pierwsze pozycje według nazwy.
    [many] Wyświetlono { $count } pierwszych pozycji według nazwy.
   *[other] Wyświetlono { $count } pierwszych pozycji według nazwy.
}
files-read-at = Wczytano o { $time }
files-outside = Poza folderem
files-outside-tip = Nie można otwierać linków prowadzących poza folder sesji.
files-broken-link = Uszkodzony link
files-cannot-open = Nie można otworzyć
files-unsaved = Niezapisany

## A file

files-changed = Zmieniono { $time }
files-lines = { $count ->
    [one] { $count } wiersz
    [few] { $count } wiersze
    [many] { $count } wierszy
   *[other] { $count } wierszy
}
files-crlf = Podziały wierszy w tym pliku to CRLF. Pozostaną takie po zapisaniu.
files-read-only = Tylko do odczytu
files-unsaved-changes = Niezapisane zmiany
files-saved = Zapisano ({ $time })
files-view = Podgląd
files-source = Tekst
files-wrap = Zawijaj
files-wrap-tip = Zawijaj długie wiersze
files-too-large = Ten plik jest za duży, aby go wyświetlić ({ $size }). Tekst może mieć do 1 MB, a obrazy do 5 MB.
files-not-text = To nie jest plik tekstowy (jest binarny albo ma kodowanie inne niż UTF-8), więc nie jest wyświetlany.
files-empty-file = Ten plik jest pusty.
files-encoding-auto = Automatycznie
files-view-only = Tylko podgląd
files-view-only-tip = Edytować i zapisywać można tylko pliki, które poprawnie odczytują się jako UTF-8
files-crlf-view-only = Ten plik ma końce wierszy CRLF.
files-loading = Wczytywanie…
files-line-too-long = Jeden z wierszy jest zbyt długi, więc tekst nie jest wyświetlany. Jeśli kodowanie jest błędne, wybierz inne w polu powyżej.
files-not-text-in-encoding = Pliku nie da się odczytać jako tekstu, więc nie jest wyświetlany. Spróbuj wybrać inne kodowanie w polu powyżej.

## Saving a file

files-not-saved = Nie udało się zapisać pliku.
files-conflict = Ten plik zmienił się od rozpoczęcia edycji (mógł go zmienić Claude). Jeśli go nadpiszesz, te zmiany przepadną.
files-conflict-refused = Pliku nie zapisano. Zmienił się od rozpoczęcia edycji (mógł go zmienić Claude). Jeśli go nadpiszesz, te zmiany przepadną.
files-overwrite = Nadpisz
files-discard-and-reload = Odrzuć swoje zmiany i wczytaj ponownie
files-discard-and-reload-question = Odrzucić swoje zmiany i wczytać plik w obecnej postaci?
files-discard-question = Odrzucić niezapisane zmiany i zakończyć edycję?
files-leave-title = Opuścić witrynę?
files-leave-detail = Wprowadzone zmiany mogą nie zostać zapisane.
files-leave = Opuść
files-view-not-kept = Nie udało się zapisać sposobu wyświetlania plików. { $error }

## A picture

files-image-loading = Wczytywanie obrazu…
files-image-format = Nie można wyświetlać obrazów w tym formacie ({ $type }).
files-image-unreadable = Nie udało się odczytać danych obrazu.
files-image-not-decoded = Nie udało się zdekodować obrazu. { $error }
files-image-not-read = Nie udało się odczytać tego pliku jako obrazu, więc nie jest wyświetlany.
files-image-too-large = Ten obraz jest za duży, aby go wyświetlić ({ $size }). Obrazy mogą mieć do 5 MB.
files-image-previous = Poprzedni obraz (←)
files-image-next = Następny obraz (→)
files-image-scale = Powiększenie
files-image-fit = Dopasuj
files-image-fit-tip = Przywróć rozmiar, w którym widać cały obraz

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Wróć do sesji
files-panel-width-not-kept = Nie udało się zapisać szerokości panelu. { $error }
files-session-not-found = Nie można znaleźć tej sesji. Zakończyła się albo gasho-daemon na { $name } nie jest połączony.
files-session-not-found-unnamed = Nie można znaleźć tej sesji. Zakończyła się albo gasho-daemon na tym serwerze roboczym nie jest połączony.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = Zakończ powłokę
files-terminal-opening = Otwieranie…
files-terminal-reopen = Otwórz ponownie
files-terminal-reconnecting = Ponowne łączenie z serwerem Gasho…
files-terminal-exited = Powłoka zakończyła działanie.
files-terminal-exited-code = Powłoka zakończyła działanie (kod wyjścia { $code }).
files-terminal-exited-error = Terminal zakończył działanie: { $error }
files-terminal-not-opened = Nie udało się otworzyć terminala.
files-terminal-hub-old = Ten gasho-hub nie obsługuje terminali. Zaktualizuj gasho-hub.
files-terminal-not-permitted = { $plugin } nie ma uprawnień do otwierania terminala (permissions w gasho-plugin.json).
files-terminal-server-unknown = Ten serwer roboczy jest nieznany.
files-terminal-daemon-old = gasho-daemon na tym serwerze roboczym jest za stary, aby otworzyć terminal. Zaktualizuj gasho-daemon.
files-terminal-no-session = Tej sesji nie ma na serwerze roboczym.
