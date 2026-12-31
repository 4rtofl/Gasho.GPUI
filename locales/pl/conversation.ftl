# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count ->
    [one] { $count } wywołanie narzędzia
    [few] { $count } wywołania narzędzia
    [many] { $count } wywołań narzędzia
   *[other] { $count } wywołań narzędzia
}
conversation-tool-input = Dane wejściowe
conversation-tool-result = { $count ->
    [one] Wynik ({ $count } znak)
    [few] Wynik ({ $count } znaki)
    [many] Wynik ({ $count } znaków)
   *[other] Wynik ({ $count } znaków)
}
conversation-tool-error = { $count ->
    [one] Błąd ({ $count } znak)
    [few] Błąd ({ $count } znaki)
    [many] Błąd ({ $count } znaków)
   *[other] Błąd ({ $count } znaków)
}
conversation-tool-result-label = Wynik
conversation-tool-no-result = (Jeszcze brak)
conversation-tool-no-output = (Brak danych wyjściowych)
conversation-tool-failed = Błąd
conversation-tools-failed = { $count ->
    [one] { $count } błąd
    [few] { $count } błędy
    [many] { $count } błędów
   *[other] { $count } błędów
}
conversation-subagent = Subagent
conversation-copy = Kopiuj
conversation-copied = Skopiowano

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Serwer roboczy „{ $server }” jest offline. Reszta wczyta się po ponownym połączeniu.
conversation-not-loaded = Nie udało się wczytać rozmowy: { $error }
conversation-empty = Nie ma jeszcze wiadomości
conversation-loading-older = Wczytywanie wcześniejszych wiadomości…

## Lines of the conversation

conversation-unreadable = Nie można wyświetlić tego wiersza
conversation-interrupted = Przerwano
conversation-summarized = Podsumowano rozmowę
conversation-link-disabled = Link wyłączono ze względów bezpieczeństwa

## What the person sent

conversation-sent = Wysłane wiadomości
conversation-image = Obraz
conversation-pending-command = Czeka na wykonanie (po zakończeniu pracy)
conversation-pending-running = Wykonywanie…
conversation-pending-message = Czeka na wysłanie (po zakończeniu pracy)
conversation-pending-step = Czeka na wysłanie (po bieżącym kroku)

## Files and images

conversation-press-to-show = { $name } (kliknij, aby wyświetlić)
conversation-press-to-save = { $name } (kliknij, aby zapisać)
conversation-press-to-enlarge = { $name } (kliknij, aby powiększyć)
conversation-files-offline = Serwer roboczy jest offline, więc nie można zapisywać plików.
conversation-media-offline = Serwer roboczy jest offline, więc nie można wyświetlać obrazów i filmów.
conversation-media-files-offline = Serwer roboczy jest offline, więc nie można wyświetlać obrazów i filmów ani zapisywać plików.
conversation-files-not-sent = Nie udało się wysłać: { $error }
conversation-no-reason = (nie zapisano przyczyny)
conversation-image-named = Obraz: { $name }
conversation-image-unsupported = { $name }: tego formatu nie można wyświetlić ({ $type })
conversation-image-missing = { $name }: nie można wyświetlić (plik mógł zostać usunięty lub przeniesiony)
conversation-type-unknown = nieznany typ

## An image over the whole window

conversation-viewer-previous = Poprzedni (←)
conversation-viewer-next = Następny (→)
conversation-viewer-unsupported = Tego formatu nie można wyświetlić ({ $type })
conversation-viewer-missing = Nie można wyświetlić (plik mógł zostać usunięty lub przeniesiony)
conversation-viewer-unreadable = Nie udało się odczytać obrazu. Plik mógł zniknąć albo serwer roboczy nie jest połączony.
conversation-viewer-scale = Powiększenie
conversation-viewer-fit = Dopasuj
conversation-viewer-fit-tip = Dopasuj cały obraz do widoku
conversation-subtasks = Zlecona praca
conversation-subtask-open = Otwórz
conversation-subtask-stop = Zatrzymaj
conversation-subtask-stopping = Zatrzymywanie…
conversation-subtask-stop-tip = Przerywa tę pracę. Rozmowa pozostaje i można ją później otworzyć
conversation-subtask-not-stopped = Nie udało się zatrzymać
conversation-subtask-full = Otwórz na pełnym ekranie
conversation-subtasks-given = Zlecone zadania: { $count }
conversation-subtask-working = Pracuje
conversation-subtask-done = Ukończono
conversation-subtask-stopped = Zatrzymano
conversation-subtask-unfinished = Nie ukończono
conversation-subtask-not-started = Nie udało się uruchomić: { $error }
conversation-subtasks-used = Agenci, którym zlecono pracę
conversation-subtasks-more = Jeszcze { $count }
