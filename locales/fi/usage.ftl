# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 h
usage-week = viikko
usage-model-week = { $model }, viikko
usage-limit = Raja
usage-span-minutes = { $count } min
usage-span-hours = { $count } h
usage-span-days = { $count } pv

## The limits' names where there is room

usage-five-hour-limit = 5 tunnin raja
usage-week-limit = Viikkoraja
usage-week-limit-all = Viikkoraja (kaikki mallit)
usage-week-limit-of = Viikkoraja ({ $name })
usage-five-hour-limit-of = 5 tunnin raja ({ $name })
usage-plan-limit = Käyttöraja
usage-span-limit = Raja: { $span }
usage-span-limit-of = Raja: { $span } ({ $name })

## When a limit starts again

usage-reset-done = Nollattu
usage-reset-at = Nollautuu klo { $time }
usage-reset-on = Nollautuu { $weekday } { $date } klo { $time }
usage-reset-in = vielä { $time }
usage-reset-until = { $time } asti
usage-week-day = Nyt: päivä { $day }/7

## The footer

usage-reconnecting = Yhdistetään uudelleen…
usage-connected-tip = Yhteydessä Gasho-palvelimeen
usage-reconnecting-tip = Yhdistetään uudelleen Gasho-palvelimeen
usage-context = Konteksti
usage-machine-memory = { $machine } · muisti
usage-memory-unsupported = Ei tuettu

## The details the footer opens on

usage-memory-of = Muisti: { $machine }
usage-context-tokens = { $used } / { $size } tokenia
usage-from-reply = Viimeisimmän vastauksen mukaan ({ $when })
usage-from-claude = Luettu Claude.ai:sta ({ $when })
usage-from-agy = Luettu komennolla agy usage ({ $when })
usage-from-codex = Saatu Codexilta ({ $when })
usage-from-codex-plan = Saatu Codexilta, tilaus { $plan } ({ $when })
usage-offline = Työpalvelin on offline-tilassa. Näytetään viimeksi saadut arvot.
usage-reading = Luetaan käyttörajoja…
usage-reading-models = Luetaan mallien viikkorajoja…
usage-none-yet = Claude.ai-tilauksessa käyttörajat näkyvät ensimmäisen vastauksen jälkeen.
usage-no-plan = Tämän työpalvelimen Claude Code ei käytä Claude.ai-tilausta, joten käyttörajoja ei ole.
usage-models-by-login = Mallien viikkorajoja ei voi lukea tämän työpalvelimen Claude Code -kirjautumisella.
usage-models-outdated = Tämän työpalvelimen gasho-daemon on liian vanha lukemaan mallien viikkorajoja.
usage-models-not-shown = { $problem } Mallien viikkorajoja ei voi näyttää.
usage-read-again = Yritä taas

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Tietokantaan (hub.db) ei ole voitu kirjoittaa (kesto { $since }, viimeisin virhe { $last }). Sivut päivittyvät ja voit jatkaa työtä, mutta tänä aikana tapahtumat, ilmoitukset ja toiminnot eivät tallennu. Tarkista Gasho-palvelimen koneelta vapaa levytila ja se, voiko tiedostoon hub.db kirjoittaa. { $error }
