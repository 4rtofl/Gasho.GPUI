# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Lisäosat
plugins-search = Etsi nimellä tai ominaisuudella
plugins-tab-installed = Asennetut
plugins-tab-find = Selaa
plugins-tab-updates = Päivitykset
plugins-none-match = Ei vastaavia lisäosia.
plugins-none-to-update = Ei päivitettäviä lisäosia.
plugins-none-installed = Lisäosia ei ole vielä asennettu.
plugins-no-catalog = GashoPlugins-luetteloa ei ole.
plugins-catalog-loading = Ladataan luetteloa…
plugins-catalog-empty = GashoPluginsissa ei ole lisäosia.
plugins-catalog-not-loaded = Luetteloa ei ole vielä ladattu.
plugins-on-server = Gasho-palvelimelle asennetut lisäosat.
plugins-catalog-failed = Luettelon lataus ei onnistunut: { $why }

## Updating them all

plugins-update-all = Päivitä kaikki ({ $count })
plugins-updating-all = Päivitetään ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] Päivitetäänkö { $count } lisäosa?
   *[other] Päivitetäänkö { $count } lisäosaa?
}
plugins-update-all-how = Uudet versiot ladataan GashoPluginsista ja vaihdetaan yksi kerrallaan. Kukin uusi versio alkaa heti toimia avoimilla sivuilla ja gasho-daemonissa.
plugins-update-all-failed-one = Jos lisäosan päivitys ei onnistu, se jätetään ennalleen ja muut jatkuvat.
plugins-update-all-leaving = Jos poistut tältä sivulta, parhaillaan päivittyvä lisäosa päivitetään loppuun, mutta sen jälkeisiä ei päivitetä.
plugins-confirm-update = Päivitä

## A card and its button

plugins-actions = { $count ->
    [one] { $count } toiminto
   *[other] { $count } toimintoa
}
plugins-asks = Mitä se pyytää Gashoa tekemään
plugins-runs = Komennot, jotka se suorittaa
plugins-install = Asenna
plugins-installing = Asennetaan…
plugins-installed = Asennettu
plugins-is-installed = Asennettu
plugins-update = Päivitä
plugins-updating = Päivitetään…
plugins-updated = Päivitetty

## What a plugin may do, one to a line

plugins-may-input = Viestien lähetys istuntoihin
plugins-may-launch = Istuntojen käynnistys
plugins-may-remove-session = Istuntojen poisto
plugins-may-remove-worktree = Worktreiden poisto
plugins-may-notification = Istuntojen ilmoitusten vastaanotto
plugins-may-terminal = Päätteiden avaus
plugins-may-process = Komentojen suoritus
plugins-may-github-read = Tietojen luku GitHubista
plugins-may-github-write = Tietojen kirjoitus GitHubiin
plugins-may-files-read = Repojen tiedostojen luku
plugins-may-session-read = Istuntojen keskustelujen luku
plugins-may-session-ask = Kysymysten lähetys istunnon kopioon
plugins-permissions = Luvat: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Ei käynnissä millään työpalvelimella.
plugins-old-daemon = Jollakin työpalvelimella on vanha gasho-daemon.
plugins-not-in-catalog = Ei GashoPlugins-luettelossa.
plugins-absorbed = Tämä on nyt osa Gashoa. Poista lisäosa.
plugins-two-themes = Käytössä on vähintään kaksi teemaa, joista voimassa on { $theme }. Poista käytöstä ne, joita et tarvitse.
plugins-version-needs-api = { $version } vaatii API-version { $api }.
plugins-needs-api = Ei toimi tässä Gashossa (vaatii lisäosa-API:n { $api }).
plugins-disabled = Pois käytöstä.
plugins-in-development = Kehitteillä (linkitetty kansiosta)
plugins-web-part = Sen sivuille lisäämä osa ei toimi työpöytäsovelluksessa (käytä Gashoa selaimessa).

## Its detail

plugins-asks-nothing = Ei käsittele istuntoja tai worktreitä
plugins-where = Missä se toimii
plugins-where-everywhere = Sovelluksessa ja jokaisella työpalvelimella
plugins-where-app = Vain sovelluksessa
plugins-where-hub = Sovelluksessa ja Gasho-palvelimella
plugins-where-hub-and-everywhere = Sovelluksessa, Gasho-palvelimella ja jokaisella työpalvelimella
plugins-where-unknown = Voi toimia myös sovelluksen ulkopuolella
plugins-open-settings = Avaa tämän lisäosan asetukset
plugins-enabled-at-once = Se otetaan käyttöön heti asennuksen jälkeen.
plugins-detail-installing = Asennetaan…
plugins-detail-updating = Päivitetään…
plugins-detail-changing = Muutetaan…
plugins-update-to = Päivitä versioon v{ $version }
plugins-enable = Ota käyttöön
plugins-disable = Poista käytöstä
plugins-remove = Poista
plugins-remove-link = Poista (poistaa linkin)
plugins-disabled-everywhere = Se on pois käytöstä, joten se ei ole käynnissä millään työpalvelimella.
plugins-no-working-servers = Työpalvelimia ei ole vielä rekisteröity.

