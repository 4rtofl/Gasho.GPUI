# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Megtekintés
senju-level-operate = Vezérlés
senju-level-use = Használat
senju-level-view-note = Képernyőképeket készít, és kinagyítja a részleteiket
senju-level-operate-note = Kattint, gépel, görget stb. (a megtekintés is benne van)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Képernyőengedély
senju-ask-view = Képernyő megtekintése: { $device }
senju-ask-operate = Képernyő vezérlése: { $device }
senju-ask-use = Képernyő használata: { $device }
senju-ask-operate-note = A vezérlés a megtekintést is magában foglalja.
senju-ask-held = Most „{ $session }” vezérel. Ha a vezérlést ennek a munkamenetnek adja át, az előbbi elveszíti.
senju-answer-once = Csak ez egyszer
senju-answer-once-tip = Csak erre az egy alkalomra engedélyezi
senju-answer-session = Ebben a munkamenetben
senju-answer-session-view-tip = A képernyő megtekintése a munkamenet végéig
senju-answer-session-operate-tip = A képernyő vezérlése a munkamenet végéig
senju-answer-session-use-tip = A képernyő használata a munkamenet végéig
senju-answer-move = Átadás ennek a munkamenetnek
senju-answer-move-tip = Ennek a munkamenetnek adja át a vezérlést
senju-ask-refuse = Elutasítás
senju-ask-refuse-tip = Elutasítja, és ebben a munkamenetben nem kérdez újra. { $agent } megkapja, amit hozzáír.

## What a session is allowed, on its card on the home

senju-revoke = Visszavonás
senju-grant = Képernyőengedély
senju-not-revoked = Nem sikerült visszavonni.
senju-connection-lost = Megszakadt a kapcsolat, ezért az eredmény ismeretlen.

## The dialog that allows a session a screen

senju-grant-heading = Képernyő engedélyezése
senju-grant-note = Ez a munkamenet a végéig használhatja a kiválasztott eszköz képernyőjét. A munkamenet kártyáján ezt bármikor visszavonhatja.
senju-grant-device = Eszköz
senju-grant-no-device = Egyik eszközön sincs Senju.
senju-grant-device-off = Az eszköz beállítása: „{ $policy }”
senju-grant-level = Mit tehet
senju-grant-moves = Most „{ $session }” vezérel. Ha engedélyezi, a vezérlés ehhez a munkamenethez kerül át.
senju-grant-confirm = Engedélyezés
senju-grant-move = Átvétel innen: { $session }
senju-not-granted = Nem sikerült engedélyezni.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Leállítva
senju-needs-human = Beavatkozás kell az eszköznél
senju-stopped-note = A leállító kapcsoló be van kapcsolva. A Senju a képernyőeszközök minden hívását elutasítja, és a korábbi engedélyek megszűntek.
senju-operator = Vezérlő munkamenet: { $session }
senju-policy-heading = Amit a munkamenetek tehetnek
senju-policy-off = Tiltás
senju-policy-off-note = Egyik munkamenet sem használhatja, és nem is kérheti
senju-policy-ask = Mindig kérdezzen
senju-policy-ask-note = Minden munkamenetben kérdez, megtekintés és vezérlés előtt is
senju-policy-view = Megtekintés engedélyezése
senju-policy-view-note = A megtekintést kérdés nélkül engedélyezi, vezérlés előtt kérdez
senju-policy-operate = Vezérlés engedélyezése
senju-policy-operate-note = A megtekintést és a vezérlést is kérdés nélkül engedélyezi
