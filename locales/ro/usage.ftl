# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 ore
usage-week = Săptămână
usage-model-week = { $model } săpt.
usage-limit = Limită
usage-span-minutes = { $count ->
    [one] { $count } minut
    [few] { $count } minute
   *[other] { $count } de minute
}
usage-span-hours = { $count ->
    [one] { $count } oră
    [few] { $count } ore
   *[other] { $count } de ore
}
usage-span-days = { $count ->
    [one] { $count } zi
    [few] { $count } zile
   *[other] { $count } de zile
}

## The limits' names where there is room

usage-five-hour-limit = Limită pe 5 ore
usage-week-limit = Limită săptămânală
usage-week-limit-all = Limită săptămânală (toate modelele)
usage-week-limit-of = Limită săptămânală ({ $name })
usage-five-hour-limit-of = Limită pe 5 ore ({ $name })
usage-plan-limit = Limită de utilizare
usage-span-limit = Limită pe { $span }
usage-span-limit-of = Limită pe { $span } ({ $name })

## When a limit starts again

usage-reset-done = Resetată
usage-reset-at = Se resetează la { $time }
usage-reset-on = Se resetează { $weekday }, { $date }, la { $time }
usage-reset-in = peste { $time }
usage-reset-until = până la { $time }
usage-week-day = Acum: ziua { $day } din 7

## The footer

usage-reconnecting = Se reconectează…
usage-connected-tip = Conectat la serverul Gasho
usage-reconnecting-tip = Se reconectează la serverul Gasho
usage-context = Context
usage-machine-memory = Memorie { $machine }
usage-memory-unsupported = Neacceptat

## The details the footer opens on

usage-memory-of = Memoria de pe { $machine }
usage-context-tokens = { $used } / { $size } de tokeni
usage-from-reply = La ultimul răspuns ({ $when })
usage-from-claude = Citite de pe Claude.ai ({ $when })
usage-from-agy = Citite din agy usage ({ $when })
usage-from-codex = Primite de la Codex ({ $when })
usage-from-codex-plan = Primite de la Codex, planul { $plan } ({ $when })
usage-offline = Serverul de lucru este offline. Se afișează ultimele valori primite.
usage-reading = Se citesc limitele de utilizare…
usage-reading-models = Se citește limita săptămânală a fiecărui model…
usage-none-yet = Cu un plan Claude.ai, limitele de utilizare apar după primul răspuns.
usage-no-plan = Claude Code de pe acest server de lucru nu folosește un plan Claude.ai, așa că nu există limite de utilizare.
usage-models-by-login = Limita săptămânală a fiecărui model nu poate fi citită cu autentificarea Claude Code de pe acest server de lucru.
usage-models-outdated = gasho-daemon de pe acest server de lucru este prea vechi pentru a citi limita săptămânală a fiecărui model.
usage-models-not-shown = { $problem } Limita săptămânală a fiecărui model nu poate fi afișată.
usage-read-again = Reîncearcă

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = De { $since } nu se poate scrie în baza de date (hub.db) (ultima eroare: { $last }). Ecranele se actualizează în continuare și puteți lucra, dar evenimentele, notificările și acțiunile din acest interval nu sunt înregistrate. Verificați spațiul liber de pe discul computerului serverului Gasho și dacă se poate scrie în hub.db. { $error }
