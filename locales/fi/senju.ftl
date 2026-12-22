# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Katselu
senju-level-operate = Ohjaus
senju-level-use = Käyttö
senju-level-view-note = Ottaa näyttökuvia ja suurentaa niitä
senju-level-operate-note = Napsauttaa, kirjoittaa, vierittää ja niin edelleen (sisältää katselun)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Näyttölupa
senju-ask-view = Laitteen { $device } näytön katselu
senju-ask-operate = Laitteen { $device } näytön ohjaus
senju-ask-use = Laitteen { $device } näytön käyttö
senju-ask-operate-note = Ohjaus sisältää katselun.
senju-ask-held = ”{ $session }” ohjaa nyt. Jos siirrät ohjauksen tähän istuntoon, toinen istunto menettää sen.
senju-answer-once = Vain tämän kerran
senju-answer-once-tip = Sallii vain tällä kertaa
senju-answer-session = Tämän istunnon ajan
senju-answer-session-view-tip = Näytön katselu tämän istunnon loppuun asti
senju-answer-session-operate-tip = Näytön ohjaus tämän istunnon loppuun asti
senju-answer-session-use-tip = Näytön käyttö tämän istunnon loppuun asti
senju-answer-move = Siirrä tähän istuntoon
senju-answer-move-tip = Siirtää ohjauksen tähän istuntoon
senju-ask-refuse = Kiellä
senju-ask-refuse-tip = Kieltää eikä kysy uudelleen tässä istunnossa. Mukaan kirjoittamasi teksti välitetään agentille { $agent }.

## What a session is allowed, on its card on the home

senju-revoke = Peru lupa
senju-grant = Salli näyttö
senju-not-revoked = Luvan peruminen ei onnistunut.
senju-connection-lost = Yhteys katkesi, joten tulos ei ole tiedossa.

## The dialog that allows a session a screen

senju-grant-heading = Salli näyttö
senju-grant-note = Antaa tämän istunnon käyttää valitsemasi laitteen näyttöä, kunnes istunto päättyy. Voit perua luvan milloin tahansa istunnon kortista.
senju-grant-device = Laite
senju-grant-no-device = Yhdessäkään laitteessa ei ole Senjua.
senju-grant-device-off = Laitteen asetus on ”{ $policy }”
senju-grant-level = Mitä se voi tehdä
senju-grant-moves = ”{ $session }” ohjaa nyt. Jos sallit tämän, ohjaus siirtyy tähän istuntoon.
senju-grant-confirm = Salli
senju-grant-move = Siirrä istunnosta { $session }
senju-not-granted = Salliminen ei onnistunut.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Pysäytetty
senju-needs-human = Vaatii toimia laitteella
senju-stopped-note = Pysäytyskytkin on päällä. Kaikki näyttötyökalujen kutsut torjutaan, eivätkä annetut luvat ole enää voimassa.
senju-operator = Ohjaava istunto: { $session }
senju-policy-heading = Mitä istunnoille sallitaan
senju-policy-off = Älä salli
senju-policy-off-note = Mikään istunto ei voi käyttää näyttöä eikä pyydä lupaa siihen
senju-policy-ask = Kysy aina
senju-policy-ask-note = Kysyy jokaisessa istunnossa luvan sekä katseluun että ohjaukseen
senju-policy-view = Salli katselu
senju-policy-view-note = Sallii katselun kysymättä ja kysyy luvan ohjaukseen
senju-policy-operate = Salli ohjaus
senju-policy-operate-note = Sallii sekä katselun että ohjauksen kysymättä
