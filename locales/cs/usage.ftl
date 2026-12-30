# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 hodin
usage-week = Týden
usage-model-week = { $model } týden
usage-limit = Limit
usage-span-minutes = { $count ->
    [one] { $count } minuta
    [few] { $count } minuty
   *[other] { $count } minut
}
usage-span-hours = { $count ->
    [one] { $count } hodina
    [few] { $count } hodiny
   *[other] { $count } hodin
}
usage-span-days = { $count ->
    [one] { $count } den
    [few] { $count } dny
   *[other] { $count } dní
}

## The limits' names where there is room

usage-five-hour-limit = 5hodinový limit
usage-week-limit = Týdenní limit
usage-week-limit-all = Týdenní limit (všechny modely)
usage-week-limit-of = Týdenní limit ({ $name })
usage-five-hour-limit-of = 5hodinový limit ({ $name })
usage-plan-limit = Limit využití
usage-span-limit = Limit: { $span }
usage-span-limit-of = Limit: { $span } ({ $name })

## When a limit starts again

usage-reset-done = Obnoveno
usage-reset-at = Obnovení: { $time }
usage-reset-on = Obnovení: { $date } ({ $weekday }) { $time }
usage-reset-in = za { $time }
usage-reset-until = do { $time }
usage-week-day = Teď: { $day }. den ze 7

## The footer

usage-reconnecting = Obnovuje se spojení…
usage-connected-tip = Připojeno k serveru Gasho
usage-reconnecting-tip = Obnovuje se spojení se serverem Gasho
usage-context = Kontext
usage-machine-memory = Paměť { $machine }
usage-memory-unsupported = Nepodporováno

## The details the footer opens on

usage-memory-of = Paměť { $machine }
usage-context-tokens = { $used } / { $size } tokenů
usage-from-reply = Stav při poslední odpovědi ({ $when })
usage-from-claude = Načteno z Claude.ai ({ $when })
usage-from-agy = Načteno z agy usage ({ $when })
usage-from-codex = Přijato z Codexu ({ $when })
usage-from-codex-plan = Přijato z Codexu, plán { $plan } ({ $when })
usage-offline = Pracovní server je offline. Zobrazují se poslední přijaté hodnoty.
usage-reading = Načítají se limity využití…
usage-reading-models = Načítají se týdenní limity jednotlivých modelů…
usage-none-yet = S plánem Claude.ai se limity využití zobrazí po první odpovědi.
usage-no-plan = Claude Code na tomto pracovním serveru nepoužívá plán Claude.ai, takže žádné limity využití nemá.
usage-models-by-login = S přihlášením Claude Code na tomto pracovním serveru nelze načíst týdenní limity jednotlivých modelů.
usage-models-outdated = gasho-daemon na tomto pracovním serveru je na načtení týdenních limitů jednotlivých modelů příliš starý.
usage-models-not-shown = { $problem } Týdenní limity jednotlivých modelů nelze zobrazit.
usage-read-again = Zkusit znovu

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Do databáze (hub.db) se nedaří zapisovat už { $since } (poslední neúspěšný pokus { $last }). Obrazovky se dál aktualizují a můžete pracovat, ale události, oznámení a akce se mezitím nezaznamenávají. Zkontrolujte volné místo na disku počítače se serverem Gasho a to, zda lze do hub.db zapisovat. { $error }
