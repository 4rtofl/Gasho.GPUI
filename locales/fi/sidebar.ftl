# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Etusivu
sidebar-devices = Laitteet
sidebar-devices-update = Päivitä
sidebar-plugins = Lisäosat
sidebar-automations = Automaatiot
sidebar-more = Muut työkalut
sidebar-more-plugin = Lisäosa: { $name }
sidebar-more-settings = Mukauta sivupalkkia
sidebar-settings = Asetukset
sidebar-accounts = Tilit
sidebar-accounts-login = Kirjaudu
sidebar-mark-updates = { $count ->
    [one] { $count } päivitys saatavilla
   *[other] { $count } päivitystä saatavilla
}
sidebar-mark-notices = { $count ->
    [one] { $count } ilmoitus
   *[other] { $count } ilmoitusta
}
sidebar-mark-update = Päivitys saatavilla
sidebar-reconnecting = Yhdistetään uudelleen…

## The Reactions

sidebar-reactions-none = Ei vielä Reactioneja
sidebar-reactions-unfold = Laajenna
sidebar-reactions-fold = Tiivistä
sidebar-reactions-by-run = Viimeksi ajettu ensin
sidebar-reactions-not-run = Ei vielä ajettu

## The list of worktrees

sidebar-worktrees = Worktreet
sidebar-worktrees-of = Worktreet · { $repos }
sidebar-clone = Kloonaa repo
sidebar-order-reset = Palauta järjestys viimeisimmän käytön mukaan
sidebar-list-not-started = Ei vielä käynnistynyt
sidebar-list-not-shown = Näytetään worktreet, koska lisäosan { $plugin } luetteloa ei voi näyttää (syy näkyy lisäosan sivulla).
sidebar-list-trouble = Sivupalkin istuntoluettelo: { $why }
sidebar-worktree-deleting = Poistetaan
sidebar-worktree-waiting = Odottaa
sidebar-worktree-unfold = Laajenna
sidebar-worktree-fold = Tiivistä
sidebar-worktree-branch = Haara { $branch }
sidebar-worktree-folder = Kansio { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Suodata repon mukaan
sidebar-filter-grouping = Ryhmittely
sidebar-filter-flat = Ei mitään
sidebar-filter-by-repo = Repo
sidebar-filter-by-status = Työskentelee tai vapaana
sidebar-filter-by-hand = Omat tilat
sidebar-filter-view = Näkymä
sidebar-filter-nest = Sisäkkäiset worktreet
sidebar-filter-manage = Lisää tai poista repoja…
sidebar-filter-button = Suodatus ja ryhmittely
sidebar-filter-button-on = Suodatus ja ryhmittely ({ $states })
sidebar-filter-on-repos = suodatus: { $repos }
sidebar-filter-on-grouping = ryhmittely: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Odottaa sinua
sidebar-group-waiting-tip = Worktreet, joiden istunto odottaa, että vastaat lupapyyntöön tai kysymykseen tai hyväksyt suunnitelman
sidebar-group-busy = Työskentelee
sidebar-group-busy-tip = Worktreet, joiden istunnossa Claude työskentelee
sidebar-group-idle = Vapaana
sidebar-group-idle-tip = Worktreet, joissa Claude on valmis uuteen kehotteeseen
sidebar-group-offline-tip = Worktreet, joiden istunnot ovat työpalvelimella, joka ei ole yhteydessä
sidebar-group-none = Ei istuntoja
sidebar-group-none-tip = Worktreet ilman istuntoja (istunnot ovat päättyneet tai worktree kuuluu lisättyyn repoon; myös työpalvelimilla, jotka eivät ole yhteydessä)
sidebar-group-other = Muut
sidebar-group-outside = Repojen ulkopuolella
sidebar-group-outside-tip = { $machine } · Kansiot repojen ulkopuolella
sidebar-group-folder-unknown = Tuntematon kansio
sidebar-group-waiting-count = { $count } odottaa

## Starting a session from a heading

sidebar-launch-in = Käynnistä uusi istunto: { $group }
sidebar-launch-with-agent = Valitse käynnistettävä agentti
sidebar-launch-with-account = Valitse käynnistettävä agentti ja tili
sidebar-launch-failed = Istunnon käynnistys ei onnistunut.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Jatketaan
sidebar-state-waiting = Odottaa
sidebar-state-failed = Virhe
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = { $count } lisää

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Anna nimi.
sidebar-name-too-long = Nimessä voi olla enintään { $count } merkkiä.
sidebar-name-control = Nimessä ei voi olla rivinvaihtoja tai ohjausmerkkejä.
sidebar-delete-outside = Git-repon ulkopuolella olevia kansioita ei voi poistaa Gashosta.
sidebar-delete-main = Repon pää-worktreetä (eli repon omaa kansiota) ei voi poistaa.
sidebar-delete-outdated = Työpalvelimen { $machine } gasho-daemon on liian vanha worktreiden poistamiseen. Päivitä gasho-daemon.
sidebar-remove-outdated = Työpalvelimen { $machine } gasho-daemon on liian vanha repojen poistamiseen luettelosta. Päivitä gasho-daemon.
sidebar-remove-not-added = Tätä repoa ei ole lisätty työpalvelimelle { $machine }.
