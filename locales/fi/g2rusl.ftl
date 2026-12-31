# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

g2rusl-show-words = Näytä tekstinä
g2rusl-hide-words = Piilota teksti
g2rusl-copy = Kopioi G2RUSL
g2rusl-stopped = Tällä arvolla ei voi jatkaa. { $why }
g2rusl-guess = Oletettu arvo
g2rusl-omitted = { $count ->
    [one] { $count } muu
   *[other] { $count } muuta
}
g2rusl-other = Muu
g2rusl-other-answer = Kirjoita omin sanoin
g2rusl-yes = Kyllä
g2rusl-no = Ei
g2rusl-send-text = Lähetettävä viesti: { $text }
g2rusl-pull = Vedä: { $label }
g2rusl-sent = Lähetetty
g2rusl-not-connected = Lähetys ei onnistunut, koska yhteyttä ei ole.
g2rusl-maybe-sent = Viesti ei ehkä mennyt perille. Jos sitä ei näy keskustelussa, lähetä se uudelleen.
g2rusl-refused-shell = Viesti, joka alkaa merkillä ”!”, suoritetaan shell-komentona, joten kortti ei voi lähettää sitä.
g2rusl-refused-command = Viesti, joka alkaa merkillä ”/”, suoritetaan agentin komentona, joten kortti ei voi lähettää sitä.
g2rusl-refused-file = Agentti lukee tiedoston tai muun kohteen, jonka nimi on merkin ”@” jäljessä, joten kortti ei voi lähettää viestiä.
g2rusl-pr-not-here = PR:n nykyistä tilaa ei voi lukea tällä työpalvelimella.
g2rusl-pr-not-connected = PR:n nykyistä tilaa ei voi lukea, koska yhteyttä ei ole.
g2rusl-pr-missing = PR:ää ei löytynyt.
g2rusl-pr-unread = PR:n nykyistä tilaa ei voi lukea. { $why }
g2rusl-pr-failed = PR:n nykyisen tilan luku ei onnistunut. Yritetään uudelleen minuutin kuluttua.
g2rusl-unheard = Ääntä ei voitu toistaa. { $why }
g2rusl-sound-no-answer = Äänen toistolaite ei vastaa.
g2rusl-stop-steps = Liikaa laskentaa (vaiheita enintään: { $most }).
g2rusl-stop-calls = Lausekkeet ovat liian syvällä sisäkkäin.
g2rusl-stop-range = range( ) voi luoda enintään { $most } kohdetta.
g2rusl-stop-scan = { ".scan( )" } voi toistaa enintään { $most } kertaa.
g2rusl-stop-unit = Yksikkö on liian pitkä (merkkejä enintään: { $most }).
g2rusl-stop-nesting = Arvot ovat liian syvällä sisäkkäin (tasoja enintään: { $most }).
g2rusl-stop-text = Liikaa näytettävää tekstiä (yhteensä enintään { $most } kt).
g2rusl-stop-parts = Liikaa osia (enintään { $most }).
g2rusl-stop-part-calls = Osia palauttavia funktioita kutsutaan liian monta kertaa (enintään { $most }).
g2rusl-stop-sends = Liikaa painikkeita, jotka lähettävät keskusteluun (enintään { $most }).
g2rusl-stop-bounds = Alue on liian laaja (enintään -{ $most }–{ $most }).
g2rusl-stop-shared-input = Kohteeseen ”{ $name }” on liitetty kaksi osaa.
g2rusl-stop-shapes = Piirroksessa on liikaa muotoja (enintään { $most }).
g2rusl-stop-sound = Ääni on liian pitkä (nuotteja enintään: { $notes }, sekunteja: { $seconds }).
