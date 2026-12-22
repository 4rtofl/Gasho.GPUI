# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Konta
accounts-note = Konta na poszczególnych serwerach roboczych: Claude Code, Codex, Antigravity i połączenia API.
accounts-note-two-agents = Konta Claude Code i Codex na poszczególnych serwerach roboczych.
accounts-no-machines = Nie ma jeszcze serwerów roboczych.
accounts-awaiting-machines = Oczekiwanie na listę serwerów roboczych…
accounts-no-agents = Nie znaleziono Claude Code ani Codex.
accounts-agents-untold = Ten gasho-daemon nie podaje stanu swoich agentów.
accounts-daemon-too-old = Ten gasho-daemon nie obsługuje logowania ani przełączania kont na tym ekranie. Zaktualizuj go, aby korzystać z tych funkcji.
accounts-log-in-by-command = Aby się zalogować, uruchom to polecenie na serwerze roboczym.
accounts-none = Brak kont.
accounts-none-add = Brak kont. Dodaj konto przyciskiem +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = Połączenie API
accounts-how-claude = Zaloguj się w przeglądarce i wklej kod
accounts-how-codex = Wpisz kod urządzenia w przeglądarce
accounts-how-antigravity = Zaloguj się przez Google i wklej kod
accounts-how-api = Podaj adres URL, model i klucz API

## An account

accounts-home = Istniejące logowanie na tej maszynie
accounts-no-address = Konto o nieznanym adresie
accounts-this-one = bez nazwy
accounts-state-ready = Gotowe do użycia
accounts-state-logged-out = Nie zalogowano
accounts-state-unchecked = Nie udało się sprawdzić stanu
accounts-state-unknown = Stan nieznany
accounts-no-limits = To nie plan Claude.ai, więc nie ma limitów użycia
accounts-reading-usage = Wczytywanie danych o użyciu…

## The buttons of the list

accounts-add = Dodaj konto
accounts-log-in = Zaloguj się
accounts-log-out = Wyloguj
accounts-make-default = Ustaw jako domyślne

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] Trwa teraz { $count } tura Codex. Przełączenie uruchomi Codex ponownie i zatrzyma tę turę. Przełączyć mimo to?
    [few] Trwają teraz { $count } tury Codex. Przełączenie uruchomi Codex ponownie i zatrzyma te tury. Przełączyć mimo to?
    [many] Trwa teraz { $count } tur Codex. Przełączenie uruchomi Codex ponownie i zatrzyma te tury. Przełączyć mimo to?
   *[other] Trwa teraz { $count } tur Codex. Przełączenie uruchomi Codex ponownie i zatrzyma te tury. Przełączyć mimo to?
}
accounts-ask-log-out = Wylogować się z konta „{ $name }”?
accounts-ask-log-out-default = Wylogować się z konta „{ $name }”? To konto domyślne, więc domyślne stanie się znów istniejące logowanie na tej maszynie.
accounts-ask-log-out-of = Wylogować się z konta „{ $name }” ({ $provider })?
accounts-ask-log-out-in-use = Poniższe sesje korzystają z konta „{ $name }”. Po wylogowaniu nie będą mogły dalej z nim działać. Wylogować się mimo to?
accounts-ask-remove-api = Usunąć połączenie API „{ $name }”? Jego klucz zostanie usunięty także z tej maszyny.
accounts-ask-remove-api-in-use = Poniższe sesje korzystają z połączenia API „{ $name }”. Po jego usunięciu nie będą mogły dalej z nim działać. Usunąć mimo to?
accounts-switch-now = Zatrzymaj i przełącz
accounts-log-out-now = Wyloguj
accounts-remove-now = Usuń

## What was done, under the accounts

accounts-logged-in = Zalogowano.
accounts-logged-out = Wylogowano z konta „{ $name }”.
accounts-removed = Usunięto „{ $name }”.
accounts-added = Dodano „{ $name }”.
accounts-cvp-on = Włączono CVP dla konta „{ $name }”. W sesjach Opus, Sonnet i Mythos na tym koncie obok nazwy modelu widać „CVP”.
accounts-cvp-off = Wyłączono CVP dla konta „{ $name }”.
accounts-switched = Przełączono na konto „{ $name }”. Będą go używać nowe sesje.
accounts-switched-stopped = { $count ->
    [one] Przełączono na konto „{ $name }”. Zatrzymano { $count } turę Codex.
    [few] Przełączono na konto „{ $name }”. Zatrzymano { $count } tury Codex.
    [many] Przełączono na konto „{ $name }”. Zatrzymano { $count } tur Codex.
   *[other] Przełączono na konto „{ $name }”. Zatrzymano { $count } tur Codex.
}
accounts-default-set = „{ $name }” to teraz domyślne konto dla { $provider }. Będą go używać nowe sesje.
accounts-default-set-stopped = { $count ->
    [one] „{ $name }” to teraz domyślne konto dla { $provider }. Zatrzymano { $count } turę Codex.
    [few] „{ $name }” to teraz domyślne konto dla { $provider }. Zatrzymano { $count } tury Codex.
    [many] „{ $name }” to teraz domyślne konto dla { $provider }. Zatrzymano { $count } tur Codex.
   *[other] „{ $name }” to teraz domyślne konto dla { $provider }. Zatrzymano { $count } tur Codex.
}
accounts-failed = Nie udało się.

