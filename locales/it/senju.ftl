# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Visualizzazione
senju-level-operate = Controllo
senju-level-use = Utilizzo
senju-level-view-note = Acquisisce screenshot e li ingrandisce
senju-level-operate-note = Fa clic, scrive, scorre e così via (include la visualizzazione)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Autorizzazione per lo schermo
senju-ask-view = Visualizzare lo schermo di { $device }
senju-ask-operate = Controllare lo schermo di { $device }
senju-ask-use = Usare lo schermo di { $device }
senju-ask-operate-note = Il controllo include la visualizzazione.
senju-ask-held = Ora il controllo è di “{ $session }”. Se lo trasferisci a questa sessione, l’altra lo perde.
senju-answer-once = Solo questa volta
senju-answer-once-tip = Lo consente solo questa volta
senju-answer-session = Per questa sessione
senju-answer-session-view-tip = Visualizza lo schermo fino al termine di questa sessione
senju-answer-session-operate-tip = Controlla lo schermo fino al termine di questa sessione
senju-answer-session-use-tip = Usa lo schermo fino al termine di questa sessione
senju-answer-move = Trasferisci a questa sessione
senju-answer-move-tip = Trasferisce il controllo a questa sessione
senju-ask-refuse = Nega
senju-ask-refuse-tip = Nega e non chiede più in questa sessione. { $agent } riceve ciò che scrivi qui.

## What a session is allowed, on its card on the home

senju-revoke = Revoca
senju-grant = Consenti schermo
senju-not-revoked = Revoca non riuscita.
senju-connection-lost = La connessione si è interrotta, quindi il risultato è sconosciuto.

## The dialog that allows a session a screen

senju-grant-heading = Consenti l’uso di uno schermo
senju-grant-note = Permette a questa sessione di usare lo schermo del dispositivo che scegli, finché la sessione non termina. Puoi revocarlo in qualsiasi momento dal riquadro della sessione.
senju-grant-device = Dispositivo
senju-grant-no-device = Non ci sono dispositivi con Senju.
senju-grant-device-off = Il dispositivo è impostato su “{ $policy }”
senju-grant-level = Cosa può fare
senju-grant-moves = Ora il controllo è di “{ $session }”. Se consenti, passa a questa sessione.
senju-grant-confirm = Consenti
senju-grant-move = Trasferisci da { $session }
senju-not-granted = Impossibile consentire l’uso dello schermo.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Fermo
senju-needs-human = Serve il tuo intervento sul dispositivo
senju-stopped-note = L’interruttore di arresto è attivo. Tutte le chiamate agli strumenti dello schermo vengono rifiutate e ciò che era consentito non lo è più.
senju-operator = Sessione che ha il controllo: { $session }
senju-policy-heading = Cosa possono fare le sessioni
senju-policy-off = Non consentire
senju-policy-off-note = Nessuna sessione può usarlo, né chiede di farlo
senju-policy-ask = Chiedi sempre
senju-policy-ask-note = Chiede in ogni sessione, sia per visualizzare sia per controllare
senju-policy-view = Consenti visualizzazione
senju-policy-view-note = Consente la visualizzazione senza chiedere e chiede per il controllo
senju-policy-operate = Consenti controllo
senju-policy-operate-note = Consente visualizzazione e controllo senza chiedere
