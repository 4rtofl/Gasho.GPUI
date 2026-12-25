# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Nowy czat
chat-today = Dzisiaj
chat-yesterday = Wczoraj
chat-earlier = Wcześniej
chat-none = Nie ma jeszcze czatów.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Wbudowany ekran Just Chat jest niedostępny.
chat-connecting = Oczekiwanie na połączenie z serwerem Gasho…
chat-missing = Nie można znaleźć tego czatu. Został usunięty albo jego serwer roboczy jest offline.

## The first screen of a new chat

chat-start-with = Czat z { $agent }
chat-starting = Uruchamianie…
chat-runs-on = Działa na { $server } ·{ " " }
chat-change-server = Zmień w ustawieniach

## The chat open

chat-saving-name = Zapisywanie…
chat-rename-tip = Zmień nazwę
chat-delete-ends = Zakończy to także sesję.
chat-offline = { $server } jest offline. Po ponownym połączeniu można kontynuować rozmowę od tego miejsca.
chat-not-started = Sesja tego czatu nie została jeszcze uruchomiona.
chat-start = Uruchom
chat-not-reopened = Nie udało się ponownie otworzyć rozmowy z tego czatu.
chat-open-again = Spróbuj ponownie
chat-start-another = Rozpocznij nowy czat
chat-waiting-session = Oczekiwanie na sesję…
chat-reopening = Ponowne otwieranie rozmowy…
chat-keep-session = Zapisz sesję na liście

## Why no chat can be started

chat-server-outdated = gasho-daemon na { $server } nie może uruchamiać czatów. Zaktualizuj gasho-daemon.
chat-server-part-stopped = Na { $server } nie działa Just Chat.
chat-open-plugins = Otwórz ekran „Wtyczki”
chat-server-cannot = Na tym serwerze roboczym nie można uruchamiać czatów.
chat-no-server = Żaden serwer roboczy nie może uruchomić czatu. Zaktualizuj gasho-daemon do wersji obsługującej czaty.
chat-daemon-cannot = Ten gasho-daemon nie może uruchamiać czatów.
chat-part-stopped = Część Just Chat przeznaczona dla gasho-daemon nie działa.
chat-agent-outdated = gasho-daemon na tym serwerze roboczym nie może uruchomić tego agenta.
chat-agent-not-installed = Nie zainstalowano na tym serwerze roboczym.
chat-agent-logged-out = Trzeba się zalogować.
chat-agent-cannot = Nie można uruchomić na tym serwerze roboczym.
chat-agent-no-chats = gasho-daemon na tym serwerze roboczym nie obsługuje czatów z tym agentem.

## What went wrong

chat-unknown-reason = Przyczyna jest nieznana.
chat-no-session-id = Nie otrzymano identyfikatora sesji.
chat-session-missing = Nie można znaleźć wznowionej sesji.
chat-session-ended = Sesja czatu została zakończona.
chat-session-not-ended = Nie udało się zakończyć sesji: { $error }
chat-session-not-kept = Nie udało się zapisać sesji na liście czatów: { $error }
chat-launched-not-kept = Sesja została uruchomiona, ale nie udało się zapisać jej na liście czatów: { $error }
chat-resumed-not-kept = Rozmowa została wznowiona, ale nie udało się zapisać jej na liście czatów: { $error }
chat-setting-not-kept = Nie udało się zapisać: { $why }
chat-value-not-saved = Nie udało się zapisać wartości.
chat-answer-unread = Nie udało się odczytać odpowiedzi Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Utworzenie czatu
chat-log-attach = Zapisanie sesji czatu
chat-log-rename = Zmiana nazwy czatu
chat-log-delete = Usunięcie czatu

## Just Chat's settings

chat-settings-server = Serwer roboczy
chat-settings-server-note = Nowe czaty uruchamiają się na tym serwerze roboczym. Istniejące czaty nadal działają na serwerze roboczym, na którym powstały.
chat-settings-offline = { $server } (offline)
