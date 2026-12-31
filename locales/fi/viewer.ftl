# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Avaa katseluohjelmassa
viewer-close = Sulje (Esc)
viewer-open-elsewhere = Avaa toisessa sovelluksessa
viewer-open-elsewhere-tip = Tallenna tälle laitteelle vain luku -muodossa ja avaa käyttöjärjestelmän oletussovelluksessa
viewer-opening = Avataan…
viewer-opened = Tiedosto annettiin toiselle sovellukselle. Jos se ei avaudu, avaa tallennettu tiedosto itse: { $file }
viewer-not-opened = Tiedostoa ei voitu avata toisessa sovelluksessa: { $error }
viewer-folder-not-made = Tallennuskansiota ei voitu luoda: { $error }
viewer-save = Tallenna
viewer-save-tip = Tallenna tälle laitteelle
viewer-save-tip-busy = Toista tiedostoa tallennetaan. Voit tallentaa tämän, kun se on valmis.
viewer-saving = Tallennetaan…
viewer-kind = { $extension }-tiedosto
viewer-kind-unknown = Tiedosto
viewer-loading = Ladataan…
viewer-empty = Tiedosto on tyhjä.
viewer-offline = Työpalvelin on offline-tilassa, joten tiedostoa ei voi lukea. Avaa se uudelleen, kun palvelin on yhteydessä.
viewer-too-large = Tiedosto on yli 50 Mt, joten sen sisältöä ei näytetä. Tallenna se tälle laitteelle valitsemalla ”Tallenna”.
viewer-text-too-large = Tiedosto on liian suuri, joten sen sisältöä ei näytetä. Teksti voi olla enintään 1 Mt.
viewer-not-shown = Tämän muotoisten tiedostojen sisältöä ei voi näyttää.
viewer-not-shown-large = Tämän muotoisten tiedostojen sisältöä ei voi näyttää. (Tekstitiedosto voi olla enintään 1 Mt.)
viewer-not-text = Sisältöä ei voi näyttää, koska sitä ei voi lukea UTF-8-tekstinä. Tiedostossa on eri merkistökoodaus tai se ei ole tekstiä.
viewer-reader-stopped = Tiedostoa ei voitu avata. Sisältöä lukeva prosessi pysähtyi kesken.
viewer-timed-out = Tiedostoa ei voitu avata. Sisältöä ei saatu luettua 30 sekunnissa, joten lukeminen lopetettiin.
viewer-given-up = Tiedoston lukeminen lopetettiin.

## A 3D model

