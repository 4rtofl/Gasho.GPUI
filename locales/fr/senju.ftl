# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Voir
senju-level-operate = Contrôler
senju-level-use = Utiliser
senju-level-view-note = Prend des captures d’écran et zoome dessus
senju-level-operate-note = Clique, tape, fait défiler, etc. (voir l’écran est inclus)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Autorisation d’écran
senju-ask-view = Voir l’écran : { $device }
senju-ask-operate = Contrôler l’écran : { $device }
senju-ask-use = Utiliser l’écran : { $device }
senju-ask-operate-note = Contrôler l’écran permet aussi de le voir.
senju-ask-held = « { $session } » a le contrôle en ce moment. Si vous le donnez à cette session, l’autre le perdra.
senju-answer-once = Juste cette fois
senju-answer-once-tip = Autorise uniquement cette fois
senju-answer-session = Pour cette session
senju-answer-session-view-tip = Voir l’écran jusqu’à la fin de cette session
senju-answer-session-operate-tip = Contrôler l’écran jusqu’à la fin de cette session
senju-answer-session-use-tip = Utiliser l’écran jusqu’à la fin de cette session
senju-answer-move = Donner à cette session
senju-answer-move-tip = Donne le contrôle à cette session
senju-ask-refuse = Refuser
senju-ask-refuse-tip = Refuse et ne redemande plus dans cette session. { $agent } reçoit le texte que vous joignez.

## What a session is allowed, on its card on the home

senju-revoke = Révoquer
senju-grant = Autoriser un écran
senju-not-revoked = Échec de la révocation.
senju-connection-lost = La connexion a été perdue : le résultat est inconnu.

## The dialog that allows a session a screen

senju-grant-heading = Autoriser un écran
senju-grant-note = Cette session pourra utiliser l’écran de l’appareil choisi jusqu’à ce qu’elle se termine. Vous pouvez révoquer cette autorisation à tout moment sur la carte de la session.
senju-grant-device = Appareil
senju-grant-no-device = Aucun appareil avec Senju.
senju-grant-device-off = L’appareil est réglé sur « { $policy } »
senju-grant-level = Ce qu’elle peut faire
senju-grant-moves = « { $session } » a le contrôle en ce moment. Si vous autorisez l’écran, il passera à cette session.
senju-grant-confirm = Autoriser
senju-grant-move = Transférer depuis { $session }
senju-not-granted = Échec de l’autorisation.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Arrêté
senju-needs-human = Action requise sur l’appareil
senju-stopped-note = L’interrupteur d’arrêt est activé. Tous les appels aux outils d’écran sont refusés, et les autorisations accordées ont été annulées.
senju-operator = Session aux commandes : { $session }
senju-policy-heading = Ce que les sessions peuvent faire
senju-policy-off = Ne pas autoriser
senju-policy-off-note = Aucune session ne peut l’utiliser ni le demander
senju-policy-ask = Toujours demander
senju-policy-ask-note = Demande dans chaque session, pour voir comme pour contrôler
senju-policy-view = Autoriser à voir
senju-policy-view-note = Permet de voir sans demander, et demande pour contrôler
senju-policy-operate = Autoriser à contrôler
senju-policy-operate-note = Permet de voir et de contrôler sans demander
