# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 h
usage-week = Tydzień
usage-model-week = { $model } (tydzień)
usage-limit = Limit
usage-span-minutes = { $count } min
usage-span-hours = { $count } h
usage-span-days = { $count ->
    [one] { $count } dzień
    [few] { $count } dni
    [many] { $count } dni
   *[other] { $count } dni
}

## The limits' names where there is room

usage-five-hour-limit = Limit 5-godzinny
usage-week-limit = Limit tygodniowy
usage-week-limit-all = Limit tygodniowy (wszystkie modele)
usage-week-limit-of = Limit tygodniowy ({ $name })
usage-five-hour-limit-of = Limit 5-godzinny ({ $name })
usage-plan-limit = Limit użycia
usage-span-limit = Limit ({ $span })
usage-span-limit-of = Limit ({ $span }, { $name })

## When a limit starts again

usage-reset-done = Zresetowano
usage-reset-at = Reset o { $time }
usage-reset-on = Reset: { $weekday }, { $date }, { $time }
usage-reset-in = za { $time }
usage-reset-until = do { $time }
usage-week-day = Teraz: dzień { $day } z 7

## The footer

usage-reconnecting = Ponowne łączenie…
usage-connected-tip = Połączono z serwerem Gasho
usage-reconnecting-tip = Ponowne łączenie z serwerem Gasho
usage-context = Kontekst
usage-machine-memory = Pamięć { $machine }
usage-memory-unsupported = Nieobsługiwane

## The details the footer opens on

usage-memory-of = Pamięć { $machine }
usage-context-tokens = { $used } / { $size } tokenów
usage-from-reply = Stan z ostatniej odpowiedzi ({ $when })
usage-from-claude = Odczytano z Claude.ai ({ $when })
usage-from-agy = Odczytano z agy usage ({ $when })
usage-from-codex = Otrzymano z Codex ({ $when })
usage-from-codex-plan = Otrzymano z Codex, plan { $plan } ({ $when })
usage-offline = Serwer roboczy jest offline. Wyświetlane są ostatnie otrzymane wartości.
usage-reading = Odczytywanie limitów użycia…
usage-reading-models = Odczytywanie limitów tygodniowych poszczególnych modeli…
usage-none-yet = W planie Claude.ai limity użycia pojawiają się po pierwszej odpowiedzi.
usage-no-plan = Claude Code na tym serwerze roboczym nie korzysta z planu Claude.ai, więc nie ma limitów użycia.
usage-models-by-login = Logowanie do Claude Code na tym serwerze roboczym nie pozwala odczytać limitów tygodniowych poszczególnych modeli.
usage-models-outdated = gasho-daemon na tym serwerze roboczym jest za stary, aby odczytać limity tygodniowe poszczególnych modeli.
usage-models-not-shown = { $problem } Nie można pokazać limitów tygodniowych poszczególnych modeli.
usage-read-again = Ponów

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Nie można zapisywać w bazie danych (hub.db). Trwa to { $since } (ostatni błąd: { $last }). Ekrany nadal się odświeżają i można dalej pracować, ale zdarzenia, powiadomienia i działania z tego czasu nie są rejestrowane. Sprawdź wolne miejsce na dysku maszyny serwera Gasho oraz to, czy można zapisywać w hub.db. { $error }
