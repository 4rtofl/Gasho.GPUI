# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Käyttö edellyttää, että päivität työpalvelimen { $name } gasho-daemonin vähintään versioon 0.9.0.
dialogs-working-server = Työpalvelin
dialogs-sessions = { $count ->
    [one] { $count } istunto
   *[other] { $count } istuntoa
}
dialogs-rename-run = Nimeä uudelleen
dialogs-renaming = Nimetään uudelleen…
dialogs-not-renamed = Nimen muutos ei onnistunut
dialogs-not-deleted = Poisto ei onnistunut
dialogs-not-removed = ”{ $name }”: { $error }
dialogs-session-gone = Istuntoa ei löytynyt

## Registering repositories

dialogs-repos-title = Lisää tai poista repoja
dialogs-repos-note = Lisäämäsi repon worktreet näkyvät sivupalkissa, vaikka niissä ei olisi keskustelua Gashossa. Jokaisella työpalvelimella on omat reponsa.
dialogs-repos-no-server = Työpalvelimia ei ole.
dialogs-repos-old = Tämän työpalvelimen gasho-daemon on liian vanha repojen lisäämiseen. Päivitä gasho-daemon.
dialogs-repos-offline = Lisäämäsi repot näkyvät tässä, kun yhteys on muodostettu.
dialogs-repos-none = Repoja ei ole lisätty.
dialogs-repos-worktrees = { $count ->
    [one] { $count } worktree
   *[other] { $count } worktreetä
}
dialogs-repos-unregister = Poista luettelosta
dialogs-repos-unregistering = Poistetaan…
dialogs-repos-not-unregistered = Poisto luettelosta ei onnistunut.
dialogs-repos-offered = Lisättävissä olevat repot
dialogs-repos-search = Suodata repon nimen tai polun mukaan
dialogs-repos-no-match = Ei vastaavia repoja.
dialogs-repos-offers-old = Tämän työpalvelimen gasho-daemon on liian vanha ehdottamaan repoja. Päivitä gasho-daemon, niin näet ehdotukset.
dialogs-repos-none-trusted = Kansioissa, joihin Claude Code luottaa, ei ole Git-repoja.
dialogs-repos-all-registered = Kaikki repot kansioissa, joihin Claude Code luottaa, on lisätty.
dialogs-repos-other-folder = Lisää muu kansio (jos annat worktreen tai worktreiden kansion, sen repo lisätään)
dialogs-repos-register = Lisää
dialogs-repos-not-absolute = Anna kansion absoluuttinen polku.
dialogs-repos-registered = Lisätty: { $path }
dialogs-repos-not-registered = Lisäys ei onnistunut.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Poistetaanko repo luettelosta?
dialogs-repo-unregister-does = Poistaa repon { $name } työpalvelimelle { $server } lisätyistä repoista. Sen kansioita ja tiedostoja ei poisteta levyltä.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree, jossa on istuntoja ({ $sessions }), jää luetteloon.
   *[other] { $count } worktreetä, joissa on istuntoja ({ $sessions }), jää luetteloon.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree ilman istuntoja poistuu luettelosta.
   *[other] { $count } worktreetä ilman istuntoja poistuu luettelosta.
}
dialogs-repo-unregister-run = Poista luettelosta
dialogs-repo-unregister-running = Poistetaan…
dialogs-repo-unregister-failed = Repon poisto luettelosta ei onnistunut.

## Naming a worktree, and several at once

