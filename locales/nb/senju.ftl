# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Se
senju-level-operate = Styre
senju-level-use = Bruke
senju-level-view-note = Tar skjermbilder og zoomer inn på dem
senju-level-operate-note = Klikker, skriver, ruller og så videre (omfatter også visning)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Skjermtilgang
senju-ask-view = Se skjermen til { $device }
senju-ask-operate = Styre skjermen til { $device }
senju-ask-use = Bruke skjermen til { $device }
senju-ask-operate-note = Styring omfatter også visning.
senju-ask-held = «{ $session }» styrer nå. Hvis du flytter styringen til denne økten, mister den andre økten den.
senju-answer-once = Bare denne gangen
senju-answer-once-tip = Tillater det bare denne ene gangen
senju-answer-session = I denne økten
senju-answer-session-view-tip = Se skjermen i resten av denne økten
senju-answer-session-operate-tip = Styre skjermen i resten av denne økten
senju-answer-session-use-tip = Bruke skjermen i resten av denne økten
senju-answer-move = Flytt til denne økten
senju-answer-move-tip = Flytter styringen til denne økten
senju-ask-refuse = Avslå
senju-ask-refuse-tip = Avslår og spør ikke igjen i denne økten. { $agent } får det du skriver sammen med svaret.

## What a session is allowed, on its card on the home

senju-revoke = Trekk tilbake
senju-grant = Gi skjermtilgang
senju-not-revoked = Kunne ikke trekke det tilbake.
senju-connection-lost = Tilkoblingen ble brutt, så resultatet er ukjent.

## The dialog that allows a session a screen

senju-grant-heading = Gi skjermtilgang
senju-grant-note = Lar denne økten bruke skjermen til enheten du velger, helt til økten avsluttes. Du kan når som helst trekke dette tilbake på kortet til økten.
senju-grant-device = Enhet
senju-grant-no-device = Det finnes ingen enheter med Senju.
senju-grant-device-off = Enheten er satt til «{ $policy }»
senju-grant-level = Hva den kan gjøre
senju-grant-moves = «{ $session }» styrer nå. Hvis du tillater dette, flyttes styringen til denne økten.
senju-grant-confirm = Tillat
senju-grant-move = Flytt fra { $session }
senju-not-granted = Kunne ikke tillate det.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Stoppet
senju-needs-human = Krever handling ved enheten
senju-stopped-note = Stoppbryteren er på. Alle kall til skjermverktøyene avvises, og det som var tillatt, er det ikke lenger.
senju-operator = Økt som styrer: { $session }
senju-policy-heading = Hva økter får lov til
senju-policy-off = Ikke tillat
senju-policy-off-note = Ingen økter kan bruke den, og ingen spør om det
senju-policy-ask = Spør alltid
senju-policy-ask-note = Spør i hver økt, både om visning og om styring
senju-policy-view = Tillat visning
senju-policy-view-note = Tillater visning uten å spørre, men spør før styring
senju-policy-operate = Tillat styring
senju-policy-operate-note = Tillater både visning og styring uten å spørre