## A login under way

accounts-open-login-page = Otwórz stronę logowania
accounts-copy-url = Kopiuj URL
accounts-login-page = 1. Otwórz stronę logowania i zaloguj się.
accounts-login-enter-code = 2. Wpisz na stronie ten kod.
accounts-login-paste-code = 2. Wklej kod, który pojawi się na stronie po zalogowaniu.
accounts-code = Kod
accounts-send-code = Wyślij
accounts-login-waiting = Oczekiwanie na zakończenie logowania…
accounts-cancel-login = Anuluj

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Dodaj konto { $provider }
accounts-add-api-title = Zarejestruj połączenie API
accounts-add-saved-on = Zostanie zapisane na { $machine }
accounts-add-done = Dodano: { $detail }
accounts-step-page = Otwórz stronę logowania i zaloguj się
accounts-step-google = Zaloguj się na konto Google
accounts-step-enter-code = Wpisz na stronie ten kod
accounts-step-paste-code = Wklej kod, który pojawi się na stronie po zalogowaniu
accounts-step-paste-code-google = Wklej kod autoryzacji widoczny na stronie
accounts-step-wait = Poczekaj na zakończenie logowania
accounts-login-starting = Rozpoczynanie logowania…
accounts-login-again = Zacznij od nowa
accounts-login-not-started = Nie udało się rozpocząć logowania.
accounts-code-refused = Kod nie zadziałał.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = Adres URL API zgodnego z Anthropic
accounts-api-model = Nazwa modelu
accounts-api-context = Kontekst (opcjonalnie)
accounts-api-key = Klucz API
accounts-api-key-note = Zapisywany tylko na tym serwerze roboczym. Serwer Gasho go nie przechowuje.
accounts-api-key-show = Pokaż klucz
accounts-api-key-hide = Ukryj klucz
accounts-api-name-wrong = Nazwa musi mieć od 1 do { $max } znaków, bez znaków sterujących.
accounts-api-model-wrong = Nazwa modelu musi mieć od 1 do { $max } znaków, bez znaków sterujących.
accounts-api-context-wrong = Kontekst musi mieć od 1 do { $max } tokenów.
accounts-api-key-wrong = Klucz API musi być jednym wierszem o długości od 1 do { $max } bajtów, bez spacji i znaków sterujących.
accounts-api-url-wrong = Adres URL jest nieprawidłowy.
accounts-api-url-scheme = Adres URL musi zaczynać się od https:// lub http://.
accounts-api-url-login = Adres URL nie może zawierać nazwy użytkownika ani hasła.
accounts-api-url-far = Adres URL z http działa tylko dla tej maszyny, adresu prywatnego lub adresu Tailscale. W pozostałych przypadkach użyj https.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Przełącz konto
accounts-switch-about = Wstrzymuje tę sesję i wznawia tę samą rozmowę na wybranym koncie. Pamięć podręczna promptów przepada, więc następna odpowiedź potrwa dłużej i zużyje większą część limitu.
accounts-switch-about-paused = Ta sesja jest wstrzymana. Po wznowieniu będzie działać na wybranym koncie.
accounts-switch-current = Bieżące konto: { $name }
accounts-switch-run = Przełącz
accounts-switch-running = Przełączanie…
accounts-switch-failed = Nie udało się przełączyć konta.
accounts-switch-not-claude = Konto można przełączyć tylko w sesjach Claude Code.
accounts-switch-api-stays = Rozmowy działającej przez połączenie API nie można przełączyć na inne konto (aby jej treść nie trafiła do innej usługi).
accounts-switch-in-turn = Nie można przełączyć konta w trakcie tury. Zrób to, gdy sesja będzie gotowa na prompt.
accounts-switch-input-waits = Jeden z promptów czeka na swoją kolej. Przełącz konto, gdy zostanie wysłany, a sesja będzie gotowa na prompt.
accounts-switch-background = W tle trwa praca. Przełącz konto, gdy się zakończy lub gdy ją zatrzymasz.
accounts-switch-no-target = Nie ma konta, na które można się przełączyć. Zaloguj się na ekranie „Konta”.
