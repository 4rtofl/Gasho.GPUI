# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Vizualizare
senju-level-operate = Control
senju-level-use = Utilizare
senju-level-view-note = Face capturi de ecran și mărește detalii din ele
senju-level-operate-note = Clic, tastare, derulare etc. (include vizualizarea)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Permisiune pentru ecran
senju-ask-view = Vizualizează ecranul dispozitivului { $device }
senju-ask-operate = Controlează ecranul dispozitivului { $device }
senju-ask-use = Folosește ecranul dispozitivului { $device }
senju-ask-operate-note = Controlul include vizualizarea.
senju-ask-held = Acum controlul îl are „{ $session }”. Dacă îl mutați la această sesiune, cealaltă îl pierde.
senju-answer-once = Doar de data aceasta
senju-answer-once-tip = Permite doar de data aceasta
senju-answer-session = Pentru această sesiune
senju-answer-session-view-tip = Vizualizează ecranul până la sfârșitul acestei sesiuni
senju-answer-session-operate-tip = Controlează ecranul până la sfârșitul acestei sesiuni
senju-answer-session-use-tip = Folosește ecranul până la sfârșitul acestei sesiuni
senju-answer-move = Mută la această sesiune
senju-answer-move-tip = Mută controlul la această sesiune
senju-ask-refuse = Refuză
senju-ask-refuse-tip = Refuză și nu mai întreabă în această sesiune. { $agent } primește textul scris alături.

## What a session is allowed, on its card on the home

senju-revoke = Revocă
senju-grant = Permite un ecran
senju-not-revoked = Nu s-a putut revoca.
senju-connection-lost = Conexiunea s-a pierdut, așa că rezultatul este necunoscut.

## The dialog that allows a session a screen

senju-grant-heading = Permite un ecran
senju-grant-note = Această sesiune poate folosi ecranul dispozitivului ales până când se încheie. Puteți revoca oricând permisiunea din cardul sesiunii.
senju-grant-device = Dispozitiv
senju-grant-no-device = Nu există dispozitive cu Senju.
senju-grant-device-off = Dispozitivul este setat la „{ $policy }”
senju-grant-level = Ce poate face
senju-grant-moves = Acum controlul îl are „{ $session }”. Dacă permiteți, controlul trece la această sesiune.
senju-grant-confirm = Permite
senju-grant-move = Mută de la { $session }
senju-not-granted = Nu s-a putut acorda permisiunea.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Oprit
senju-needs-human = Necesită intervenție la dispozitiv
senju-stopped-note = Comutatorul de oprire este activat. Toate apelurile către instrumentele de ecran sunt refuzate, iar permisiunile acordate au fost anulate.
senju-operator = Sesiunea care controlează: { $session }
senju-policy-heading = Ce au voie să facă sesiunile
senju-policy-off = Nu permite
senju-policy-off-note = Nicio sesiune nu îl poate folosi și niciuna nu cere acest lucru
senju-policy-ask = Întreabă mereu
senju-policy-ask-note = Întreabă în fiecare sesiune, atât pentru vizualizare, cât și pentru control
senju-policy-view = Permite vizualizarea
senju-policy-view-note = Permite vizualizarea fără să întrebe și întreabă pentru control
senju-policy-operate = Permite controlul
senju-policy-operate-note = Permite și vizualizarea, și controlul fără să întrebe
