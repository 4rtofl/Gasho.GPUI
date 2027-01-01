# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } s
visuals-minutes-seconds = { $minutes } min { $seconds } s
visuals-minutes = { $minutes } min
visuals-hours-minutes = { $hours } h { $minutes } min
visuals-hours = { $hours } h

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Näytä taulukko
visuals-hide-table = Piilota taulukko
visuals-copy-json = Kopioi JSON
visuals-json-copied = Kopioitu
visuals-source = Lähde:{ " " }
visuals-being-made = Valmistellaan kaaviota…
visuals-being-made-named = Valmistellaan kaaviota… ({ $name })
visuals-not-drawn = Kaavion piirto ei onnistunut
visuals-not-drawn-named = Kaavion piirto ei onnistunut ({ $name })
visuals-more-reasons = { $count ->
    [one] { $count } muu
   *[other] { $count } muuta
}
visuals-show-block = Näytä alkuperäinen lohko

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Ei tietoja
visuals-too-little-data = Liian vähän tietoja
visuals-total = Yhteensä
visuals-unit = kpl
visuals-trend = Kehitys
visuals-traffic = Liikenne
visuals-earnings = Tuotot
visuals-last-range = viimeiset{ " " }
visuals-share-of-total = Osuus { $share }
visuals-point = Piste { $number }
visuals-nth = Piste { $number }
visuals-since-previous-period = vs. edellinen jakso
visuals-item = Kohde
visuals-value = Arvo
visuals-previous-value = Edellinen
visuals-period = Jakso
visuals-share = Osuus
visuals-date = Päivä
visuals-interval = Väli
visuals-stage = Vaihe
visuals-count = Määrä
visuals-of-previous-stage = Edellisestä
visuals-of-first-stage = Ensimmäisestä
visuals-revenue-source = Lähde
visuals-amount = Summa
visuals-since-previous = Vs. edellinen
visuals-open = Avaus
visuals-high = Ylin
visuals-low = Alin
visuals-close = Päätös
visuals-volume = Vaihto
visuals-conversion = kokonaiskonversio
visuals-biggest-drop = Suurin pudotus:{ " " }
visuals-to-next-stage = Seuraavaan

## A chart of the prices of a stock

