# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Dispositivi
devices-machines = Server di lavoro
devices-browsers = Browser
devices-add-machine = Registra un server di lavoro
devices-add-browser = Registra un browser
devices-shown-once-connected = Compariranno quando ci sarà la connessione al server Gasho.
devices-no-machines = Ancora nessun server di lavoro
devices-no-senju = Ancora nessun Senju

## The sentence at the top, and what it offers

devices-see-changes = Vedi modifiche
devices-update-all = Aggiorna tutto ({ $count })
devices-updating-all = Aggiornamento in corso ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Aggiornamento a { $version } in corso
devices-lost-machine = { $name } non è raggiungibile
devices-lost-machine-latin = { $name } non è raggiungibile
devices-lost-machine-since = Il riavvio risale a più di 2 minuti fa
devices-lost-hub = Il server Gasho non è raggiungibile
devices-lost-hub-since = Il riavvio risale a più di 2 minuti fa
devices-offline = Nessuna connessione al server Gasho
devices-offline-note = Lo stato attuale comparirà quando tornerà la connessione
devices-some-not-updated = Alcuni aggiornamenti non sono riusciti
devices-some-not-updated-to = Alcuni aggiornamenti a { $version } non sono riusciti
devices-still-previous = { $count ->
    [one] { $count } è ancora alla versione precedente
   *[other] { $count } sono ancora alla versione precedente
}
devices-not-logged-in = Accesso a { $agent } non effettuato
devices-not-logged-in-note = Impossibile usare { $agent } su { $machine }
devices-db-failing = Il server Gasho non riesce a scrivere nel database
devices-db-failing-note = Nel frattempo eventi, notifiche e azioni non vengono registrati
devices-checking = Ricerca delle versioni più recenti in corso
devices-update-out = È disponibile la versione { $version }
devices-can-update = Aggiornamento disponibile: { $names }
devices-update-by-command = Da aggiornare con un comando sulla macchina stessa: { $names }
devices-machine-count = { $count } server di lavoro
devices-updated-to = Aggiornato a { $version }
devices-does-not-check = Questo server Gasho non cerca le versioni più recenti
devices-check-failed = Impossibile cercare le versioni più recenti
devices-latest-unknown = Le versioni più recenti non sono ancora note
devices-all-latest = È tutto aggiornato
devices-checked = Verificato { $ago }
devices-check-now = Verifica ora

## The steps of an update

devices-step-install = Installazione della nuova versione
devices-step-check = Verifica dell’avvio
devices-step-wait = In attesa dell’invio dei prompt in coda
devices-step-restart = Passaggio alla nuova versione e riavvio
devices-step-trial = Prova della nuova versione
devices-step-unknown = In corso
devices-hub-step-check = Verifica dell’avvio e dell’apertura del database
devices-hub-step-drain = In attesa del completamento dei comandi in corso
devices-hub-step-restart = Passaggio alla nuova versione e riavvio
devices-hub-step-trial = Prova della nuova versione (circa 1 minuto; se non si avvia, viene ripristinata automaticamente la versione precedente)
devices-trial = Prova della nuova versione (se non si avvia, viene ripristinata automaticamente la versione precedente)
devices-trial-for = Prova della nuova versione (circa { $length }; se non si avvia, viene ripristinata automaticamente la versione precedente)
devices-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minuti
}
devices-seconds = { $count ->
    [one] { $count } secondo
   *[other] { $count } secondi
}

## The cards

devices-hub-version-unknown = gasho-hub · versione sconosciuta
devices-version-unknown = versione sconosciuta
devices-not-connected-yet = Non ancora connesso
devices-this-device = Questo dispositivo
devices-last-seen = Ultima connessione
devices-queued = In coda

## What a card says when something is to be done about it

