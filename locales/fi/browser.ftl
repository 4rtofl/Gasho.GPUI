# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Avaa IntegratedBrowser
browser-close = Sulje IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Uusi välilehti
browser-close-tab = Sulje välilehti
browser-widen = Laajenna keskustelun päälle
browser-put-beside = Palauta keskustelun viereen
browser-go-forward = Eteenpäin
browser-stop-loading = Pysäytä
browser-more-actions = Lisää
browser-address-hint = URL tai portin numero

## The menu

browser-page-width = Sivun leveys
browser-width-of-panel = Paneelin leveys
browser-width-of-tablet = Tabletti
browser-width-of-phone = Puhelin
browser-open-in-default = Avaa oletusselaimessa
browser-clear-site-data = Poista evästeet ja tallennetut tiedot

## The pages offered

browser-ports = Käytössä olevat portit
browser-ports-of = Käytössä olevat portit työpalvelimella { $server }
browser-recent-pages = Viimeisimmät sivut

## Why there is no page

browser-starting = Avataan selainta…
browser-not-opened = Selaimen avaaminen ei onnistunut
browser-no-chromium = Chromiumia ei ole asennettu
browser-needs-chromium = Selaimen käyttö vaatii, että Chromium ladataan työpalvelimelle { $server }.
browser-fetch-chromium = Lataa Chromium
browser-fetching-chromium = Ladataan Chromiumia
browser-unreachable = Ei yhteyttä osoitteeseen { $place }
browser-port-unused = Mikään ohjelma työpalvelimella { $server } ei kuuntele tätä porttia.
browser-open-place = Avaa { $place }
browser-reconnecting = Yhdistetään uudelleen Gasho-palvelimeen…
browser-server-unknown = Tästä työpalvelimesta ei ole tietoja.
browser-old-daemon = Tämän työpalvelimen gasho-daemon on liian vanha selaimen avaamiseen. Päivitä gasho-daemon.
browser-session-gone = Tätä istuntoa ei ole työpalvelimella.

## Errors

browser-only-web = Vain http- ja https-osoitteita voi avata.
browser-address-unreadable = Osoitetta ei voi lukea.
browser-address-too-long = Osoite on liian pitkä.
browser-not-copied = Kopiointi ei onnistunut. { $error }
browser-copied-in-part = Valittu teksti on pitkä, joten siitä kopioitiin vain ensimmäiset 100{ "\u00A0" }000 merkkiä.
browser-paste-too-long = Liitettävä teksti on liian pitkä (enintään 64 kt).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Vain ensimmäinen vaihtoehto näytetään
   *[other] Vain { $count } ensimmäistä vaihtoehtoa näytetään
}

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Poistetaanko evästeet ja tallennetut tiedot?
browser-data-note = Istunnon ”{ $session }” selaimessa avatuista sivustoista kirjaudutaan ulos.
browser-data-clear-now = Poista
browser-data-clearing = Poistetaan…
browser-data-not-open = Selain ei ole auki.