viewer-model-broken = Tiedostoa ei voitu avata, koska se on vioittunut.
viewer-model-empty = Ei voi näyttää, koska tiedostossa ei ole 3D-pintoja.
viewer-model-too-fine = Ei voi näyttää, koska malli on liian yksityiskohtainen.
viewer-model-too-complex = Ei voi näyttää, koska malli on liian monimutkainen.
viewer-model-version = glTF { $version } -tiedostoja ei voi näyttää. Vain versiota 2 tuetaan.
viewer-model-needs = Ei voi näyttää, koska tiedosto käyttää laajennusta { $name }, jota ei tueta.
viewer-model-elsewhere = Ei voi näyttää, koska osa sisällöstä on toisessa tiedostossa.
viewer-model-size = Syvyys { $depth } × leveys { $width } × korkeus { $height }
viewer-model-size-meters = Syvyys { $depth } × leveys { $width } × korkeus { $height } m
viewer-model-size-tip = Tiedosto ei kerro pituuksien yksikköä eikä sitä, mikä suunta on ylös. Useimmat 3D-tulostusohjelmat lukevat ne millimetreinä. Mallissa { $up } osoittaa ylös.
viewer-model-size-meters-tip = Pituudet luetaan metreinä glTF:n mukaisesti. Jotkin ohjelmat vievät ne millimetreinä muuntamatta.
viewer-model-triangles = Kolmioita: { $count }
viewer-model-pictures-missing = Tekstuurit, joita ei voi lukea, näytetään pelkkinä väreinä.
viewer-model-front = Edestä
viewer-model-front-tip = Katso edestä niin, että koko malli näkyy
viewer-model-top = Ylhäältä
viewer-model-top-tip = Katso ylhäältä niin, että koko malli näkyy
viewer-model-side = Sivulta
viewer-model-side-tip = Katso oikealta niin, että koko malli näkyy
viewer-model-flat-tip = Malli on litteä, eikä sitä näe tästä suunnasta

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Nimeä ei ilmoitettu
viewer-font-weight = Paksuus
viewer-font-weights = { $min }–{ $max } (näytteessä { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Tekijä
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Lisenssi
viewer-font-not-said = Ei ilmoitettu
viewer-font-field = Kirjoita näyteteksti
viewer-font-absent = Fontista puuttuu: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = latinalaiset kirjaimet
viewer-font-digits = numerot
viewer-font-hiragana = hiragana
viewer-font-kanji = kanji
viewer-font-missing = □ tarkoittaa merkkiä, jota tässä fontissa ei ole.
viewer-font-colored = Väreillä tai kuvina piirrettyjä merkkejä ei voi näyttää oikein.
viewer-font-broken = Tiedostoa ei voitu avata. Se on vioittunut tai ei ole fonttitiedosto.
viewer-font-only-images = Fontteja, joiden merkit ovat kuvia, ei voi näyttää.
viewer-font-too-detailed = Fonttia ei voi näyttää, koska sen merkit ovat liian yksityiskohtaisia.
viewer-font-text-too-long = Näin pitkää tekstiä ei voi näyttää, koska fontin merkit ovat yksityiskohtaisia. Kokeile lyhyempää tekstiä.

viewer-book-broken = Tiedostoa ei voitu avata. Se on vioittunut tai ei ole EPUB-tiedosto.
viewer-book-drm = Tätä e-kirjaa ei voi avata, koska se on suojattu DRM:llä, joka estää kopioinnin.
viewer-book-no-chapter = Tekstiä ei voi näyttää, koska tämän luvun tiedostoa ei voi lukea.
viewer-book-empty-chapter = Tässä luvussa ei ole näytettävää tekstiä.
viewer-book-broken-chapter = Tämän luvun tiedosto on vioittunut, joten siitä näytetään vain se osa, joka voitiin lukea.
viewer-book-long-chapter = Tämä luku on pitkä, joten siitä näytetään vain alkuosa.
viewer-book-many-pictures = Joitakin kuvia ei näytetä, koska niitä on tässä luvussa paljon tai niiden piirtäminen kestää liian kauan.
viewer-book-no-picture = Kuvaa ei voi näyttää
viewer-book-no-picture-named = Kuvaa ei voi näyttää: { $name }
viewer-book-chapter = Luku { $number }
viewer-book-contents = Sisällys
viewer-book-text = Teksti
viewer-book-previous = Edellinen luku
viewer-book-next = Seuraava luku
viewer-book-smaller = Pienennä tekstiä
viewer-book-larger = Suurenna tekstiä

viewer-json-search = Hae nimistä ja arvoista
viewer-json-not-found = Ei löytynyt
viewer-json-previous = Edellinen
viewer-json-next = Seuraava
viewer-json-copy-path = Kopioi polku
viewer-json-copy-value = Kopioi arvo
viewer-json-copied = Kopioitu
viewer-json-line-broken = Ei voi lukea JSONina
viewer-json-broken = JSON-syntaksi on virheellinen rivillä { $line }. Tiedosto näytetään tekstinä.
viewer-json-broken-large = JSON-syntaksi on virheellinen rivillä { $line }. Tekstinä voi näyttää vain enintään 1 Mt:n tiedostot.
viewer-json-too-many = Tiedostossa on yli 600 000 kohdetta, joten sen sisältöä ei näytetä.
viewer-json-too-large = Tiedosto on liian suuri, joten sen sisältöä ei näytetä. JSON voi olla enintään 10 Mt.
viewer-notebook-not-one = Tämä ei ole kelvollinen Jupyter Notebook. Tiedosto näytetään tekstinä.
viewer-notebook-not-one-large = Tämä ei ole kelvollinen Jupyter Notebook. Tekstinä voi näyttää vain enintään 1 Mt:n tiedostot.
viewer-notebook-old = Tämä Jupyter Notebook on vanhassa muodossa (nbformat 3 tai vanhempi), joten sitä ei voi näyttää soluina. Tiedosto näytetään tekstinä.
viewer-notebook-old-large = Tämä Jupyter Notebook on vanhassa muodossa (nbformat 3 tai vanhempi), joten sitä ei voi näyttää soluina. Tekstinä voi näyttää vain enintään 1 Mt:n tiedostot.
viewer-notebook-empty = Tässä muistikirjassa ei ole soluja.
viewer-notebook-more-cells = { $count ->
    [one] Muistikirja on suuri, joten vielä { $count } solua ei näytetä.
   *[other] Muistikirja on suuri, joten vielä { $count } solua ei näytetä.
}
viewer-notebook-large-cell = Tämä solu on liian suuri, joten sitä ei näytetä.
viewer-notebook-more-results = { $count ->
    [one] Tuloksia on liikaa, joten vielä { $count } tulosta ei näytetä.
   *[other] Tuloksia on liikaa, joten vielä { $count } tulosta ei näytetä.
}
viewer-notebook-more-lines = { $count ->
    [one] Teksti on liian pitkä, joten vielä { $count } riviä ei näytetä.
   *[other] Teksti on liian pitkä, joten vielä { $count } riviä ei näytetä.
}
viewer-notebook-html-cell = Tämä solu on HTML-muodossa, joten sitä ei voi näyttää tässä.
viewer-notebook-html-cell-pictures = Tämä solu on HTML-muodossa, joten siitä näytetään tässä vain kuvat.
viewer-notebook-html-attachment = Tämä liite on HTML-muodossa, joten sitä ei voi näyttää tässä.
viewer-notebook-html-attachment-pictures = Tämä liite on HTML-muodossa, joten siitä näytetään tässä vain kuvat.
viewer-notebook-html-result = Tämä tulos on HTML-muodossa, joten sitä ei voi näyttää tässä.
viewer-notebook-html-result-pictures = Tämä tulos on HTML-muodossa, joten siitä näytetään tässä vain kuvat.
viewer-notebook-attachment-not-shown = Tämä liite ({ $type }) on muodossa, jota ei voi näyttää tässä.
viewer-notebook-result-not-shown = Tämä tulos ({ $type }) on muodossa, jota ei voi näyttää tässä.
viewer-notebook-picture-too-large = Kuva on liian suuri näytettäväksi.
viewer-notebook-picture-not-read = Kuvan näyttäminen ei onnistunut.
viewer-frames-play = Toista
viewer-frames-stop = Pysäytä
viewer-frame-previous = Edellinen ruutu
viewer-frame-next = Seuraava ruutu

viewer-play = Toista
viewer-pause = Keskeytä
viewer-sound-not-played = Ääntä ei voi toistaa. { $why }
viewer-sound-broken = Tätä ääntä ei voi toistaa. Tiedosto on vioittunut, tai sen muotoa ei tueta.
viewer-sound-timed-out = Ääntä ei saatu luettua 30 sekunnissa, joten lukeminen lopetettiin.
viewer-sound-reader-stopped = Ääntä lukeva prosessi pysähtyi kesken.
viewer-sound-no-device = Äänen toistolaitetta ei löytynyt.
viewer-sound-device-busy = Toinen sovellus käyttää äänen toistolaitetta.
viewer-sound-device-failed = Äänen toistolaitetta ei voitu käyttää ({ $error }).
viewer-sound-no-library = Tästä laitteesta puuttuu äänen toistamiseen tarvittava kirjasto (libasound.so.2).
viewer-archive-facts = Tiedostoja: { $count } · purettuna { $size }
viewer-archive-cut = Tiedostoja on liikaa, joten vain rivit 1–{ $count } näytetään.
viewer-archive-empty = Arkistossa ei ole tiedostoja.
viewer-archive-password = Ei voi avata, koska tiedosto on suojattu salasanalla.
viewer-archive-unsupported = Ei voi avata, koska pakkausmenetelmää ei tueta.
viewer-archive-too-much-memory = Ei voi avata, koska se veisi liikaa muistia.
viewer-archive-split = Ei voi avata, koska tämä on vain yksi osa jaetusta arkistosta.
viewer-archive-broken = Tiedostoa ei voitu avata. Sitä ei voi lukea arkistona, ja se voi olla vioittunut.
viewer-archive-broken-file = Tiedostoa ei voitu purkaa arkistosta. Se voi olla vioittunut.
viewer-archive-no-file = Ei voi avata, koska tämä on linkki tai muu kohde, jolla ei ole omaa sisältöä.
viewer-mail-facts = Liitteitä: { $count }
viewer-mail-no-subject = (Ei aihetta)
viewer-mail-from = Lähettäjä
viewer-mail-to = Vastaanottaja
viewer-mail-cc = Cc
viewer-mail-date = Päiväys
viewer-mail-unnamed = Liite { $number }{ $extension }
viewer-mail-no-body = Tässä sähköpostissa ei ole tekstiä.
viewer-mail-only-rtf = Tekstiä ei voi näyttää, koska sen muotoa (RTF) ei tueta.
viewer-mail-sealed = Tekstiä ei voi näyttää, koska se on salattu tai digitaalisesti allekirjoitettu (S/MIME tai PGP).
viewer-mail-cut = Teksti on pitkä, joten vain ensimmäinen 1 Mt näytetään.
viewer-mail-broken = Tiedostoa ei voitu avata. Sitä ei voi lukea sähköpostina, ja se voi olla vioittunut.
viewer-mail-broken-file = Tiedostoa ei voitu poimia sähköpostista. Se voi olla vioittunut.
viewer-mail-no-contents = Tämän tiedoston sisältö ei ole sähköpostissa.
viewer-mail-embedded = Ei voi poimia, koska tämä on tekstiin upotettu kuva tai taulukko.
viewer-image-broken = Kuvaa ei voitu näyttää. Se voi olla vioittunut.
viewer-image-too-large = Kuva on liian suuri, joten sitä ei näytetä.
viewer-inner-save-timed-out = Tallennus ei valmistunut 10 minuutissa, joten se lopetettiin.
viewer-inner-save-stopped = Tiedostoa purkava prosessi pysähtyi kesken.
viewer-video-press = { $name } (toista painamalla)
viewer-full-screen = Koko näyttö
viewer-full-screen-leave = Poistu koko näytöstä
viewer-video-broken = Tätä videota ei voi toistaa. Tiedosto on vioittunut, tai sen muotoa ei tueta.
viewer-video-no-picture = Tässä tiedostossa ei ole videokuvaa.
viewer-video-codec = Tätä videota ei voi toistaa. { $what }-videota ei tueta.
viewer-video-codec-in-webm = Tätä videota ei voi toistaa. { $what }-videota webm-tiedostossa ei tueta.
viewer-video-h264-not-here = Tätä videota ei voi toistaa. Tässä käyttöjärjestelmässä ei voi toistaa H.264-videota. Toinen sovellus voi ehkä avata sen.
viewer-video-h264-no-media-foundation = Tätä videota ei voi toistaa. Tästä Windowsista puuttuu ominaisuus, joka toistaa H.264-videota (Media Foundation).
viewer-video-h264-refused = Tätä videota ei voi toistaa. macOS ei voi toistaa sen H.264-videota ({ $what }).
viewer-video-timed-out = Videota ei saatu luettua 30 sekunnissa, joten lukeminen lopetettiin.
viewer-video-reader-stopped = Videota lukeva prosessi pysähtyi kesken.
viewer-video-silent = Ääntä ei voi toistaa. { $why }
viewer-video-sound-codec = Ei ääntä. { $what }-ääntä ei tueta.
viewer-video-sound-unknown = Ei ääntä. Tämän muotoista ääntä ei tueta.
viewer-video-sound-aac = Ei ääntä. Tällaista AAC-ääntä ei tueta.
viewer-video-sound-aac-channels = Ei ääntä. AAC-ääntä, jossa on vähintään 3 kanavaa, ei tueta.
viewer-video-sound-not-aac = Ei ääntä. Muuta ääntä kuin AAC:tä ei tueta.
viewer-video-sound-opus = Ei ääntä. Tätä Opus-ääntä ei tueta.
viewer-video-sound-opus-channels = Ei ääntä. Opus-ääntä, jossa on vähintään 3 kanavaa, ei tueta.
viewer-video-sound-vorbis = Ei ääntä. Tätä Vorbis-ääntä ei tueta.
viewer-video-sound-in-webm = Ei ääntä. Muuta ääntä kuin Opusta ja Vorbista ei tueta.
viewer-part-whole = Gasho-palvelin ei sallinut tiedoston lukemista keskeltä
viewer-part-changed = Tiedosto muuttui lukemisen aikana
viewer-pdf-broken = Tiedostoa ei voitu avata. Sitä ei voi lukea PDF-tiedostona, ja se voi olla vioittunut.
viewer-pdf-locked = Ei voi avata, koska tiedosto on suojattu salasanalla.
viewer-pdf-unknown-lock = Tätä PDF-tiedostoa ei voi avata, koska sen salaustapaa ei tueta.
viewer-page-not-shown = Tätä sivua ei voi näyttää. { $why }
viewer-page-not-shown-zoomed = Tätä sivua ei voi näyttää tällä suurennuksella. { $why }
viewer-page-timed-out = Sivua ei saatu piirrettyä 30 sekunnissa, joten piirtäminen lopetettiin.
viewer-page-stopped = Sivua piirtävä prosessi pysähtyi kesken.
viewer-page-drawing = Piirretään sivua…
viewer-page-not-shown-short = Ei voi piirtää
viewer-page-drawing-short = Piirretään…
viewer-word-broken = Tiedostoa ei voitu avata. Sitä ei voi lukea Word-tiedostona, ja se voi olla vioittunut tai muussa muodossa.
viewer-word-no-text = Tiedostoa ei voitu avata. Siitä ei voi lukea tekstiä. Se voi olla vioittunut tai sisältää vain kuvia.
viewer-word-95 = Tiedostoa ei voitu avata. Tekstiä ei voi lukea tiedostoista, jotka on tehty Word 95:llä japaniksi tai joillakin muilla kielillä.
viewer-word-doc-note = Tiedosto on vanhassa Word-muodossa, joten siitä näytetään vain teksti ja taulukot. Alkuperäinen näyttää erilaiselta.
viewer-powerpoint-broken = Tiedostoa ei voitu avata. Sitä ei voi lukea PowerPoint-tiedostona, ja se voi olla vioittunut tai muussa muodossa.
viewer-powerpoint-empty = Tiedostossa ei ole dioja.
viewer-powerpoint-ppt-note = Tiedosto on vanhassa PowerPoint-muodossa, joten siitä näytetään vain diojen teksti. Alkuperäinen näyttää erilaiselta.
viewer-chart-not-shown = Tätä kaaviota ei voi näyttää.
viewer-chart-title = Kaavion otsikko
viewer-chart-axis-title = Akselin otsikko
viewer-chart-series = Sarja { $number }
viewer-chart-hundreds = Sadat
viewer-chart-thousands = Tuhannet
viewer-chart-ten-thousands = Kymmenettuhannet
viewer-chart-hundred-thousands = Sadattuhannet
viewer-chart-millions = Miljoonat
viewer-chart-ten-millions = Kymmenet miljoonat
viewer-chart-hundred-millions = Sadat miljoonat
viewer-chart-billions = Miljardit
viewer-chart-trillions = Biljoonat
viewer-zoom = Suurennus
viewer-zoom-in = Lähennä
viewer-zoom-out = Loitonna
viewer-zoom-width = Sovita leveyteen
viewer-zoom-width-tip = Sovita sivujen leveys kehyksen leveyteen
viewer-zoom-whole = Sovita dia
viewer-zoom-whole-tip = Sovita koko dia kehykseen
viewer-slide-previous = Edellinen dia
viewer-slide-next = Seuraava dia
viewer-excel-locked = Ei voi avata, koska tiedosto on suojattu esimerkiksi salasanalla.
viewer-excel-broken = Tiedostoa ei voitu avata. Se on vioittunut tai ei ole Excel-tiedosto.
viewer-excel-too-wide = Ei voi näyttää, koska solut kattavat liian suuren alueen. Avaa tiedosto Excelissä tai vastaavassa valitsemalla ”Avaa toisessa sovelluksessa”.
viewer-sheet-empty = Tässä taulukossa ei ole näytettäviä soluja.
viewer-sheet-not-read = Tätä taulukkoa ei voitu lukea. Katso se valitsemalla ”Avaa toisessa sovelluksessa”.
viewer-sheet-timed-out = Tätä taulukkoa ei saatu luettua 30 sekunnissa, joten lukeminen lopetettiin. Katso se valitsemalla ”Avaa toisessa sovelluksessa”.
viewer-table-cut = Taulukko on suuri, joten vain rivit 1–{ $count } näytetään.
viewer-table-cut-in-row = Taulukko on suuri, joten vain rivit 1–{ $count } näytetään, viimeinen niistä osittain.
viewer-table-cell = Rivi { $row } · { $column }

viewer-database-not-sqlite = Tiedoston avaaminen ei onnistunut. Se on salattu, tai se ei ole SQLite-tietokanta.
viewer-database-broken = Tiedoston avaaminen ei onnistunut. Se on vaurioitunut, joten sitä ei voi lukea.
viewer-database-no-tables = Tässä tietokannassa ei ole tauluja.
viewer-database-table-unread = Tämän taulun rivejä ei voitu lukea.
viewer-database-wal = Tämä tietokanta on WAL-tilassa. Juuri kirjoitetut rivit eivät ehkä vielä näy.
viewer-database-rows = { $count ->
    [one] { $count } rivi
   *[other] { $count } riviä
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ rivi
   *[other] { $count }+ riviä
}
viewer-database-rows-cut = Joitakin rivejä ei näytetä, koska niissä on suuria arvoja.
viewer-database-rows-unread = Joitakin rivejä ei voitu lukea.
viewer-database-cell-unread = Ei voi lukea
viewer-database-cell-text = Teksti, { $size }
viewer-database-cell-binary = Binääri, { $size }
