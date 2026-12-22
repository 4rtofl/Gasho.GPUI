# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Visa
senju-level-operate = Styra
senju-level-use = Använda
senju-level-view-note = Tar skärmbilder och zoomar in på dem
senju-level-operate-note = Klickar, skriver, rullar och så vidare (visning ingår)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Behörighet till skärmen
senju-ask-view = Visa skärmen på { $device }
senju-ask-operate = Styra skärmen på { $device }
senju-ask-use = Använda skärmen på { $device }
senju-ask-operate-note = I styrning ingår även visning.
senju-ask-held = ”{ $session }” styr skärmen nu. Om du flyttar styrningen till den här sessionen kan den andra sessionen inte längre styra skärmen.
senju-answer-once = Bara den här gången
senju-answer-once-tip = Tillåter det bara den här gången
senju-answer-session = Under hela sessionen
senju-answer-session-view-tip = Visa skärmen under resten av sessionen
senju-answer-session-operate-tip = Styra skärmen under resten av sessionen
senju-answer-session-use-tip = Använda skärmen under resten av sessionen
senju-answer-move = Flytta till den här sessionen
senju-answer-move-tip = Flyttar styrningen till den här sessionen
senju-ask-refuse = Neka
senju-ask-refuse-tip = Nekar och frågar inte igen i den här sessionen. { $agent } får det du skriver till.

## What a session is allowed, on its card on the home

senju-revoke = Återkalla
senju-grant = Tillåt en skärm
senju-not-revoked = Kunde inte återkalla tillåtelsen.
senju-connection-lost = Anslutningen bröts, så resultatet är okänt.

## The dialog that allows a session a screen

senju-grant-heading = Tillåt en skärm
senju-grant-note = Låter sessionen använda skärmen på enheten du väljer tills sessionen avslutas. Du kan återkalla det när som helst på sessionens kort.
senju-grant-device = Enhet
senju-grant-no-device = Det finns inga enheter med Senju.
senju-grant-device-off = Enheten är inställd på ”{ $policy }”
senju-grant-level = Vad som tillåts
senju-grant-moves = ”{ $session }” styr skärmen nu. Om du tillåter det här flyttas styrningen till den här sessionen.
senju-grant-confirm = Tillåt
senju-grant-move = Flytta från { $session }
senju-not-granted = Kunde inte tillåta det.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Stoppad
senju-needs-human = Du behövs vid enheten
senju-stopped-note = Stoppreglaget är på. Alla anrop till skärmverktygen nekas, och tidigare tillåtelser gäller inte längre.
senju-operator = Session som styr: { $session }
senju-policy-heading = Vad sessioner får göra
senju-policy-off = Tillåt inte
senju-policy-off-note = Ingen session får använda skärmen, och ingen frågar
senju-policy-ask = Fråga alltid
senju-policy-ask-note = Frågar i varje session, både för visning och styrning
senju-policy-view = Tillåt visning
senju-policy-view-note = Tillåter visning utan att fråga, men frågar före styrning
senju-policy-operate = Tillåt styrning
senju-policy-operate-note = Tillåter både visning och styrning utan att fråga