## How its part on a working server stands

plugins-state-running = Käynnissä
plugins-state-stopped = Käynnistyy
plugins-state-off = Pois päältä
plugins-state-old = gasho-daemon on vanhentunut
plugins-state-failed = Epäonnistui

## Before it is installed

plugins-install-ask = Asennetaanko { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Se otetaan käyttöön heti asennuksen jälkeen. Lisäosilla on samat oikeudet kuin Gashon omilla sivuilla.
plugins-install-servers = Työpalvelimilla toimiva osa käynnistyy niillä kaikilla, myös myöhemmin rekisteröitävillä.

## Removing it, with 元に戻す

plugins-removed = { $name } poistettiin
plugins-restored = { $name } palautettiin

## Its settings

plugins-setting-shared = Yhteinen kaikille laitteille
plugins-not-a-number = Anna luku.

## Errors

plugins-not-installed-now = Asennus ei onnistunut.
plugins-not-updated = Päivitys ei onnistunut.
plugins-not-updated-to = Päivitys versioon { $version } ei onnistunut.
plugins-not-removed = Poisto ei onnistunut.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = Lisäosaa ei ole asennettu.
plugins-is-disabled = Lisäosa on pois käytöstä.
plugins-api-unsupported = Tätä lisäosa-API:n versiota ei tueta.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Tässä lisäosassa ei ole sovelluksessa toimivaa komponenttia (app).
plugins-part-newer-api = Tämä Gasho tukee lisäosien app-osia lisäosa-API:n versioon { $api } asti (tämä lisäosa vaatii version { $wanted }).
plugins-part-disabled = { $name } on pois käytöstä.
plugins-part-unavailable = Lisäosien app-osat eivät toimi tällä koneella.
plugins-part-not-here = Lisäosien app-osat eivät toimi tällä sivulla.
plugins-part-no-wasmtime = Ohjelman wasmtime valmistelu ei onnistunut: { $error }
plugins-part-no-thread = Lisäosan säiettä ei voi käynnistää: { $error }
plugins-part-no-runtime = Lisäosan suoritusympäristöä ei voi valmistella: { $error }
plugins-part-stopped = Lisäosa pysähtyi.
plugins-part-panicked = Lisäosa pysäytettiin, koska Gashossa ilmeni ongelma sitä suoritettaessa.
plugins-part-failed = Jokin meni vikaan. Katso tarkemmat tiedot Gashon lokista.
plugins-component-not-started = Komponentin käynnistys ei onnistunut: { $error }
plugins-component-wrong-shape = Komponentti ei ole oikeassa muodossa: { $error }
plugins-component-too-large = Komponentti on liian suuri ({ $size }{ "\u00A0" }t).
plugins-component-unread = Komponentin luku ei onnistunut: { $error }
plugins-call-no-answer = Gasho-palvelin ei vastannut.
plugins-call-not-sent = Lähetys Gasho-palvelimelle ei onnistunut.
plugins-call-bad-json = Arvo ei ole JSON-muodossa.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Tätä näkymää ei enää ole. Avaa se uudelleen.
plugins-view-unknown-part = Tämä Gashon versio ei osaa näyttää tätä elementtiä
plugins-view-bad-tree = Näkymän puurakenne ei ole oikeassa muodossa.
plugins-view-no-part = Lisäosan osa, joka näyttää tämän näkymän, ei ole käynnissä.
plugins-view-server-missing = Tämän näkymän työpalvelinta ei löydy.
plugins-view-server-offline = Työpalvelimeen { $server } ei ole yhteyttä, joten tätä näkymää ei voi näyttää.
plugins-view-unusable = Tätä näkymää ei voi näyttää, koska { $plugin } ei ole käytettävissä työpalvelimella { $server } ({ $why }).
plugins-view-why-old = käynnissä oleva versio ei tue tätä näkymää
plugins-view-why-not-there = sitä ei ole asennettu
plugins-view-too-many = Lisäosien näkymiä on auki liian monta. Sulje muita näkymiä.
plugins-view-timed-out = Suoritus kesti liian kauan, joten se pysäytettiin.
plugins-view-session = Istunto { $id }
