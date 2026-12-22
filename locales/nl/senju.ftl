# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Bekijken
senju-level-operate = Bedienen
senju-level-use = Gebruiken
senju-level-view-note = Maakt schermafbeeldingen en zoomt daarop in
senju-level-operate-note = Klikt, typt, scrolt enzovoort (inclusief bekijken)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Toestemming voor scherm
senju-ask-view = Het scherm van { $device } bekijken
senju-ask-operate = Het scherm van { $device } bedienen
senju-ask-use = Het scherm van { $device } gebruiken
senju-ask-operate-note = Bij bedienen hoort ook bekijken.
senju-ask-held = “{ $session }” heeft nu de bediening. Als je die naar deze sessie verplaatst, kan de andere sessie het scherm niet meer bedienen.
senju-answer-once = Alleen deze keer
senju-answer-once-tip = Staat het alleen deze ene keer toe
senju-answer-session = Voor deze sessie
senju-answer-session-view-tip = Het scherm bekijken voor de rest van deze sessie
senju-answer-session-operate-tip = Het scherm bedienen voor de rest van deze sessie
senju-answer-session-use-tip = Het scherm gebruiken voor de rest van deze sessie
senju-answer-move = Verplaatsen naar deze sessie
senju-answer-move-tip = Verplaatst de bediening naar deze sessie
senju-ask-refuse = Weigeren
senju-ask-refuse-tip = Weigert het en vraagt het niet opnieuw in deze sessie. { $agent } krijgt te zien wat je erbij schrijft.

## What a session is allowed, on its card on the home

senju-revoke = Intrekken
senju-grant = Scherm toestaan
senju-not-revoked = Intrekken is niet gelukt.
senju-connection-lost = De verbinding is verbroken, dus het resultaat is onbekend.

## The dialog that allows a session a screen

senju-grant-heading = Scherm toestaan
senju-grant-note = Laat deze sessie het scherm van het gekozen apparaat gebruiken tot de sessie eindigt. Je kunt dit op elk moment intrekken op de kaart van de sessie.
senju-grant-device = Apparaat
senju-grant-no-device = Er zijn geen apparaten met Senju.
senju-grant-device-off = Het apparaat staat op “{ $policy }”
senju-grant-level = Wat de sessie mag
senju-grant-moves = “{ $session }” heeft nu de bediening. Als je dit toestaat, gaat de bediening naar deze sessie.
senju-grant-confirm = Toestaan
senju-grant-move = Verplaatsen vanuit { $session }
senju-not-granted = Toestaan is niet gelukt.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Gestopt
senju-needs-human = Actie nodig bij het apparaat
senju-stopped-note = De stopschakelaar staat aan. Alle aanroepen van de schermtools worden geweigerd en gegeven toestemmingen zijn vervallen.
senju-operator = Sessie met de bediening: { $session }
senju-policy-heading = Wat sessies mogen
senju-policy-off = Niet toestaan
senju-policy-off-note = Geen enkele sessie mag het scherm gebruiken, en er wordt ook niet om gevraagd
senju-policy-ask = Altijd vragen
senju-policy-ask-note = Vraagt in elke sessie om toestemming, voor zowel bekijken als bedienen
senju-policy-view = Bekijken toestaan
senju-policy-view-note = Staat bekijken toe zonder te vragen, maar vraagt toestemming voor bedienen
senju-policy-operate = Bedienen toestaan
senju-policy-operate-note = Staat zowel bekijken als bedienen toe zonder te vragen
