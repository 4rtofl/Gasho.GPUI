# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Käynnistä uusi istunto
clone-launch-note = Käynnistää istunnon työpalvelimella. Voit kirjoittaa sille Gashosta.
clone-launch-note-claude = Käynnistää työpalvelimella komennon { $command }. Voit kirjoittaa istunnolle Gashosta ja käyttää sitä myös virallisesta sovelluksesta.
clone-launch-no-server = Mikään työpalvelin ei voi käynnistää istuntoa. Tarvitset työpalvelimen, joka on yhteydessä ja voi avata istunnoille päätteitä (katso päätteitä koskeva rivi komennon gasho-daemon doctor tulosteesta).
clone-launch-server = Työpalvelin
clone-launch-name = Nimi (valinnainen)
clone-launch-name-claude = Valinnainen nimi viralliseen sovellukseen
clone-launch-name-by-codex = Tyhjänä Codex antaa nimen
clone-launch-name-by-message = Tyhjänä ensimmäinen viesti
clone-launch-name-example = Esim. Bobert-selvitys
clone-launch-agent = Agentti
clone-launch-account-default = { $name } (oletus)
clone-launch-other-folder = Anna muu kansio…
clone-launch-folder-example = /home/rg/repos/… (absoluuttinen polku)
clone-launch-folders-note = Luettelossa ovat kansiot, joihin Claude Code luottaa, ja niiden yläkansiot. Jos Claude Code ei vielä luota kansioon, luottamus kysytään ennen istunnon käynnistämistä.
clone-launch-folders-note-old = Luettelossa ovat kansiot, joihin Claude Code jo luottaa. Jos haluat käyttää muuta kansiota, käynnistä claude siinä kerran päätteessä ja luota kansioon.
clone-launch-start = Käynnistä
clone-launch-starting = Käynnistetään… (enintään 30 sekuntia)
clone-launch-started = Istunto käynnistyi.
clone-launch-open = Avaa istunto

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Kansioiden luonti ja repojen kloonaus edellyttävät, että päivität työpalvelimen { $server } gasho-daemonin vähintään versioon 0.10.0.
clone-launch-new-folder = Uusi kansio
clone-launch-from-github = Kloonaa GitHubista
clone-launch-new-folder-name = Valittuun kansioon luotavan kansion nimi
clone-launch-make = Luo
clone-launch-making = Luodaan…
clone-launch-made = Kansio luotiin ja valittiin
clone-launch-not-made = Kansion luonti ei onnistunut.
clone-launch-repo = Repo (owner/name tai GitHubin URL)
clone-launch-repo-example = Esim. owner/repo
clone-launch-clone-name = Kansion nimi (valinnainen, tyhjänä käytetään repon nimeä)
clone-launch-clone-name-empty = Anna nimi kansiolle, johon kloonataan.
clone-launch-clone-note = Suorittaa komennon { $command } GitHub CLI:llä työpalvelimella { $server }. gh:n on oltava kirjautuneena. Suurten repojen kloonaus kestää muutaman minuutin.
clone-launch-clone = Kloonaa
clone-launch-cloning = Kloonataan…
clone-launch-cloned = { $repo } kloonattiin
clone-launch-pick-made = Käytä tätä kansiota

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code ei vielä luota tähän kansioon
clone-trust-note = Jos luotat kansioon, Claude Code voi lukea ja kirjoittaa sen tiedostoja ja suorittaa komentoja. Myös kansion asetukset otetaan käyttöön (kuten tiedoston .claude/settings.json luvat ja hookit). Luota vain itse tekemiisi kansioihin ja repoihin, jotka tunnet hyvin. Claude Code muistaa valintasi, eikä sitä kysytä uudelleen.
clone-trust-warnings = Claude Coden varoitukset
clone-trust-mcp = Jos kansion .mcp.json-tiedostossa on MCP-palvelimia, Gasho ei ota niitä käyttöön (ne ovat istunnossa pois käytöstä).
clone-trust-start = Luota ja käynnistä

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Anna kansion nimi.
clone-folder-name-spaces = Kansion nimen alussa tai lopussa ei voi olla välilyöntiä.
clone-folder-name-reserved = Tätä nimeä ei voi käyttää.
clone-folder-name-slash = Kansion nimessä ei voi olla merkkiä /.
clone-folder-name-control = Kansion nimessä ei voi olla rivinvaihtoja tai ohjausmerkkejä.
clone-folder-name-dash = Nimen alussa ei voi olla merkkiä ”-”.
clone-folder-name-long = Kansion nimi on liian pitkä.
clone-repo-empty = Anna kloonattava repo.
clone-repo-long = Repon nimi tai URL on liian pitkä.
clone-repo-form = Anna repo muodossa ”owner/name” tai sen GitHub-URL.
clone-parent-empty = Anna kansio, johon kloonataan.
clone-parent-not-absolute = Anna kloonauskansion absoluuttinen polku.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Kloonattava repo (owner/name tai URL)
clone-search-place = Etsi kansio tai anna /-alkuinen polku
clone-search-name = Kansion nimi
clone-step-repo = Repo
clone-step-place = Sijainti
clone-step-name = Nimi
clone-step-clone = Kloonaus
clone-status-cloning = Kloonataan
clone-status-registering = Lisätään sivupalkkiin
clone-status-done = Valmis
clone-status-not-registered = Lisäys ei onnistunut