visuals-candles-no-price = Ei tietoja
visuals-candles-as-of = Tilanne { $date }
visuals-candles-volume = { " " }· Vaihto { $volume }
visuals-candles-waiting = Odotetaan tietoja
visuals-candles-no-readout = Ei OHLCV-tietoja
visuals-candles-loading = Ladataan tietoja…
visuals-candles-error = Kaaviota ei voi piirtää
visuals-candles-all = Kaikki
visuals-candles-zoom = Zoomaa vierittämällä
visuals-candles-pan = Siirrä vetämällä
visuals-candles-reset = Palauta kaksoisnapsauttamalla
visuals-candles-reset-zoom = Palauta zoomaus

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Yhteensä { $total }
visuals-table-range = Taulukossa on jakso ”{ $range }” (muut: { $others })
visuals-table-latest = Vain { $shown } uusinta pistettä (kaikkiaan { $count })
visuals-table-range-latest = Taulukossa on jakso ”{ $range }” (muut: { $others }), siitä vain { $shown } uusinta pistettä (kaikkiaan { $count })
visuals-table-days = { $from } – { $to }: yhteensä { $total }, aktiivisia päiviä { $count } (taulukossa { $top } vilkkainta)
visuals-table-tab = Taulukossa on ”{ $range }”
visuals-table-earnings = { $period }: yhteensä { $total }
visuals-table-earnings-previous = { $period }: yhteensä { $total } (edellinen jakso: { $previous })
visuals-table-bars = Taulukossa on { $shown } uusinta pylvästä (kaikkiaan { $count })

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Etsi riveistä…
visuals-rows-count = { $count ->
    [one] { $count } rivi
   *[other] { $count } riviä
}
visuals-rows-selected = { $count } valittu
visuals-rows-clear-selection = Tyhjennä
visuals-rows-default-order = Lajittelu: oletus
visuals-rows-sort-by = Lajittelu: { $column }
visuals-rows-no-results = Ei tuloksia
visuals-rows-empty = Täällä ei ole vielä mitään.
visuals-rows-no-matches = Mikään rivi ei vastaa hakua ”{ $query }”.
visuals-rows-clear-search = Tyhjennä haku
visuals-rows-showing = Näytetään { $shown }/{ $total }
visuals-rows-show-more = Näytä { $count } lisää

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Merkkijono vaaditaan.
visuals-check-text = On oltava merkkijono, joka ei ole tyhjä.
visuals-check-number-missing = Luku vaaditaan.
visuals-check-number = On oltava luku.
visuals-check-number-quoted = Tämä luku on kirjoitettu merkkijonona. Poista lainausmerkit.
visuals-check-number-from-zero = On oltava luku, joka on vähintään 0.
visuals-check-amount = On oltava vähintään 0.
visuals-check-negative = Negatiivisia arvoja ei voi käyttää.
visuals-check-text-or-number = On oltava merkkijono tai luku.
visuals-check-flag = On oltava true tai false.
visuals-check-list-missing = Taulukko (array) vaaditaan.
visuals-check-list = On oltava taulukko (array).
visuals-check-list-short = { $count ->
    [one] Vaatii vähintään { $count } kohteen.
   *[other] Vaatii vähintään { $count } kohdetta.
}
visuals-check-numbers = On oltava lukujen taulukko (array).
visuals-check-texts = On oltava merkkijonojen taulukko (array).
visuals-check-object = On oltava objekti.
visuals-check-shape = On kirjoitettava muodossa { $shape }.
visuals-check-one-of = On oltava jokin näistä: { $values }.
visuals-check-unit = On oltava enintään 8 merkin merkkijono.
visuals-check-currency = On oltava kolmikirjaiminen ISO 4217 -koodi, kuten JPY tai USD.
visuals-check-currency-unused = Valuuttaa ei käytetä, koska style ei ole currency.
visuals-check-digits = On oltava kokonaisluku 0–6.
visuals-check-sorted = Lajiteltiin päivämäärän mukaan.
visuals-check-same-date = { $count ->
    [one] { $count } päivämäärä toistui, joten myöhempi säilytettiin.
   *[other] { $count } päivämäärää toistui, joten myöhemmät säilytettiin.
}
visuals-check-trend-short = Pientä viivaa ei piirretä, koska lukuja on alle { $count }.
visuals-check-trend-labels = Kohteita on oltava yhtä monta kuin trend-taulukossa.
visuals-check-trend-missing = Kehityksen luvut vaaditaan taulukkona (array).
visuals-check-bad-metric = ”{ $name }” vaikuttaa mittarilta, jonka kasvu on huono asia. Jos näin on, aseta "goodWhen": "down".
visuals-check-bad-amount = ”{ $name }” vaikuttaa määrältä, jonka kasvu on huono asia. Jos näin on, aseta "goodWhen": "down".
visuals-check-bad-money = ”{ $name }” vaikuttaa rahasummalta, jonka kasvu on huono asia. Jos näin on, aseta "goodWhen": "down".
visuals-check-too-many = Kohteita voi olla enintään 8, jotta mikään väri ei toistu. Yhdistä pienet kohteeksi ”Muut”.
visuals-check-many-stats = Näitä on { $count }. Vähintään 5 on helpompi lukea taulukosta.
visuals-check-many-series = Yli 5 sarjaa on vaikea erottaa toisistaan värin perusteella.
visuals-check-many-channels = Yli 5 lähdettä on vaikea erottaa toisistaan värin perusteella.
visuals-check-many-bars = Kohteita on { $count }. Jos niitä on yli 24, osa kaavion alla olevista selitteistä jää pois.
visuals-check-many-slices = Kohteita on { $count }. Vähintään 6 kohteen kulmia on vaikea erottaa toisistaan, joten bar-chart on parempi valinta.
visuals-check-many-ranges = Vähintään 5 jakson painikkeet eivät mahdu kapealle näytölle.
visuals-check-many-points = Pisteitä on { $count }. Enimmäismäärä on { $most }.
visuals-check-key-twice = Avainta ”{ $key }” käytetään kahdesti.
visuals-check-no-value = Piirretään arvona 0, koska arvoa ei ole.
visuals-check-no-series = Tätä avainta ei ole kohdassa series, joten sitä ei piirretä.
visuals-check-negative-bars = Negatiivisia arvoja on { $count }. Pylväskaavio piirtää ne arvona 0, joten esitä kasvu ja lasku tekstinä tai taulukkona.
visuals-check-negative-as-zero = Negatiiviset arvot piirretään arvona 0.
visuals-check-one-slice = Kohteita on vain 1. Jos haluat näyttää osuuden, tee myös loppuosasta kohde.
visuals-check-total-zero = Kaaviota ei voi piirtää, koska summa on 0.
visuals-check-more-than-before = Tämä on enemmän kuin edellisessä vaiheessa ({ $stage }), joten hävikin osuus on negatiivinen. Jos määrä ei pienene joka vaiheessa, bar-chart on parempi valinta.
visuals-check-ranges = On kirjoitettava muodossa { "{" } "<jakso>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = Jaksoa ”{ $range }” ei ole kohdassa ranges, joten näytetään ensimmäinen jakso.
visuals-check-point = On kirjoitettava muodossa { "{" } "label", "values": { "{" } "<id>": luku { "}" } { "}" }.
visuals-check-heatmap-unit = Työkaluvihjeitä on helpompi lukea, kun unit kertoo, mitä lasketaan, esimerkiksi ”committia” tai ”istuntoa”.
visuals-check-heatmap-long = Vain uusimmat 53 viikkoa piirretään.
visuals-check-heatmap-short = Alle 2 viikon jaksossa ei näy säännönmukaisuutta. bar-chart on parempi valinta.
visuals-check-candle = Ylin arvo on avaus- tai päätösarvon alapuolella, tai alin arvo on jommankumman yläpuolella.
visuals-check-more-candles = Hinnat ovat ristiriidassa vielä { $count } muussakin pylväässä.
visuals-check-many-columns = Sarakkeita voi olla enintään { $count }.
visuals-check-many-rows = Rivejä voi olla enintään { $count }.
visuals-check-many-cells = Soluja on { $count }. Enimmäismäärä on { $most }.
visuals-check-format-unused = Kohtaa format ei käytetä, koska tämä ei ole number- tai sparkline-sarake.
visuals-check-good-when-unused = Kohtaa goodWhen ei käytetä, koska tämä ei ole delta-sarake.
visuals-check-no-column = Tätä avainta ei ole kohdassa columns, joten sitä ei näytetä.
visuals-check-no-sort-column = Avainta ”{ $key }” ei ole kohdassa columns, joten rivejä ei lajitella.
visuals-check-sort-sparkline = sparkline-sarakkeen mukaan ei voi lajitella.
visuals-check-json-too-large = JSON on yli { $size } kt. Käytä vähemmän pisteitä tai ryhmittele ne.
visuals-check-json = JSONin luku ei onnistu: { $error }
visuals-check-json-trailing-comma = JSONin luku ei onnistu. Poista ”,” viimeisen kohteen jäljestä.
visuals-check-json-comment = JSONin luku ei onnistu. JSONissa ei voi olla kommentteja.
visuals-check-json-object = On oltava JSON-objekti ({ "{" } … { "}" }).
visuals-check-no-component = Komponentin nimi vaaditaan ({ $names }).
visuals-check-unknown-component = Komponenttia ”{ $component }” ei ole ({ $names }).
visuals-check-live-line-chart = { $component }: ei voi käyttää vastauksessa, koska se tarvitsee lähteen, joka lähettää tietoja jatkuvasti (suunnitellaan erikseen vaiheessa 3). Käytä menneille tiedoille interactive-area-chartia.
visuals-check-pull-to-refresh = { $component }: tämä on päivittämiseen alas vetämällä, ei tietojen näyttämiseen.
visuals-check-version = Muodon versio on 1.
visuals-check-title = Kun otsikko (title) on mukana, kaavion aihe selviää lukematta tekstiä.
visuals-check-source = Kun lukujen lähde (source) on mukana, lukija voi tarkistaa ne.
visuals-check-key-unused = Tämä komponentti ei käytä tätä, joten se ohitetaan.
