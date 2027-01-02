# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App voidaan päivittää
machines-can-update-both =
    { $count ->
        [one] Gasho App ja { $count } kone voidaan päivittää
       *[other] Gasho App ja { $count } konetta voidaan päivittää
    }
machines-can-update =
    { $count ->
        [one] { $count } kone voidaan päivittää
       *[other] { $count } konetta voidaan päivittää
    }
machines-update-all = Päivitä kaikki
machines-checking = Tarkistetaan uusimpia versioita
machines-all-latest = Kaikki on ajan tasalla
machines-updating = Päivitetään
machines-restarting = Käynnistetään uudelleen
machines-coming = Asennetaan Daemonia

## The page of a machine

machines-not-reached = Jos virta ja verkko ovat kunnossa, käynnistä Daemon uudelleen.
machines-restart = Käynnistä Daemon uudelleen
machines-software = Ohjelmistot
machines-screen = Näytön ohjaus
machines-connection = Yhteys ja versiot
machines-edit = Muokkaa
machines-unregister-title = Poistetaanko ”{ $name }” rekisteristä?

## The devices that are no machine

machines-devices = Muut laitteet
machines-device-add = Lisää laite
machines-devices-none = Rekisteröityjä laitteita ei ole.
machines-device-add-title = Lisää laite
machines-device-add-note = Avaa Gasho uudella laitteella ja anna relepalvelimen osoite ja tämä koodi.
machines-device-address = Osoite
machines-device-code = Rekisteröintikoodi

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Päivitetäänkö versioon { $version }?
machines-update-one = Päivitetäänkö { $name } versioon { $version }?
machines-update-one-close = Päivitetäänkö { $name } versioon { $version }?
machines-update-lock = Gashoa ei voi käyttää, ennen kuin päivitys on valmis (1–2 minuuttia).
machines-update-goes-on = Istunnot jatkuvat.
machines-update-app-last = Lopuksi Gasho App käynnistetään uudelleen.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = koneet päivitä päivitys Gasho App Daemon Senju agentit kirjaudu kirjautuminen rekisteröintikoodi
machines-shown-once-connected = Näkyy, kun yhteys relepalvelimeen on muodostettu.
machines-none = Ei vielä koneita
machines-count = { $count ->
    [one] { $count } kone
   *[other] { $count } konetta
}
machines-lost-relay = Ei yhteyttä relepalvelimeen
machines-offline = Yhteys relepalvelimeen puuttuu
machines-db-failing = Relepalvelin ei voi kirjoittaa tietokantaansa
machines-does-not-check = Tämä relepalvelin ei tarkista uusimpia versioita
machines-lost-note = Se käynnistyi uudelleen yli 2 minuuttia sitten, eikä siihen saada vieläkään yhteyttä. Katso koneen lokia.
machines-lost-relay-note = Se käynnistyi uudelleen yli 2 minuuttia sitten, eikä siihen saada vieläkään yhteyttä. Katso lokia relepalvelimen koneelta.
machines-db-failed = Tietokantaan (hub.db) ei ole voitu kirjoittaa (kesto { $elapsed }, viimeisin virhe { $ago }). Sivut päivittyvät ja toimivat edelleen, mutta tänä aikana tapahtumat, ilmoitukset ja toiminnot eivät tallennu. Tarkista relepalvelimen koneelta vapaa levytila ja se, voiko tiedostoon hub.db kirjoittaa.
machines-agy-needs-relay = Käyttö edellyttää relepalvelimen päivitystä vähintään versioon { $version }
machines-update-relay-title = Päivitetäänkö relepalvelin versioon { $version }?
machines-revert-relay-title = Palautetaanko relepalvelimen versio { $version }?
machines-restart-note = Istunnot jatkuvat. Uudelleenkäynnistyksen aikana (noin 10 sekuntia) Gasho ei saa tietoja tältä koneelta.

machines-gassho-on = Gassho-tila päällä
machines-gassho-turn-off = Poista käytöstä
machines-gassho-switched-on = Gassho-tila on päällä. 🙏 on vastausten ainoa emoji.
machines-gassho-switched-off = Gassho-tila on pois päältä.
machines-gassho-not-saved = Gassho-tilan asetuksen tallennus ei onnistunut. { $error }
