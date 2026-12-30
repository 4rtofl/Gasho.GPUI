# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 tim
usage-week = Vecka
usage-model-week = { $model }/vecka
usage-limit = Gräns
usage-span-minutes = { $count ->
    [one] { $count } minut
   *[other] { $count } minuter
}
usage-span-hours = { $count ->
    [one] { $count } timme
   *[other] { $count } timmar
}
usage-span-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dagar
}

## The limits' names where there is room

usage-five-hour-limit = 5-timmarsgräns
usage-week-limit = Veckogräns
usage-week-limit-all = Veckogräns (alla modeller)
usage-week-limit-of = Veckogräns ({ $name })
usage-five-hour-limit-of = 5-timmarsgräns ({ $name })
usage-plan-limit = Användningsgräns
usage-span-limit = Gräns för { $span }
usage-span-limit-of = Gräns för { $span } ({ $name })

## When a limit starts again

usage-reset-done = Återställd
usage-reset-at = Återställs kl. { $time }
usage-reset-on = Återställs { $weekday } { $date } kl. { $time }
usage-reset-in = om { $time }
usage-reset-until = till { $time }
usage-week-day = Nu: dag { $day } av 7

## The footer

usage-reconnecting = Återansluter…
usage-connected-tip = Ansluten till Gasho-servern
usage-reconnecting-tip = Återansluter till Gasho-servern
usage-context = Kontext
usage-machine-memory = Minne på { $machine }
usage-memory-unsupported = Stöds inte

## The details the footer opens on

usage-memory-of = Minne på { $machine }
usage-context-tokens = { $used } / { $size } tokens
usage-from-reply = Vid det senaste svaret ({ $when })
usage-from-claude = Lästes från Claude.ai ({ $when })
usage-from-agy = Lästes från agy usage ({ $when })
usage-from-codex = Togs emot från Codex ({ $when })
usage-from-codex-plan = Togs emot från Codex, { $plan }-abonnemang ({ $when })
usage-offline = Arbetsservern är offline. Visar de senast mottagna värdena.
usage-reading = Läser användningsgränserna…
usage-reading-models = Läser veckogränsen för varje modell…
usage-none-yet = Med ett Claude.ai-abonnemang visas användningsgränserna efter det första svaret.
usage-no-plan = Claude Code på den här arbetsservern använder inte något Claude.ai-abonnemang, så det finns inga användningsgränser.
usage-models-by-login = Veckogränsen för varje modell kan inte läsas med inloggningen för Claude Code på den här arbetsservern.
usage-models-outdated = gasho-daemon på den här arbetsservern är för gammal för att läsa veckogränsen för varje modell.
usage-models-not-shown = { $problem } Veckogränsen för varje modell kan inte visas.
usage-read-again = Försök igen

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Det har inte gått att skriva till databasen (hub.db) på { $since } (senaste felet: { $last }). Sidorna uppdateras och fungerar fortfarande, men under tiden sparas inga händelser, notiser eller åtgärder. Kontrollera ledigt diskutrymme på Gasho-serverns maskin och om det går att skriva till hub.db. { $error }