## Its list where no working server can clone

clone-no-server = Mikään työpalvelin ei voi kloonata
clone-no-server-note = Tarvitset yhteydessä olevan työpalvelimen, jonka gasho-daemon on vähintään 0.10.0.
clone-servers = Työpalvelimet
clone-server-old = gasho-daemon on vanhempi kuin 0.10.0

## Its list of the repositories

clone-repos-mine = Omat GitHub-repot
clone-repos-loading = Ladataan
clone-repos-matching = Vastaavat repot
clone-repos-no-match = Ei vastaavia repoja. Voit kloonata suoraan: kirjoita owner/name tai URL.
clone-repos-failed = Repojen haku ei onnistunut
clone-repos-failed-hint = Voit kloonata suoraan: kirjoita owner/name tai URL.
clone-repo-typed = Kloonaa täsmälleen sen, mitä kirjoitit

## Its list of the folders to clone into

clone-place-typed = Kirjoittamasi kansio
clone-place-repos = { $count ->
    [one] { $count } lisäämäsi repo
   *[other] { $count } lisäämääsi repoa
}
clone-place-holder = { $count ->
    [one] { $count } luotettu kansio
   *[other] { $count } luotettua kansiota
}
clone-place-trusted = Claude Code luottaa tähän
clone-place-no-match = Ei vastaavia kansioita. Kirjoita polku, joka alkaa merkillä /, niin voit kloonata siihen kansioon.
clone-place-server-offline = Offline, joten ei voi kloonata nyt
clone-place-server-old = Ei voi kloonata nyt: gasho-daemon on alle 0.10.0

## Its folder's name

clone-name-at = Kloonauskohde
clone-name-does = Kloonaa { $repo } työpalvelimelle { $server }
clone-name-taken = Tämä kansio on jo olemassa. Käytä toista nimeä.
clone-name-server-offline = Työpalvelimella { $server } ei voi nyt kloonata, koska se on offline-tilassa. Valitse toinen sijainti.
clone-name-server-old = Työpalvelimella { $server } ei voi nyt kloonata, koska sen gasho-daemon on vanhempi kuin 0.10.0. Valitse toinen sijainti.

## The clone as it goes, and how it ended

