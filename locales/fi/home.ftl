# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Etusivu
home-server-count = { $count ->
    [one] { $count } työpalvelin
   *[other] { $count } työpalvelinta
}
home-session-count = { $count ->
    [one] { $count } istunto
   *[other] { $count } istuntoa
}
home-new-session = Uusi istunto
home-reset-order = Palauta järjestys
home-reset-order-tip = Palauttaa ruudut alkuperäiseen järjestykseen
home-order-not-saved = Ruutujen järjestyksen tallennus ei onnistunut. { $error }
home-tile-move = Siirrä vetämällä (myös nuolinäppäimet toimivat)

## The numbers at the top

home-busy = Työskentelee
home-waiting = Odottaa sinua
home-idle = Vapaana
home-sent = Lähetetyt kehotteet
home-tokens = Tokenit
home-names-more = { $count ->
    [one] { $names } ja { $count } muu
   *[other] { $names } ja { $count } muuta
}
home-names-none = Ei mitään
home-last-day = Viimeiset 24 tuntia
home-last-day-both = Viimeiset 24 h (Claude Code ja Codex)
home-last-day-subagents = Viimeiset 24 h (myös aliagentit)
home-day-before = Verrattuna edeltäviin 24 tuntiin
home-time-range = { $from }–{ $to }
home-hour-range = klo { $from }–{ $to }

## The sessions

home-sessions = Istunnot
home-sessions-none = Gashosta ei ole vielä käynnistetty istuntoja.
home-sessions-loading = Odotetaan luetteloa…
home-start-session = Käynnistä istunto
home-show-less = Näytä vähemmän
home-show-all = Näytä kaikki ({ $count })
home-queued = { $count } jonossa
home-session-tokens = { $total } tokenia
home-session-tokens-with = Tokenit, jotka tämä istunto on tähän mennessä käyttänyt (sis. aliagentit)
home-session-tokens-without = Tokenit, jotka tämä istunto on tähän mennessä käyttänyt (ei sis. aliagentteja)
home-cost = { $cost } $
home-needs-permission = Lupapyyntö
home-needs-answer = Odottaa vastausta
home-waits-for-answer = Odottaa, että vastaat kysymykseen
home-waits-for-plan = Odottaa, että hyväksyt suunnitelman
home-waits = Odottaa sinua

## The notifications

home-notifications = Ilmoitukset
home-notifications-count = { " " }({ $count })
home-notifications-spread = Laajenna
home-notifications-stack = Pinoa
home-notifications-read = Kaikki luetuiksi
home-notifications-none = Ei uusia ilmoituksia

## The tokens

