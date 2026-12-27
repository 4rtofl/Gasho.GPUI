# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 uur
usage-week = week
usage-model-week = { $model } week
usage-limit = Limiet
usage-span-minutes = { $count } min
usage-span-hours = { $count } uur
usage-span-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dagen
}

## The limits' names where there is room

usage-five-hour-limit = 5-uurslimiet
usage-week-limit = Weeklimiet
usage-week-limit-all = Weeklimiet (alle modellen)
usage-week-limit-of = Weeklimiet ({ $name })
usage-five-hour-limit-of = 5-uurslimiet ({ $name })
usage-plan-limit = Gebruikslimiet
usage-span-limit = Limiet per { $span }
usage-span-limit-of = Limiet per { $span } ({ $name })

## When a limit starts again

usage-reset-done = Gereset
usage-reset-at = Reset om { $time }
usage-reset-on = Reset { $weekday } { $date } om { $time }
usage-reset-in = over { $time }
usage-reset-until = tot { $time }
usage-week-day = Nu: dag { $day } van 7

## The footer

usage-reconnecting = Opnieuw verbinden…
usage-connected-tip = Verbonden met de Gasho-server
usage-reconnecting-tip = Opnieuw verbinden met de Gasho-server
usage-context = Context
usage-machine-memory = Geheugen { $machine }
usage-memory-unsupported = Niet ondersteund

## The details the footer opens on

usage-memory-of = Geheugen van { $machine }
usage-context-tokens = { $used } / { $size } tokens
usage-from-reply = Stand bij het laatste antwoord ({ $when })
usage-from-claude = Opgehaald van Claude.ai ({ $when })
usage-from-agy = Opgehaald met agy usage ({ $when })
usage-from-codex = Ontvangen van Codex ({ $when })
usage-from-codex-plan = Ontvangen van Codex, abonnement { $plan } ({ $when })
usage-offline = De werkserver is offline. De laatst ontvangen waarden worden getoond.
usage-reading = De gebruikslimieten worden gelezen…
usage-reading-models = De weeklimiet van elk model wordt gelezen…
usage-none-yet = Met een Claude.ai-abonnement verschijnen de gebruikslimieten na het eerste antwoord.
usage-no-plan = Claude Code op deze werkserver gebruikt geen Claude.ai-abonnement, dus er zijn geen gebruikslimieten.
usage-models-by-login = Met de Claude Code-login van deze werkserver kan de weeklimiet van elk model niet worden gelezen.
usage-models-outdated = De gasho-daemon op deze werkserver is te oud om de weeklimiet van elk model te lezen.
usage-models-not-shown = { $problem } De weeklimiet van elk model kan niet worden getoond.
usage-read-again = Opnieuw

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Er kan al { $since } niet naar de database (hub.db) worden geschreven (laatste fout: { $last }). De schermen worden nog bijgewerkt en je kunt blijven werken, maar gebeurtenissen, meldingen en acties worden intussen niet vastgelegd. Controleer de vrije schijfruimte op de machine van de Gasho-server en of er naar hub.db kan worden geschreven. { $error }
