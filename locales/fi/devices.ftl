# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Laitteet
devices-machines = Työpalvelimet
devices-browsers = Selaimet
devices-add-machine = Rekisteröi työpalvelin
devices-add-browser = Rekisteröi selain
devices-shown-once-connected = Näkyy, kun yhteys Gasho-palvelimeen on muodostettu.
devices-no-machines = Ei vielä työpalvelimia
devices-no-senju = Ei vielä Senjua

## The sentence at the top, and what it offers

devices-see-changes = Näytä muutokset
devices-update-all = Päivitä kaikki ({ $count })
devices-updating-all = Päivitetään ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Päivitetään versioon { $version }
devices-lost-machine = Ei yhteyttä: { $name }
devices-lost-machine-latin = Ei yhteyttä: { $name }
devices-lost-machine-since = Käynnistyi uudelleen yli 2 minuuttia sitten
devices-lost-hub = Ei yhteyttä Gasho-palvelimeen
devices-lost-hub-since = Käynnistyi uudelleen yli 2 minuuttia sitten
devices-offline = Yhteys Gasho-palvelimeen puuttuu
devices-offline-note = Nykyinen tila näkyy, kun yhteys palaa
devices-some-not-updated = Kaikkea ei voitu päivittää
devices-some-not-updated-to = Kaikkea ei voitu päivittää versioon { $version }
devices-still-previous = { $count } on yhä edellisessä versiossa
devices-not-logged-in = Kirjautuminen puuttuu: { $agent }
devices-not-logged-in-note = { $agent } ei ole käytettävissä työpalvelimella { $machine }
devices-db-failing = Gasho-palvelin ei voi kirjoittaa tietokantaansa
devices-db-failing-note = Tänä aikana tapahtumat, ilmoitukset ja toiminnot eivät tallennu
devices-checking = Tarkistetaan uusimpia versioita
devices-update-out = Versio { $version } on saatavilla
devices-can-update = Päivitettävissä: { $names }
devices-update-by-command = Päivitä komennolla itse koneella: { $names }
devices-machine-count = { $count ->
    [one] { $count } työpalvelin
   *[other] { $count } työpalvelinta
}
devices-updated-to = Päivitetty versioon { $version }
devices-does-not-check = Tämä Gasho-palvelin ei tarkista uusimpia versioita
devices-check-failed = Uusimpien versioiden tarkistus ei onnistunut
devices-latest-unknown = Uusimmat versiot eivät ole vielä tiedossa
devices-all-latest = Kaikki on ajan tasalla
devices-checked = Tarkistettu { $ago }
devices-check-now = Tarkista nyt

## The steps of an update

devices-step-install = Asennetaan uutta versiota
devices-step-check = Tarkistetaan, että se käynnistyy
devices-step-wait = Odotetaan jonossa olevien kehotteiden lähetystä
devices-step-restart = Vaihdetaan ja käynnistetään uudelleen
devices-step-trial = Kokeillaan uutta versiota
devices-step-unknown = Käynnissä
devices-hub-step-check = Tarkistetaan, että se käynnistyy ja avaa tietokannan
devices-hub-step-drain = Odotetaan käynnissä olevien komentojen valmistumista
devices-hub-step-restart = Vaihdetaan ja käynnistetään uudelleen
devices-hub-step-trial = Kokeillaan uutta versiota (noin 1 minuutti; jos se ei käynnisty, edellinen versio palautuu automaattisesti)
devices-trial = Kokeillaan uutta versiota (jos se ei käynnisty, edellinen versio palautuu automaattisesti)
devices-trial-for = Kokeillaan uutta versiota (noin { $length }; jos se ei käynnisty, edellinen versio palautuu automaattisesti)
devices-minutes = { $count ->
    [one] { $count } minuutti
   *[other] { $count } minuuttia
}
devices-seconds = { $count ->
    [one] { $count } sekunti
   *[other] { $count } sekuntia
}

## The cards

devices-hub-version-unknown = gasho-hub · versio ei tiedossa
devices-version-unknown = versio ei tiedossa
devices-not-connected-yet = Ei vielä yhteydessä
devices-this-device = Tämä laite
devices-last-seen = Viimeksi yhteydessä
devices-queued = Jonossa

## What a card says when something is to be done about it

