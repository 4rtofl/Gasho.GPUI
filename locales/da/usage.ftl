# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 timer
usage-week = Uge
usage-model-week = Uge ({ $model })
usage-limit = Grænse
usage-span-minutes = { $count } min.
usage-span-hours = { $count ->
    [one] { $count } time
   *[other] { $count } timer
}
usage-span-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dage
}

## The limits' names where there is room

usage-five-hour-limit = 5-timersgrænse
usage-week-limit = Ugegrænse
usage-week-limit-all = Ugegrænse (alle modeller)
usage-week-limit-of = Ugegrænse ({ $name })
usage-five-hour-limit-of = 5-timersgrænse ({ $name })
usage-plan-limit = Forbrugsgrænse
usage-span-limit = Grænse for { $span }
usage-span-limit-of = Grænse for { $span } ({ $name })

## When a limit starts again

usage-reset-done = Nulstillet
usage-reset-at = Nulstilles kl. { $time }
usage-reset-on = Nulstilles { $weekday } { $date } kl. { $time }
usage-reset-in = om { $time }
usage-reset-until = til { $time }
usage-week-day = Nu: dag { $day } af 7

## The footer

usage-reconnecting = Genopretter forbindelse…
usage-connected-tip = Forbundet til Gasho-serveren
usage-reconnecting-tip = Genopretter forbindelsen til Gasho-serveren
usage-context = Kontekst
usage-machine-memory = { $machine }: hukommelse
usage-memory-unsupported = Ikke understøttet

## The details the footer opens on

usage-memory-of = Hukommelse på { $machine }
usage-context-tokens = { $used } / { $size } tokens
usage-from-reply = Fra det seneste svar ({ $when })
usage-from-claude = Læst fra Claude.ai ({ $when })
usage-from-agy = Læst fra agy usage ({ $when })
usage-from-codex = Modtaget fra Codex ({ $when })
usage-from-codex-plan = Modtaget fra Codex, { $plan }-abonnement ({ $when })
usage-offline = Arbejdsserveren er offline. Viser de senest modtagne værdier.
usage-reading = Læser forbrugsgrænserne…
usage-reading-models = Læser ugegrænsen for hver model…
usage-none-yet = Med et Claude.ai-abonnement vises forbrugsgrænserne efter det første svar.
usage-no-plan = Claude Code på denne arbejdsserver bruger ikke et Claude.ai-abonnement, så der er ingen forbrugsgrænser.
usage-models-by-login = Ugegrænsen for hver model kan ikke læses med det Claude Code-login, som denne arbejdsserver bruger.
usage-models-outdated = gasho-daemon på denne arbejdsserver er for gammel til at læse ugegrænsen for hver model.
usage-models-not-shown = { $problem } Ugegrænsen for hver model kan ikke vises.
usage-read-again = Prøv igen

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Der har ikke kunnet skrives til databasen (hub.db) i { $since } (seneste fejl: { $last }). Siderne opdateres stadig, og du kan arbejde videre, men hændelser, notifikationer og handlinger i den tid bliver ikke registreret. Tjek på Gasho-serverens maskine, om der er ledig diskplads, og om der kan skrives til hub.db. { $error }
