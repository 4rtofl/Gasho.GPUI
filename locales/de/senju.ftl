# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Ansehen
senju-level-operate = Steuern
senju-level-use = Verwenden
senju-level-view-note = Macht Screenshots und vergrößert sie
senju-level-operate-note = Klickt, tippt, scrollt usw. (schließt das Ansehen ein)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Bildschirmzugriff
senju-ask-view = Bildschirm von { $device } ansehen
senju-ask-operate = Bildschirm von { $device } steuern
senju-ask-use = Bildschirm von { $device } verwenden
senju-ask-operate-note = Das Steuern schließt das Ansehen ein.
senju-ask-held = Derzeit steuert „{ $session }“. Wenn Sie die Steuerung an diese Sitzung übergeben, verliert die andere sie.
senju-answer-once = Nur dieses Mal
senju-answer-once-tip = Erlaubt es nur dieses eine Mal
senju-answer-session = Für diese Sitzung
senju-answer-session-view-tip = Bildschirm bis zum Ende dieser Sitzung ansehen
senju-answer-session-operate-tip = Bildschirm bis zum Ende dieser Sitzung steuern
senju-answer-session-use-tip = Bildschirm bis zum Ende dieser Sitzung verwenden
senju-answer-move = An diese Sitzung übergeben
senju-answer-move-tip = Übergibt die Steuerung an diese Sitzung
senju-ask-refuse = Ablehnen
senju-ask-refuse-tip = Lehnt ab und fragt in dieser Sitzung nicht erneut. { $agent } erhält den Text, den Sie dazu schreiben.

## What a session is allowed, on its card on the home

senju-revoke = Entziehen
senju-grant = Bildschirm freigeben
senju-not-revoked = Der Zugriff konnte nicht entzogen werden.
senju-connection-lost = Die Verbindung wurde unterbrochen. Das Ergebnis ist unbekannt.

## The dialog that allows a session a screen

senju-grant-heading = Bildschirm freigeben
senju-grant-note = Diese Sitzung darf bis zu ihrem Ende den Bildschirm des gewählten Geräts verwenden. Auf der Karte der Sitzung können Sie den Zugriff jederzeit entziehen.
senju-grant-device = Gerät
senju-grant-no-device = Es gibt keine Geräte mit Senju.
senju-grant-device-off = Das Gerät ist auf „{ $policy }“ eingestellt
senju-grant-level = Was die Sitzung darf
senju-grant-moves = Derzeit steuert „{ $session }“. Mit Ihrer Erlaubnis geht die Steuerung an diese Sitzung über.
senju-grant-confirm = Erlauben
senju-grant-move = Von { $session } übernehmen
senju-not-granted = Der Bildschirm konnte nicht freigegeben werden.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Gestoppt
senju-needs-human = Eingriff am Gerät nötig
senju-stopped-note = Der Stoppschalter ist an. Alle Aufrufe der Bildschirm-Tools werden abgelehnt, und erteilte Erlaubnisse gelten nicht mehr.
senju-operator = Steuernde Sitzung: { $session }
senju-policy-heading = Was Sitzungen dürfen
senju-policy-off = Nicht erlauben
senju-policy-off-note = Keine Sitzung darf den Bildschirm verwenden, und keine fragt danach
senju-policy-ask = Immer fragen
senju-policy-ask-note = Fragt in jeder Sitzung, sowohl vor dem Ansehen als auch vor dem Steuern
senju-policy-view = Ansehen erlauben
senju-policy-view-note = Erlaubt das Ansehen ohne Rückfrage und fragt vor dem Steuern
senju-policy-operate = Steuern erlauben
senju-policy-operate-note = Erlaubt Ansehen und Steuern ohne Rückfrage