clone-stage-register = Lisää sivupalkkiin
clone-stage-wait = Suurten repojen kloonaus voi kestää jopa 10 minuuttia. Tätä ei voi sulkea, ennen kuin se on valmis.
clone-done-start = Käynnistä istunto tässä
clone-failed = Kloonaus ei onnistunut
clone-failed-unknown = Kloonaus ei onnistunut.
clone-failed-again = Valitse toinen repo
clone-not-registered = Kloonattiin, mutta lisäys ei onnistunut
clone-not-registered-unknown = Syy ei ole tiedossa.
clone-not-registered-again = Yritä lisätä uudelleen

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Kloonaus ei ehkä onnistunut
clone-lost-cloning-hub = Yhteys Gasho-palvelimeen katkesi kloonauksen aikana. Kloonaus voi olla vielä käynnissä työpalvelimella.
clone-lost-cloning-server = Työpalvelimen yhteys Gasho-palvelimeen katkesi kloonauksen aikana. Kloonaus voi olla siellä vielä käynnissä.
clone-lost-cloning-hint = Tämä kansio ilmestyy, kun kloonaus on valmis. { $register }
clone-lost-cloning-server-hint = Tämä kansio ilmestyy, kun kloonaus on valmis. Odota, että työpalvelin on taas yhteydessä. { $register }
clone-lost-registering = Kloonattiin, mutta lisäys ei ehkä onnistunut
clone-lost-registering-hub = Yhteys Gasho-palvelimeen katkesi lisäyksen aikana.
clone-lost-registering-server = Työpalvelimen yhteys Gasho-palvelimeen katkesi lisäyksen aikana.
clone-lost-registering-hint = Eikö se näy sivupalkin luettelossa? { $register }
clone-lost-registering-server-hint = Eikö se näy sivupalkin luettelossa, kun työpalvelin on taas yhteydessä? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Kansio luotiin: { $path }
clone-left-folder-not-made = Kansion luonti ei onnistunut: { $why }
clone-left-cloned = Kloonattiin kansioon { $path }
clone-left-not-cloned = Kloonaus ei onnistunut: { $why }
clone-left-needs-trust = Claude Code kysyy, luotatko kansioon. Käynnistä istunto uudelleen ja vastaa.

## The panel that adds a repository, beside the worktrees' title

clone-add = Lisää repo
clone-add-search = Etsi tai anna /-alkuinen polku
clone-add-from-github = Kloonaa GitHubista…
clone-add-offered = Lisättävissä olevat repot
clone-add-typed = Kirjoittamasi kansio
clone-add-unreadable = Repot, joita ei voi lukea
clone-add-unregister = Poista luettelosta
clone-add-done = Lisätty
clone-add-start = Käynnistä istunto
clone-add-registered = Jo lisätty
clone-add-failed = Lisäys ei onnistunut.
clone-add-refused = Repon { $name } lisäys: { $why }

## What the panel says in place of repositories

clone-add-no-server = Työpalvelimia ei ole.
clone-add-none-connected = Mikään työpalvelin ei ole yhteydessä.
clone-add-server-offline = Työpalvelin { $server } on offline-tilassa. Voit lisätä repoja, kun se on yhteydessä.
clone-add-server-old = Työpalvelimen { $server } gasho-daemon on liian vanha repojen lisäämiseen. Päivitä gasho-daemon.
clone-add-offers-old = Työpalvelimen { $server } gasho-daemon on liian vanha ehdottamaan repoja. Päivitä gasho-daemon, niin näet ehdotukset.
clone-add-no-match =
    Ei vastaavia repoja.
    Voit lisätä muunkin kansion kirjoittamalla polun, joka alkaa merkillä /.
clone-add-none-trusted =
    Kansioissa, joihin Claude Code luottaa, ei ole Git-repoja.
    Voit lisätä muun kansion kirjoittamalla polun, joka alkaa merkillä /.
clone-add-all-registered =
    Kaikki löydetyt repot on lisätty.
    Voit lisätä muun kansion kirjoittamalla polun, joka alkaa merkillä /.

## The sidebar's list while it is empty

clone-add-none-yet = Ei vielä repoja.
clone-add-none-shown = Ei näytettäviä repoja.
