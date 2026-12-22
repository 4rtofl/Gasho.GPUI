# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Se
senju-level-operate = Styr
senju-level-use = Brug
senju-level-view-note = Tager skærmbilleder og zoomer ind på dem
senju-level-operate-note = Klikker, skriver, ruller osv. (omfatter også visning)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Skærmtilladelse
senju-ask-view = Se skærmen på { $device }
senju-ask-operate = Styr skærmen på { $device }
senju-ask-use = Brug skærmen på { $device }
senju-ask-operate-note = Styring omfatter også visning.
senju-ask-held = “{ $session }” har styringen nu. Hvis du flytter styringen til denne session, mister den anden den.
senju-answer-once = Kun denne gang
senju-answer-once-tip = Tillader det kun denne ene gang
senju-answer-session = I denne session
senju-answer-session-view-tip = Se skærmen i resten af denne session
senju-answer-session-operate-tip = Styr skærmen i resten af denne session
senju-answer-session-use-tip = Brug skærmen i resten af denne session
senju-answer-move = Flyt til denne session
senju-answer-move-tip = Flytter styringen til denne session
senju-ask-refuse = Afvis
senju-ask-refuse-tip = Afviser og spørger ikke igen i denne session. { $agent } får også det, du skriver.

## What a session is allowed, on its card on the home

senju-revoke = Tilbagekald
senju-grant = Tillad en skærm
senju-not-revoked = Kunne ikke tilbagekalde tilladelsen.
senju-connection-lost = Forbindelsen blev afbrudt, så resultatet er ukendt.

## The dialog that allows a session a screen

senju-grant-heading = Tillad en skærm
senju-grant-note = Lader denne session bruge skærmen på den enhed, du vælger, indtil sessionen slutter. Du kan når som helst tilbagekalde tilladelsen på sessionens kort.
senju-grant-device = Enhed
senju-grant-no-device = Der er ingen enheder med Senju.
senju-grant-device-off = Enheden er indstillet til “{ $policy }”
senju-grant-level = Hvad den må
senju-grant-moves = “{ $session }” har styringen nu. Hvis du tillader dette, flyttes styringen til denne session.
senju-grant-confirm = Tillad
senju-grant-move = Flyt fra { $session }
senju-not-granted = Kunne ikke tillade det.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Stoppet
senju-needs-human = Kræver handling på enheden
senju-stopped-note = Stopkontakten er slået til. Alle kald til skærmværktøjerne afvises, og det, der var tilladt, er det ikke længere.
senju-operator = Session med styringen: { $session }
senju-policy-heading = Hvad sessioner må
senju-policy-off = Tillad ikke
senju-policy-off-note = Ingen session kan bruge den, og ingen spørger
senju-policy-ask = Spørg altid
senju-policy-ask-note = Spørger i hver session, både for at se og for at styre
senju-policy-view = Tillad visning
senju-policy-view-note = Tillader visning uden at spørge, men spørger før styring
senju-policy-operate = Tillad styring
senju-policy-operate-note = Tillader både visning og styring uden at spørge