devices-lost-machine-note = Il riavvio risale a più di 2 minuti fa e il server di lavoro non è ancora raggiungibile. Consulta il suo log.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Il riavvio risale a più di 2 minuti fa e il server Gasho non è ancora raggiungibile. Consulta il log sulla sua macchina.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Questa versione non si può aggiornare da Gasho. Aggiornala una volta con questo comando: da quel momento potrai farlo da Gasho.
devices-machine-install-to = Questa versione non si può aggiornare a { $version } da Gasho. Aggiornala una volta con questo comando: da quel momento potrai farlo da Gasho.
devices-hub-install = Questa versione non si può aggiornare da Gasho. Esegui questo comando una volta: da quel momento potrai aggiornare da Gasho.
devices-cannot-update = Non si può aggiornare da Gasho.
devices-update-failed = Aggiornamento a { $version } non riuscito ({ $ago }). Non è cambiato nulla.
devices-rolled-back = La versione { $from } non si è avviata, quindi è stata ripristinata automaticamente la versione { $to } ({ $ago }).
devices-db-failed = Non è possibile scrivere nel database (hub.db) da { $elapsed } (ultimo errore: { $ago }). Le schermate continuano ad aggiornarsi e a funzionare, ma nel frattempo eventi, notifiche e azioni non vengono registrati. Sulla macchina del server Gasho, verifica lo spazio libero su disco e se si può scrivere in hub.db.
devices-codex-old = Precedente alla versione { $version }, quella provata con Gasho
devices-agy-missing = Impossibile trovare agy (mettilo nel PATH o indicane la posizione con GASHO_AGY_BIN)
devices-agy-needs-hub = Per usarlo, aggiorna il server Gasho alla versione { $version } o successiva

## The menu of a card

devices-menu-update = Aggiorna a { $version }
devices-menu-revert = Ripristina { $version }
devices-unregister = Revoca registrazione

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Aggiornare gasho-daemon su “{ $name }” a { $version }?
devices-revert-machine-title = Ripristinare la versione { $version } di gasho-daemon su “{ $name }”?
devices-update-hub-title = Aggiornare il server Gasho a { $version }?
devices-revert-hub-title = Ripristinare la versione { $version } del server Gasho?
devices-update-all-title = { $count ->
    [one] Aggiornare { $count } elemento?
   *[other] Aggiornare { $count } elementi?
}
devices-update-all-title-to = { $count ->
    [one] Aggiornare { $count } elemento a { $version }?
   *[other] Aggiornare { $count } elementi a { $version }?
}
devices-update-run = Aggiorna
devices-revert-run = Ripristina
devices-update-starting = Avvio in corso…
devices-changes-since = Vedi su GitHub cosa è cambiato da { $version }
devices-changes-tip = Vedi le modifiche su GitHub
devices-machine-switches = Passa a { $version }, che è già installata, e riavvia gasho-daemon.
devices-machine-installs = Installa { $version }, verifica che si avvii, poi passa alla nuova versione e riavvia gasho-daemon. Se qualcosa non funziona, non cambia nulla.
devices-machine-restart = Le sessioni restano in esecuzione. Durante il riavvio (circa 10 secondi) Gasho non riceve notizie da questo server di lavoro.
devices-machine-goes-back = Se la nuova versione non si avvia correttamente (si ferma entro { $length }), viene ripristinata automaticamente la versione precedente.
devices-inputs-wait = { $count ->
    [one] { $count } prompt è in attesa di invio. Il passaggio alla nuova versione avviene dopo l’invio. Se dopo 5 minuti è ancora in attesa, l’aggiornamento viene annullato.
   *[other] { $count } prompt sono in attesa di invio. Il passaggio alla nuova versione avviene dopo l’invio. Se dopo 5 minuti ce ne sono ancora in attesa, l’aggiornamento viene annullato.
}
devices-inputs-wait-one = { $count ->
    [one] { $count } prompt è in attesa di invio. Il passaggio alla nuova versione avviene dopo l’invio. Se dopo 5 minuti è ancora in attesa, l’aggiornamento di questo server di lavoro viene annullato.
   *[other] { $count } prompt sono in attesa di invio. Il passaggio alla nuova versione avviene dopo l’invio. Se dopo 5 minuti ce ne sono ancora in attesa, l’aggiornamento di questo server di lavoro viene annullato.
}
devices-requests-wait = { $count ->
    [one] { $count } richiesta di autorizzazione è in attesa. Dopo il riavvio non potrai rispondere da Gasho, quindi rispondi nel terminale o nell’app ufficiale.
   *[other] { $count } richieste di autorizzazione sono in attesa. Dopo il riavvio non potrai rispondere da Gasho, quindi rispondi nel terminale o nell’app ufficiale.
}
devices-hub-switches = Passa a { $version }, che è già installata, e riavvia il server Gasho.
devices-hub-installs = Installa { $version }, verifica che si avvii e che apra il database (una sua copia), poi passa alla nuova versione e riavvia il server Gasho. Se qualcosa non funziona, non cambia nulla.
devices-hub-drains = Prima del riavvio attende il completamento dei comandi in corso (invio a una sessione, avvio di una sessione, aggiunta di un plugin e così via). Nel frattempo non accetta nuovi comandi e, se dopo 2 minuti non sono finiti, annulla l’aggiornamento.
devices-hub-restart = Durante il riavvio (pochi secondi) non puoi connetterti a Gasho. Le sessioni restano in esecuzione sui server di lavoro.
devices-hub-goes-back = Se la nuova versione non si avvia correttamente (si ferma entro 1 minuto), viene ripristinata automaticamente la versione precedente.
devices-hub-reloads = Quando torna la connessione, le pagine aperte si ricaricano con le nuove schermate. Se nella casella del messaggio c’è una bozza non inviata, la pagina chiede conferma prima di ricaricarsi.
devices-update-all-note = Gli aggiornamenti procedono dall’alto verso il basso. Le sessioni restano in esecuzione. Se esci da questa schermata, gli aggiornamenti rimanenti non vengono eseguiti.