dialogs-worktree-name-note = Sivupalkki näyttää tämän nimen haaran sijasta kaikilla laitteilla. Kun tyhjennät nimen, haara palaa näkyviin.
dialogs-worktree-name-clear = Tyhjennä nimi
dialogs-worktree-names-title = { $count ->
    [one] Nimeä uudelleen { $count } worktree
   *[other] Nimeä uudelleen { $count } worktreetä
}
dialogs-worktree-names-note = Korvaa haettavan tekstin kaikkialla nykyisissä nimissä (tai haarassa, jos nimeä ei ole).
dialogs-worktree-names-search = Etsittävä teksti
dialogs-worktree-names-replace = Korvaava teksti
dialogs-worktree-names-cleared = { $branch } (nimi tyhjennetty)
dialogs-worktree-names-unchanged = Ei muutosta
dialogs-worktree-names-run = Nimeä uudelleen { $count }

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Poistetaanko tämä worktree?
dialogs-worktree-remove-does = Poistaa tiedostot levyltä (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Päättää sen { $count } istunnon ja poistaa tiedostot levyltä (git worktree remove).
   *[other] Päättää sen { $count } istuntoa ja poistaa tiedostot levyltä (git worktree remove).
}
dialogs-worktree-remove-ends-claude = Lopettaa Claude Coden sen { $count } istunnossa ja poistaa tiedostot levyltä (git worktree remove).
dialogs-worktree-remove-stops = { " " }Työskentelevät istunnot pysähtyvät kesken työn.
dialogs-worktree-remove-kept = Keskustelut säilyvät työpalvelimella { $server }.
dialogs-worktree-remove-branch = Poista myös paikallinen haara { $branch }
dialogs-worktree-remove-forced = Hylkää muutokset ja poista
dialogs-worktree-no-branch = (ei haaraa)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } commitoimaton muutos
   *[other] { $count } commitoimatonta muutosta
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } pushaamaton commit
   *[other] { $count } pushaamatonta committia
}
dialogs-worktree-kept = Ei poistettu, koska siinä on { $changes }. Poistaminen hävittäisi ne.
dialogs-worktree-removing = Poisto on käynnissä.
dialogs-worktree-server-gone = Sen työpalvelin ei ole enää luettelossa.
dialogs-bulk-remove-title = { $count ->
    [one] Poistetaanko { $count } worktree?
   *[other] Poistetaanko { $count } worktreetä?
}
dialogs-bulk-remove-kept = Keskustelut säilyvät työpalvelimillaan.
dialogs-bulk-remove-left-out = Worktreet, joita ei poisteta
dialogs-bulk-remove-branches = Poista myös niiden paikalliset haarat
dialogs-bulk-remove-has = Siinä on { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree jätettiin poistamatta, koska siinä on commitoimattomia muutoksia tai pushaamattomia committeja. Poistaminen hävittäisi ne.
   *[other] { $count } worktreetä jätettiin poistamatta, koska niissä on commitoimattomia muutoksia tai pushaamattomia committeja. Poistaminen hävittäisi ne.
}
dialogs-bulk-remove-done = Poistettu
dialogs-bulk-remove-run = { $count ->
    [one] Poista { $count } worktree
   *[other] Poista { $count } worktreetä
}
dialogs-bulk-remove-running = Poistetaan… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Siirretäänkö tämän worktreen keskustelut Gashoon?
dialogs-end-outside-note = Lopettaa Claude Coden näissä keskusteluissa, jotka ovat auki Gashon ulkopuolella (Orcassa tai päätteessä).
dialogs-end-outside-working = Lopettaa Claude Coden näissä keskusteluissa, jotka ovat auki Gashon ulkopuolella (Orcassa tai päätteessä). Työskentelevät keskustelut pysähtyvät kesken työn.
dialogs-end-outside-kept = Keskustelut säilyvät työpalvelimella { $server }. Voit avata Gashossa uudelleen ne, joita haluat jatkaa: ne ovat aiemmissa keskusteluissa välilehtien vasemmalla puolella.
dialogs-end-outside-run = Lopeta Claude Code
dialogs-end-outside-running = Lopetetaan…
dialogs-end-outside-failed = Claude Coden lopetus ei onnistunut
dialogs-end-outside-changed = Keskustelut tai niiden työtila ovat muuttuneet. Tarkista luettelo ja paina uudelleen ”Lopeta Claude Code”.
dialogs-end-outside-none-left = Gashon ulkopuolella ei ole enää lopetettavia istuntoja.
dialogs-end-outside-no-server = Työpalvelinta ei löytynyt.
dialogs-end-outside-offline = Työpalvelin on offline-tilassa.
dialogs-end-outside-old = Tämä työpalvelin ei voi lopettaa istuntoja Gashon ulkopuolella.

## Forking a session

