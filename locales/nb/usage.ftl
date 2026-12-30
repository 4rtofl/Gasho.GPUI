# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 timer
usage-week = Ukentlig
usage-model-week = { $model } ukentlig
usage-limit = Grense
usage-span-minutes = { $count } min
usage-span-hours = { $count ->
    [one] { $count } time
   *[other] { $count } timer
}
usage-span-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dager
}

## The limits' names where there is room

usage-five-hour-limit = 5-timersgrense
usage-week-limit = Ukentlig grense
usage-week-limit-all = Ukentlig grense (alle modeller)
usage-week-limit-of = Ukentlig grense ({ $name })
usage-five-hour-limit-of = 5-timersgrense ({ $name })
usage-plan-limit = Bruksgrense
usage-span-limit = Grense ({ $span })
usage-span-limit-of = Grense ({ $span }, { $name })

## When a limit starts again

usage-reset-done = Nullstilt
usage-reset-at = Nullstilles kl. { $time }
usage-reset-on = Nullstilles { $weekday } { $date } kl. { $time }
usage-reset-in = om { $time }
usage-reset-until = til { $time }
usage-week-day = Nå: dag { $day } av 7

## The footer

usage-reconnecting = Kobler til på nytt …
usage-connected-tip = Tilkoblet Gasho-serveren
usage-reconnecting-tip = Kobler til Gasho-serveren på nytt
usage-context = Kontekst
usage-machine-memory = { $machine }: minne
usage-memory-unsupported = Støttes ikke

## The details the footer opens on

usage-memory-of = Minne på { $machine }
usage-context-tokens = { $used } / { $size } tokener
usage-from-reply = Fra det siste svaret ({ $when })
usage-from-claude = Lest fra Claude.ai ({ $when })
usage-from-agy = Lest fra agy usage ({ $when })
usage-from-codex = Mottatt fra Codex ({ $when })
usage-from-codex-plan = Mottatt fra Codex, { $plan }-abonnement ({ $when })
usage-offline = Arbeidsserveren er frakoblet. Viser de siste verdiene som ble mottatt.
usage-reading = Leser bruksgrensene …
usage-reading-models = Leser den ukentlige grensen for hver modell …
usage-none-yet = Med et Claude.ai-abonnement vises bruksgrensene etter det første svaret.
usage-no-plan = Claude Code på denne arbeidsserveren bruker ikke et Claude.ai-abonnement, så det finnes ingen bruksgrenser.
usage-models-by-login = Den ukentlige grensen for hver modell kan ikke leses med Claude Code-innloggingen på denne arbeidsserveren.
usage-models-outdated = gasho-daemon på denne arbeidsserveren er for gammel til å lese den ukentlige grensen for hver modell.
usage-models-not-shown = { $problem } Den ukentlige grensen for hver modell kan ikke vises.
usage-read-again = Prøv igjen

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Det har ikke vært mulig å skrive til databasen (hub.db) på { $since } (mislyktes sist { $last }). Sidene oppdateres fortsatt, og du kan fortsette å jobbe, men hendelser, varsler og handlinger i denne perioden registreres ikke. Sjekk den ledige diskplassen på maskinen til Gasho-serveren, og om det går an å skrive til hub.db. { $error }
