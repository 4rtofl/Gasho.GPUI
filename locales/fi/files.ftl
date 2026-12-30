# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Tiedostot
files-new = Uusi tiedosto
files-new-tip = Luo uusi tiedosto tähän kansioon
files-edit = Muokkaa
files-edit-tip = Muokkaa tätä tiedostoa
files-edit-read-only = Tähän tiedostoon ei voi kirjoittaa (vain luku)
files-stop-editing = Peruuta
files-save-tip = Tallenna (Ctrl+S, ⌘S)

## A new file

files-new-name = Uuden tiedoston nimi (tiedosto luodaan tähän kansioon)
files-create = Luo
files-creating = Luodaan…
files-not-created = Tiedoston luonti ei onnistunut.
files-name-missing = Anna tiedostolle nimi.
files-name-spaces = Tiedoston nimen alussa tai lopussa ei voi olla välilyöntiä.
files-name-not-allowed = Tätä nimeä ei voi käyttää.
files-name-slash = Nimessä ei voi olla merkkiä /. Jos haluat luoda tiedoston toiseen kansioon, avaa ensin se kansio.
files-name-control = Tiedoston nimessä ei voi olla rivinvaihtoja tai ohjausmerkkejä.
files-name-long = Tiedoston nimi on liian pitkä.

## The files of a folder

files-empty-folder = Tämä kansio on tyhjä.
files-truncated = Näytetään { $count } ensimmäistä nimen mukaan.
files-read-at = Ladattu klo { $time }
files-outside = Kansion ulkopuolella
files-outside-tip = Istunnon kansion ulkopuolelle osoittavia linkkejä ei voi avata.
files-broken-link = Rikkinäinen linkki
files-cannot-open = Ei voi avata
files-unsaved = Tallentamatta

## A file

files-changed = Päivitetty { $time }
files-lines = { $count ->
    [one] { $count } rivi
   *[other] { $count } riviä
}
files-crlf = Tämän tiedoston rivinvaihdot ovat CRLF. Ne pysyvät CRLF-muodossa, kun tiedosto tallennetaan.
files-read-only = Vain luku
files-unsaved-changes = Tallentamattomia muutoksia
files-saved = Tallennettu (klo { $time })
files-view = Esikatselu
files-source = Teksti
files-wrap = Rivitä
files-wrap-tip = Rivitä pitkät rivit
files-too-large = Tiedosto on liian suuri näytettäväksi ({ $size }). Teksti voi olla enintään 1 Mt ja kuva enintään 5 Mt.
files-not-text = Tämä ei ole tekstitiedosto (se on binaaritiedosto tai sen merkistö ei ole UTF-8), joten sitä ei näytetä.
files-empty-file = Tämä tiedosto on tyhjä.
files-encoding-auto = Automaattinen
files-view-only = Vain katselu
files-view-only-tip = Vain oikein UTF-8:na luettavia tiedostoja voi muokata ja tallentaa
files-crlf-view-only = Tässä tiedostossa on CRLF-rivinvaihdot.
files-loading = Ladataan…
files-line-too-long = Rivi on liian pitkä, joten tekstiä ei näytetä. Jos merkistökoodaus on väärä, valitse toinen yllä olevasta kentästä.
files-not-text-in-encoding = Tiedostoa ei voi lukea tekstinä, joten sitä ei näytetä. Kokeile valita toinen merkistökoodaus yllä olevasta kentästä.

## Saving a file

files-not-saved = Tiedoston tallennus ei onnistunut.
files-conflict = Tiedosto on muuttunut sen jälkeen, kun aloitit muokkaamisen (Claude on ehkä muuttanut sitä). Jos korvaat sen, nämä muutokset häviävät.
files-conflict-refused = Tiedostoa ei tallennettu. Se on muuttunut sen jälkeen, kun aloitit muokkaamisen (Claude on ehkä muuttanut sitä). Jos korvaat sen, nämä muutokset häviävät.
files-overwrite = Korvaa
files-discard-and-reload = Hylkää muokkaukset ja lataa uudelleen
files-discard-and-reload-question = Hylätäänkö muokkaukset ja ladataan nykyinen tiedosto?
files-discard-question = Hylätäänkö tallentamattomat muutokset ja lopetetaan muokkaus?
files-leave-title = Poistutaanko sivustolta?
files-leave-detail = Tekemiäsi muutoksia ei ehkä tallenneta.
files-leave = Poistu
files-view-not-kept = Tiedostojen näyttötavan tallennus ei onnistunut. { $error }

## A picture

files-image-loading = Ladataan kuvaa…
files-image-format = Tämän muodon kuvia ei voi näyttää ({ $type }).
files-image-unreadable = Kuvan tietojen luku ei onnistunut.
files-image-not-decoded = Kuvan purku ei onnistunut. { $error }
files-image-not-read = Tätä ei voitu lukea kuvana, joten sitä ei näytetä.
files-image-too-large = Kuva on liian suuri näytettäväksi ({ $size }). Kuva voi olla enintään 5 Mt.
files-image-previous = Edellinen kuva (←)
files-image-next = Seuraava kuva (→)
files-image-scale = Zoomaus
files-image-fit = Sovita
files-image-fit-tip = Palauta koko, jossa koko kuva mahtuu näkyviin

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Takaisin istuntoon
files-panel-width-not-kept = Paneelin leveyden tallennus ei onnistunut. { $error }
files-session-not-found = Istuntoa ei löydy. Se on päättynyt, tai työpalvelimen { $name } gasho-daemon ei ole yhteydessä.
files-session-not-found-unnamed = Istuntoa ei löydy. Se on päättynyt, tai tämän työpalvelimen gasho-daemon ei ole yhteydessä.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Pääte
files-terminal-end = Lopeta shell
files-terminal-opening = Avataan…
files-terminal-reopen = Avaa uudelleen
files-terminal-reconnecting = Yhdistetään uudelleen Gasho-palvelimeen…
files-terminal-exited = Shell on päättynyt.
files-terminal-exited-code = Shell on päättynyt (paluukoodi { $code }).
files-terminal-exited-error = Pääte on päättynyt: { $error }
files-terminal-not-opened = Päätteen avaus ei onnistunut.
files-terminal-hub-old = Tämä gasho-hub ei tue päätteitä. Päivitä gasho-hub.
files-terminal-not-permitted = Lisäosalla { $plugin } ei ole lupaa avata päätettä (permissions tiedostossa gasho-plugin.json).
files-terminal-server-unknown = Tätä työpalvelinta ei tunneta.
files-terminal-daemon-old = Tämän työpalvelimen gasho-daemon on liian vanha avaamaan päätettä. Päivitä gasho-daemon.
files-terminal-no-session = Tätä istuntoa ei ole työpalvelimella.