dialogs-fork-title = Forkkaa
dialogs-fork-note = Käynnistää samassa kansiossa uuden istunnon, jossa on tähänastinen keskustelu. Voit jatkaa myös alkuperäistä istuntoa.
dialogs-fork-name = Uuden istunnon nimi (näkyy myös virallisessa sovelluksessa)
dialogs-fork-name-codex = Uuden istunnon nimi (näkyy myös Codexissa)
dialogs-fork-name-of = { $name } (forkki)
dialogs-fork-name-empty = Anna nimi.
dialogs-fork-name-long = Nimessä voi olla enintään 60 merkkiä.
dialogs-fork-name-control = Nimessä ei voi olla rivinvaihtoja tai ohjausmerkkejä.
dialogs-fork-account-own = { $name } (sama kuin alkuperäisessä istunnossa)
dialogs-fork-run = Forkkaa
dialogs-fork-running = Käynnistetään…
dialogs-fork-failed = Istunnon forkkaus ei onnistunut.
dialogs-fork-opened = Forkki on auki.

## Renaming a session

dialogs-session-rename-claude = Muuttaa nimen Gashossa ja virallisessa sovelluksessa. Nimi välitetään Claude Codelle komennolla /rename (jos se työskentelee, vasta työn valmistuttua).
dialogs-session-rename-codex = Muuttaa nimen Gashossa ja Codexissa.
dialogs-session-rename-antigravity = Muuttaa nimen Gashossa. Keskustelun otsikko Antigravityssa säilyy ennallaan.
dialogs-session-rename-qwen = Muuttaa nimen Gashossa. Keskustelun otsikko Qwen Codessa säilyy ennallaan.
dialogs-session-renamed = Nimi muutettiin.
dialogs-session-not-renamed = Nimen muutos ei onnistunut.

## Deleting a session

dialogs-session-remove-title = Poistetaanko tämä istunto?
dialogs-session-remove-does = Poistaa istunnon ”{ $name }” Gashon luettelosta.
dialogs-session-remove-does-claude = Lopettaa Claude Coden istunnossa ”{ $name }” ja poistaa istunnon Gashon luettelosta.
dialogs-session-remove-stops = { " " }Se pysähtyy kesken työn.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } lähetystä odottava viesti jää lähettämättä.
   *[other] { " " }{ $count } lähetystä odottavaa viestiä jää lähettämättä.
}
dialogs-session-remove-kept = Keskustelu säilyy työpalvelimella { $server }. Voit avata sen uudelleen aiemmista keskusteluista välilehtien vasemmalta puolelta.
dialogs-session-remove-kept-terminal = Keskustelu säilyy työpalvelimella { $server }. Voit avata sen uudelleen päätteessä komennolla { $command }.
dialogs-session-remove-kept-codex = Keskustelu säilyy Codexissa. Voit avata sen komennolla codex resume työpalvelimella { $server }.
dialogs-session-remove-kept-agent = Keskustelu säilyy agentissa { $agent } työpalvelimella { $server }. Voit avata sen uudelleen aiemmista keskusteluista välilehtien vasemmalta puolelta (ilman lähettämiäsi kuvia).

## The menus a right click opens

dialogs-menu-rename = Nimeä uudelleen…
dialogs-menu-delete = Poista…
dialogs-menu-unregister = Poista luettelosta…
dialogs-menu-unregister-named = Poista luettelosta { $name }…
dialogs-menu-worktrees = { $count ->
    [one] { $count } worktree valittu
   *[other] { $count } worktreetä valittu
}
dialogs-menu-worktrees-kept = Mitään valituista worktreistä ei voi poistaa.
dialogs-menu-fork = Forkkaa…
dialogs-menu-pin = Kiinnitä välilehti
dialogs-menu-unpin = Poista kiinnitys
dialogs-menu-account-add = Lisää työpalvelimelle { $server }
dialogs-menu-account-add-old = Päivitä ensin gasho-daemon
dialogs-menu-account-default = Aseta oletukseksi ({ $provider })
dialogs-menu-account-cvp = CVP käytössä
dialogs-menu-account-cvp-note = Näytä ”CVP” mallin nimen vieressä Opus-, Sonnet- ja Mythos-istunnoissa
dialogs-menu-account-remove = Poista…
dialogs-menu-account-logout = Kirjaudu ulos…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Vahvista
dialogs-plugin-button-yes = Jatka
