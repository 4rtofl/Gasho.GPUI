# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Server Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count } server di lavoro
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = È disponibile la versione { $version }
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Aggiornamento disponibile: { $names }
# …or does not.
together-summary-can-close = Aggiornamento disponibile: { $names }

## The dialog that asks before the updates start

# The last line of the dialog of one card's update.
together-ask-lock = Fino al termine non puoi usare Gasho.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } prompt è in attesa di invio. Il passaggio alla nuova versione avviene dopo l’invio. Se dopo 5 minuti è ancora in attesa, l’aggiornamento di questo server di lavoro viene annullato.
   *[other] { $count } prompt sono in attesa di invio. Il passaggio alla nuova versione avviene dopo l’invio. Se dopo 5 minuti ce ne sono ancora in attesa, l’aggiornamento di questo server di lavoro viene annullato.
}
together-ask-requests = { $count ->
    [one] { $count } richiesta di autorizzazione è in attesa. Dopo il riavvio non potrai rispondere da Gasho, quindi rispondi nel terminale o nell’app ufficiale.
   *[other] { $count } richieste di autorizzazione sono in attesa. Dopo il riavvio non potrai rispondere da Gasho, quindi rispondi nel terminale o nell’app ufficiale.
}
together-ask-run = Aggiorna

## The panel over the whole window while the updates run

together-lock-sub = Fino al termine non puoi usare Gasho. Le sessioni restano in esecuzione.
together-lock-leaving = Riapertura con { $version } in corso…
together-lock-failed = Alcuni aggiornamenti a { $version } non sono riusciti
together-lock-failed-sub = { $count ->
    [one] { $count } è ancora alla versione precedente
   *[other] { $count } sono ancora alla versione precedente
}
together-lock-ready = La versione { $version } è pronta
together-lock-ready-sub = Se riapri l’app, il testo non inviato andrà perso.
together-lock-ready-sub-files = Se riapri l’app, il testo non inviato e le modifiche ai file non salvate andranno persi.
together-lock-done = Aggiornato a { $version }
together-lock-later = Più tardi
together-lock-reopen = Riapri
together-lock-close = Chiudi

## A line of the panel: the step one update is at

together-step-starting = Avvio dell’aggiornamento
together-step-install = Installazione della nuova versione
together-step-check = Verifica dell’avvio
together-step-check-hub = Verifica dell’avvio e dell’apertura del database
together-step-wait = In attesa dell’invio dei prompt in coda
together-step-drain = In attesa del completamento dei comandi in corso
together-step-restart = Passaggio alla nuova versione e riavvio
together-step-restart-hub = Passaggio alla nuova versione e riavvio
together-step-trial = Prova della nuova versione
# A step this version of the app does not know.
together-step-other = In corso
together-step-download = Download di { $version } in corso ({ $percent }%)
together-step-checking = Verifica di { $version } in corso…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = In attesa del completamento degli altri aggiornamenti
together-step-ready = La versione { $version } è pronta
together-step-leaving = Riapertura con { $version } in corso…
together-step-done = Aggiornamento completato

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Aggiornamento a { $version } non riuscito ({ $error }). Non è cambiato nulla.
together-failed-plain = Aggiornamento a { $version } non riuscito. Non è cambiato nulla.
together-rolled-back = La versione { $from } non si è avviata, quindi è stata ripristinata automaticamente la versione { $to }.
together-timed-out = Dopo 10 minuti l’aggiornamento a { $version } non era finito, quindi Gasho ha smesso di attenderlo.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Impossibile avviare l’aggiornamento a { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = Ora è disponibile la versione { $version }. Aggiorna di nuovo.
together-not-answered = Nessuna risposta ricevuta.
together-gone = Aggiornamento non riuscito: la registrazione è stata revocata.

## A Senju's card

# In its 「…」.
together-senju-update = Aggiorna a { $version }
together-senju-cannot = Non si può aggiornare da Gasho.
