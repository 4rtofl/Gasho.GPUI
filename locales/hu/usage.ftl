# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 órás
usage-week = Heti
usage-model-week = { $model } heti
usage-limit = Korlát
usage-span-minutes = { $count } perces
usage-span-hours = { $count } órás
usage-span-days = { $count } napos

## The limits' names where there is room

usage-five-hour-limit = 5 órás korlát
usage-week-limit = Heti korlát
usage-week-limit-all = Heti korlát (minden modell)
usage-week-limit-of = Heti korlát ({ $name })
usage-five-hour-limit-of = 5 órás korlát ({ $name })
usage-plan-limit = Használati korlát
usage-span-limit = { $span } korlát
usage-span-limit-of = { $span } korlát ({ $name })

## When a limit starts again

usage-reset-done = Nullázva
usage-reset-at = Nullázódik: { $time }
usage-reset-on = Nullázódik: { $date } ({ $weekday }), { $time }
usage-reset-in = { $time } múlva
usage-reset-until = eddig: { $time }
usage-week-day = Most: { $day }. nap a 7-ből

## The footer

usage-reconnecting = Újracsatlakozás…
usage-connected-tip = Csatlakozva a Gasho-szerverhez
usage-reconnecting-tip = Újracsatlakozás a Gasho-szerverhez
usage-context = Kontextus
usage-machine-memory = { $machine } memóriája
usage-memory-unsupported = Nem támogatott

## The details the footer opens on

usage-memory-of = { $machine } memóriája
usage-context-tokens = { $used } / { $size } token
usage-from-reply = Az utolsó válasz szerint ({ $when })
usage-from-claude = Forrás: Claude.ai ({ $when })
usage-from-agy = Forrás: agy usage ({ $when })
usage-from-codex = Forrás: Codex ({ $when })
usage-from-codex-plan = Forrás: Codex, { $plan } csomag ({ $when })
usage-offline = A munkaszerver offline. Az utoljára kapott értékek láthatók.
usage-reading = Használati korlátok beolvasása…
usage-reading-models = A modellek heti korlátainak beolvasása…
usage-none-yet = Claude.ai-csomag esetén a használati korlátok az első válasz után jelennek meg.
usage-no-plan = Ezen a munkaszerveren a Claude Code nem Claude.ai-csomagot használ, ezért nincs használati korlát.
usage-models-by-login = A modellek heti korlátai nem olvashatók be ennek a munkaszervernek a Claude Code-bejelentkezésével.
usage-models-outdated = Ennek a munkaszervernek a gasho-daemonja túl régi a modellek heti korlátainak beolvasásához.
usage-models-not-shown = { $problem } A modellek heti korlátai nem jeleníthetők meg.
usage-read-again = Újra

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Az adatbázis (hub.db) nem írható (ennyi ideje: { $since }; legutóbbi hiba: { $last }). A képernyők továbbra is frissülnek és működnek, de közben az események, az értesítések és a műveletek nem rögzülnek. Ellenőrizze a Gasho-szerver gépén a szabad lemezterületet, és azt, hogy írható-e a hub.db. { $error }
