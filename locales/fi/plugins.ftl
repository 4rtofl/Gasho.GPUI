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
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = Luvat: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Ei käynnissä millään työpalvelimella.
plugins-old-daemon = Jollakin työpalvelimella on vanha gasho-daemon.
plugins-old-daemons = gasho-daemon on liian vanha ({ $servers }), joten tämä versio ei toimi siellä. Päivitä ensin gasho-daemon.
plugins-old-daemons-of-all = gasho-daemon on liian vanha ({ $servers }), joten näiden lisäosien uudet versiot eivät toimi siellä: { $plugins }. Päivitä ensin gasho-daemon.
plugins-not-in-catalog = Ei GashoPlugins-luettelossa.
plugins-absorbed = Tämä on nyt osa Gashoa. Poista lisäosa.
plugins-two-themes = Käytössä on vähintään kaksi teemaa, joista voimassa on { $theme }. Poista käytöstä ne, joita et tarvitse.
plugins-version-needs-api = { $version } vaatii API-version { $api }.
plugins-needs-api = Ei toimi tässä Gashossa (vaatii lisäosa-API:n { $api }).
plugins-disabled = Pois käytöstä.
plugins-in-development = Kehitteillä (linkitetty kansiosta)
plugins-web-part = Sen sivuille lisäämä osa ei toimi työpöytäsovelluksessa (käytä Gashoa selaimessa).
plugins-component-views = Sen sivuille lisäämä osa ei toimi tässä Gashossa (käytä Gasho Canarya).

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
plugins-view-starting = Käynnistetään…
plugins-view-old-daemon = Tämän työpalvelimen gasho-daemon on liian vanha suorittamaan tätä lisäosaa. Päivitä gasho-daemon.
plugins-view-part-failed = Lisäosan suoritus ei onnistunut.
plugins-view-server-missing = Tämän näkymän työpalvelinta ei löydy.
plugins-view-server-offline = Työpalvelimeen { $server } ei ole yhteyttä, joten tätä näkymää ei voi näyttää.
plugins-view-unusable = Tätä näkymää ei voi näyttää, koska { $plugin } ei ole käytettävissä työpalvelimella { $server } ({ $why }).
plugins-view-why-old = käynnissä oleva versio ei tue tätä näkymää
plugins-view-why-not-there = sitä ei ole asennettu
plugins-view-too-many = Lisäosien näkymiä on auki liian monta. Sulje muita näkymiä.
plugins-view-timed-out = Suoritus kesti liian kauan, joten se pysäytettiin.
plugins-view-offline = Työpalvelin on offline-tilassa. Kun se on yhteydessä, voit jatkaa siitä, mihin jäit.
plugins-view-still-loading = Näkymää ladataan vielä. Odota hetki ja yritä uudelleen.
plugins-view-not-sent-why = Lähetys ei onnistunut. { $why }
plugins-view-hub-lost-unsent = Lähetys ei onnistunut, koska yhteys Gasho-palvelimeen katkesi.
plugins-view-server-lost = Yhteys työpalvelimeen katkesi, joten tulos ei ole tiedossa.
plugins-view-server-lost-unsent = Lähetys ei onnistunut, koska yhteys työpalvelimeen katkesi.
plugins-view-part-lost = Lisäosa pysähtyi, joten tulos ei ole tiedossa.
plugins-view-part-lost-unsent = Lähetys ei onnistunut, koska lisäosa pysähtyi.
plugins-view-no-terminal = Tämän istunnon pääte ei ole auki.
plugins-number-between = Anna luku väliltä { $min }–{ $max }.
plugins-number-at-least = Anna luku, joka on vähintään { $min }.
plugins-number-at-most = Anna luku, joka on enintään { $max }.
plugins-view-board-keys = Siirrä korttia nuolinäppäimillä ja pudota se Enterillä. Esc palauttaa sen.
plugins-view-menu = Valikko
plugins-view-details = Tiedot
plugins-view-pick = Valitse
plugins-view-choose = Valitse vaihtoehto
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = Poista { $name }
plugins-view-lines-before = { $count ->
    [one] Näytä { $count } aiempi rivi
   *[other] Näytä { $count } aiempaa riviä
}
plugins-view-lines-after = { $count ->
    [one] Näytä vielä { $count } rivi
   *[other] Näytä vielä { $count } riviä
}
plugins-view-bad-image = Muotoa ei voi lukea
plugins-view-filter = Suodata
plugins-view-create = Luo ”{ $name }”
plugins-view-picker-loading = Ladataan…
plugins-view-picker-none = Ei tuloksia.
plugins-view-picker-more = Tuloksia on enemmän. Jatka nimen kirjoittamista.
plugins-view-picker-apply = Käytä
plugins-view-unknown-server = Tuntematon työpalvelin: { $server }.
plugins-view-no-session = Istuntoa ({ $id }) ei löydy. Se on päättynyt, tai sen työpalvelimen gasho-daemon ei ole yhteydessä.
plugins-view-no-worktree = Worktreetä ({ $path }) ei löydy.
plugins-view-one-talk = Näkymässä voi näyttää vain yhden keskustelun.
plugins-view-not-managed = Tätä istuntoa ei näytetä, koska sitä ei käynnistetty Gashosta.
plugins-view-may-not-send = Lisäosalla { $plugin } ei ole lupaa lähettää viestejä istuntoihin (permissions tiedostossa gasho-plugin.json).
plugins-view-talk-unread = Keskustelun luku ei onnistunut: { $why }
plugins-view-talk-waits = Odottaa sinua. Vastaa istunnon sivulla.
plugins-view-talk-works = Työskentelee…
plugins-no-page = Tätä sivua ei ole.
plugins-no-panel = Tätä paneelia ei ole.
plugins-no-settings = Asetussivua ei ole.
plugins-no-tile = Tätä ruutua ei ole.
plugins-no-view = Tätä näkymää ei ole.
plugins-not-on-server = Tätä lisäosaa ei ole asennettu Gasho-palvelimelle.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = Istunnon ”{ $session }” siirto ei onnistunut ({ $why }).