devices-lost-machine-note = Se käynnistyi uudelleen yli 2 minuuttia sitten, eikä siihen saada vieläkään yhteyttä. Katso työpalvelimen lokia.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Se käynnistyi uudelleen yli 2 minuuttia sitten, eikä siihen saada vieläkään yhteyttä. Katso lokia Gasho-palvelimen koneelta.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Tätä versiota ei voi päivittää Gashosta. Päivitä se kerran tällä komennolla, niin jatkossa Gasho voi päivittää sen.
devices-machine-install-to = Tätä versiota ei voi päivittää Gashosta versioon { $version }. Päivitä se kerran tällä komennolla, niin jatkossa Gasho voi päivittää sen.
devices-hub-install = Tätä versiota ei voi päivittää Gashosta. Suorita tämä komento kerran, niin jatkossa Gasho voi päivittää sen.
devices-cannot-update = Päivitys ei onnistu Gashosta.
devices-update-failed = Päivitys versioon { $version } ei onnistunut ({ $ago }). Mitään ei muutettu.
devices-rolled-back = Versio { $from } ei käynnistynyt, joten versio { $to } palautettiin automaattisesti ({ $ago }).
devices-db-failed = Tietokantaan (hub.db) ei ole voitu kirjoittaa (kesto { $elapsed }, viimeisin virhe { $ago }). Sivut päivittyvät ja toimivat edelleen, mutta tänä aikana tapahtumat, ilmoitukset ja toiminnot eivät tallennu. Tarkista Gasho-palvelimen koneelta vapaa levytila ja se, voiko tiedostoon hub.db kirjoittaa.
devices-codex-old = Vanhempi kuin Gashon kanssa testattu { $version }
devices-agy-missing = Ohjelmaa agy ei löydy (lisää se PATH-polkuun tai anna sen sijainti muuttujassa GASHO_AGY_BIN)
devices-agy-needs-hub = Käyttö edellyttää Gasho-palvelimen päivitystä vähintään versioon { $version }

## The menu of a card

devices-menu-update = Päivitä versioon { $version }
devices-menu-revert = Palauta versio { $version }
devices-unregister = Poista rekisteröinti

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Päivitetäänkö gasho-daemon työpalvelimella ”{ $name }” versioon { $version }?
devices-revert-machine-title = Palautetaanko työpalvelimelle ”{ $name }” gasho-daemonin versio { $version }?
devices-update-hub-title = Päivitetäänkö Gasho-palvelin versioon { $version }?
devices-revert-hub-title = Palautetaanko Gasho-palvelimen versio { $version }?
devices-update-all-title = { $count ->
    [one] Päivitetäänkö { $count } kohde?
   *[other] Päivitetäänkö { $count } kohdetta?
}
devices-update-all-title-to = { $count ->
    [one] Päivitetäänkö { $count } kohde versioon { $version }?
   *[other] Päivitetäänkö { $count } kohdetta versioon { $version }?
}
devices-update-run = Päivitä
devices-revert-run = Palauta
devices-update-starting = Aloitetaan…
devices-changes-since = Katso GitHubista muutokset versiosta { $version } lähtien
devices-changes-tip = Katso muutokset GitHubista
devices-machine-switches = Vaihtaa jo asennettuun versioon { $version } ja käynnistää gasho-daemonin uudelleen.
devices-machine-installs = Asentaa version { $version }, tarkistaa, että se käynnistyy, vaihtaa siihen ja käynnistää gasho-daemonin uudelleen. Jos tämä ei onnistu, mitään ei muuteta.
devices-machine-restart = Istunnot jatkuvat. Uudelleenkäynnistyksen aikana (noin 10 sekuntia) Gasho ei saa tietoja tältä työpalvelimelta.
devices-machine-goes-back = Jos uusi versio ei käynnisty kunnolla (eli pysähtyy, ennen kuin { $length } on kulunut), edellinen versio palautuu automaattisesti.
devices-inputs-wait = { $count ->
    [one] { $count } kehote odottaa lähetystä. Vaihto tehdään, kun se on lähetetty. Jos se odottaa vielä 5 minuutin kuluttua, päivitys perutaan.
   *[other] { $count } kehotetta odottaa lähetystä. Vaihto tehdään, kun ne on lähetetty. Jos yksikin odottaa vielä 5 minuutin kuluttua, päivitys perutaan.
}
devices-inputs-wait-one = { $count ->
    [one] { $count } kehote odottaa lähetystä. Vaihto tehdään, kun se on lähetetty. Jos se odottaa vielä 5 minuutin kuluttua, tämän työpalvelimen päivitys perutaan.
   *[other] { $count } kehotetta odottaa lähetystä. Vaihto tehdään, kun ne on lähetetty. Jos yksikin odottaa vielä 5 minuutin kuluttua, tämän työpalvelimen päivitys perutaan.
}
devices-requests-wait = { $count ->
    [one] { $count } lupapyyntö odottaa. Uudelleenkäynnistyksen jälkeen siihen ei voi vastata Gashosta, joten vastaa päätteessä tai virallisessa sovelluksessa.
   *[other] { $count } lupapyyntöä odottaa. Uudelleenkäynnistyksen jälkeen niihin ei voi vastata Gashosta, joten vastaa päätteessä tai virallisessa sovelluksessa.
}
devices-hub-switches = Vaihtaa jo asennettuun versioon { $version } ja käynnistää Gasho-palvelimen uudelleen.
devices-hub-installs = Asentaa version { $version }, tarkistaa, että se käynnistyy ja avaa tietokannan (kopion), vaihtaa siihen ja käynnistää Gasho-palvelimen uudelleen. Jos tämä ei onnistu, mitään ei muuteta.
devices-hub-drains = Ennen uudelleenkäynnistystä odotetaan, että käynnissä olevat komennot valmistuvat (lähetys istuntoon, istunnon käynnistys, lisäosan lisäys ja niin edelleen). Sinä aikana ei oteta vastaan uusia komentoja, ja päivitys perutaan, jos komennot eivät ole valmiit 2 minuutin kuluttua.
devices-hub-restart = Uudelleenkäynnistyksen aikana (muutama sekunti) Gashoon ei saa yhteyttä. Istunnot jatkuvat työpalvelimilla.
devices-hub-goes-back = Jos uusi versio ei käynnisty kunnolla (eli pysähtyy, ennen kuin 1 minuutti on kulunut), edellinen versio palautuu automaattisesti.
devices-hub-reloads = Avoimet sivut latautuvat uudelleen uusina versioina, kun yhteys palaa. Jos sivun viestikentässä on lähettämätön luonnos, sivu kysyy ennen latausta.
devices-update-all-note = Päivitykset tehdään ylhäältä alas. Istunnot jatkuvat. Jos poistut tältä sivulta, loppuja ei päivitetä.