## Why an update did not go

devices-already-starting = L’aggiornamento è già in fase di avvio
devices-start-unconfirmed = Impossibile confermare l’avvio dell’aggiornamento.
devices-start-failed = Impossibile avviare l’aggiornamento.
devices-start-failed-why = Impossibile avviare l’aggiornamento
devices-not-started = Impossibile avviare l’aggiornamento a { $version }. { $why }
devices-gave-up = Dopo 10 minuti l’aggiornamento a { $version } non era finito, quindi si è passati al successivo senza attenderlo.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Cambia il nome mostrato nell’elenco dei dispositivi e nella barra laterale. Tutti i dispositivi mostrano lo stesso nome.
devices-rename-note = Cambia il nome mostrato nell’elenco dei dispositivi. Tutti i dispositivi mostrano lo stesso nome.
devices-unregistering = Revoca in corso…
devices-unregister-this-title = Revocare la registrazione di questo dispositivo?
devices-unregister-this-note = È il dispositivo che stai usando ora (“{ $name }”). Dopo la revoca torni alla schermata di registrazione e non puoi usare Gasho qui finché non ti registri di nuovo.
devices-unregister-title = Revocare la registrazione ({ $device })?
devices-unregister-note = Non si potrà usare finché non verrà registrato di nuovo.
devices-named = { $kind } “{ $name }”
devices-kind-machine = server di lavoro
devices-kind-browser = browser

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Registra un dispositivo
devices-tab-browser = Browser
devices-tab-machine = Server di lavoro
devices-code-new = Ottieni un codice
devices-code-issuing = Creazione del codice in corso…
devices-code-failed = Impossibile ottenere un codice.
devices-code-left = Scade tra { $time }
devices-code-expired = Scaduto
devices-code-again = Ottieni un nuovo codice
devices-register-browser = Apri Gasho sul nuovo dispositivo e inserisci questo codice.
devices-register-machine = Esegui questo comando sulla macchina che vuoi registrare.
devices-register-copy = Copia codice di registrazione

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Claude Code è stato chiuso in { $count } conversazione. Puoi riaprirla in Gasho dalle conversazioni passate, a sinistra delle schede.
   *[other] Claude Code è stato chiuso in { $count } conversazioni. Puoi riaprirle in Gasho dalle conversazioni passate, a sinistra delle schede.
}