home-breakdown = Tokenien erittely (viimeiset 24 tuntia)
home-breakdown-none = Viimeisten 24 tunnin aikana ei ole käytetty tokeneita.
home-tokens-input = Syöte
home-tokens-output = Tuloste
home-tokens-cache-write = Välimuistiin
home-tokens-cache-read = Välimuistista
home-tokens-cache-read-note = Välimuistista luetaan joka kerta uudelleen siihenastinen keskustelu.
home-heatmap = Tokenien lämpökartta
home-heatmap-loading = Ladataan…
home-heatmap-none = Tokeneita ei ole vielä käytetty. Kun Gashosta käynnistetty istunto käyttää niitä, päivittäinen määrä näkyy tässä.
home-heatmap-outdated = Mikään gasho-daemon ei lähetä päiväkohtaisia tokenmääriä. Päivitä gasho-daemon, niin ne näkyvät tässä.
home-heatmap-note = Päivät ovat Japanin aikaa. Aliagentit ovat mukana.
home-heatmap-note-both = Päivät ovat Japanin aikaa. Aliagentit ovat mukana Claude Coden luvuissa mutta eivät Codexin.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = tokenia
home-heatmap-less = Vähemmän
home-heatmap-more = Enemmän
home-heatmap-best = Huippu: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } viimeisen vuoden aikana
home-heatmap-months = { $count ->
    [one] { $total } { $unit } viimeisen { $count } kuukauden aikana
   *[other] { $total } { $unit } viimeisten { $count } kuukauden aikana
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } viimeisen { $count } viikon aikana
   *[other] { $total } { $unit } viimeisten { $count } viikon aikana
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] { $count } tiedosto lähetetty
   *[other] { $count } tiedostoa lähetetty
}
home-did-send-prompt = Kehote lähetetty
home-did-what = { $did }: { $what }
home-did-allow = Sallittu
home-did-allow-always = Sallittu aina
home-did-deny = Kielletty
home-did-answer = Kysymykseen vastattu
home-did-approve = Suunnitelma hyväksytty
home-did-revise = Suunnitelmaan pyydetty muutoksia
home-did-answer-permission = Lupapyyntöön vastattu
home-did-stop-at-question = Pysäytetty vastaamatta kysymykseen
home-did-stop-at-plan = Pysäytetty hyväksymättä suunnitelmaa
home-did-screen = Näyttötoiminto
home-did-screen-times = { $count ->
    [one] { $count } näyttötoiminto
   *[other] { $count } näyttötoimintoa
}
home-did-screen-times-on = { $count ->
    [one] { $count } näyttötoiminto · { $device }
   *[other] { $count } näyttötoimintoa · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } näyttötoiminto · { $device } ja muita
   *[other] { $count } näyttötoimintoa · { $device } ja muita
}
home-did-enable-plugin = Lisäosa otettu käyttöön
home-did-disable-plugin = Lisäosa poistettu käytöstä
home-did-move-plugin = Lisäosan työpalvelimet muutettu
home-did-set-plugin = Lisäosan asetus muutettu
home-did-add-plugin = Lisäosa lisätty
home-did-update-plugin = Lisäosa päivitetty
home-did-remove-plugin = Lisäosa poistettu
home-did-update-daemon = gasho-daemon päivitetty
home-did-open-terminal = Pääte avattu
home-did-close-terminal = Pääte suljettu
home-did-end-terminal = Pääte lopetettu
home-did-create-folder = Kansio luotu
home-did-start = Käynnistetty
home-did-trust-and-start = Luotettu ja käynnistetty
home-did-clone = Kloonattu
home-did-add-repo = Repo lisätty
home-did-remove-repo = Repo poistettu luettelosta
home-did-create-file = Tiedosto luotu
home-did-save-file = Tiedosto tallennettu
home-did-interrupt = Työ pysäytetty
home-did-stop-task = Taustatehtävä pysäytetty
home-did-stop-tasks = Kaikki taustatehtävät pysäytetty
home-did-rename = Nimetty uudelleen
home-did-rename-unnamed = Istunto nimetty uudelleen
home-did-fork = Forkattu
home-did-fork-unnamed = Istunto forkattu
home-did-delete = Poistettu
home-did-delete-unnamed = Istunto poistettu
home-did-pin = Välilehti kiinnitetty
home-did-unpin = Välilehden kiinnitys poistettu
home-did-end-outside = Gashon ulkopuolinen keskustelu lopetettu
home-did-delete-worktree = Worktree poistettu
home-did-delete-worktree-force = Worktree poistettu (muutokset hylätty)
home-operations = Viimeisimmät toiminnot
home-operations-none = Ei vielä toimintoja.
home-operation-of-plugin = Lisäosa
home-operation-of-ended = Päättynyt istunto

## The working servers

home-machines = Työpalvelimet
home-machines-none = Työpalvelimia ei ole rekisteröity.
home-machine-sessions = { $count ->
    [one] { $count } istunto
   *[other] { $count } istuntoa
}
home-machine-can-update = { $facts } (päivitys saatavilla)
home-machine-offline = Offline · Viimeksi yhteydessä { $when }

## The memory

home-memory = Muisti
home-memory-caution = Huomio
home-memory-warning = Varoitus
home-memory-unsupported = Ei tuettu