## Why an update did not go

devices-already-starting = Päivitys on jo alkamassa
devices-start-unconfirmed = Päivityksen alkamista ei voitu varmistaa.
devices-start-failed = Päivityksen aloitus ei onnistunut.
devices-start-failed-why = Päivityksen aloitus ei onnistunut
devices-not-started = Päivityksen aloitus versioon { $version } ei onnistunut. { $why }
devices-gave-up = Päivitys versioon { $version } ei valmistunut 10 minuutissa, joten muut jatkoivat odottamatta sitä.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Muuttaa laiteluettelossa ja sivupalkissa näkyvän nimen. Kaikki laitteet näyttävät saman nimen.
devices-rename-note = Muuttaa laiteluettelossa näkyvän nimen. Kaikki laitteet näyttävät saman nimen.
devices-unregistering = Poistetaan…
devices-unregister-this-title = Poistetaanko tämän laitteen rekisteröinti?
devices-unregister-this-note = Käytät nyt tätä laitetta (”{ $name }”). Kun poistat rekisteröinnin, palaat rekisteröintisivulle etkä voi käyttää Gashoa tällä laitteella, ennen kuin rekisteröit sen uudelleen.
devices-unregister-title = Poistetaanko { $device } rekisteristä?
devices-unregister-note = Sitä ei voi käyttää, ennen kuin se rekisteröidään uudelleen.
devices-named = { $kind } ”{ $name }”
devices-kind-machine = työpalvelin
devices-kind-browser = selain

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Rekisteröi laite
devices-tab-browser = Selain
devices-tab-machine = Työpalvelin
devices-code-new = Hanki koodi
devices-code-issuing = Haetaan koodia…
devices-code-failed = Koodin haku ei onnistunut.
devices-code-left = { $time } jäljellä
devices-code-expired = Vanhentunut
devices-code-again = Hanki uusi koodi
devices-register-browser = Avaa Gasho uudella laitteella ja anna tämä koodi.
devices-register-machine = Suorita tämä komento koneella, jonka haluat rekisteröidä.
devices-register-copy = Kopioi rekisteröintikoodi

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Claude Code lopetettiin { $count } keskustelussa. Voit avata sen uudelleen Gashossa aiemmista keskusteluista, välilehtien vasemmalta puolelta.
   *[other] Claude Code lopetettiin { $count } keskustelussa. Voit avata ne uudelleen Gashossa aiemmista keskusteluista, välilehtien vasemmalta puolelta.
}
