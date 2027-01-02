# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App si può aggiornare
machines-can-update-both =
    { $count ->
        [one] Si possono aggiornare Gasho App e { $count } macchina
       *[other] Si possono aggiornare Gasho App e { $count } macchine
    }
machines-can-update =
    { $count ->
        [one] Si può aggiornare { $count } macchina
       *[other] Si possono aggiornare { $count } macchine
    }
machines-update-all = Aggiorna tutto
machines-checking = Ricerca delle versioni più recenti in corso
machines-all-latest = È tutto aggiornato
machines-updating = Aggiornamento in corso
machines-restarting = Riavvio in corso
machines-coming = Installazione di Daemon in corso

## The page of a machine

machines-not-reached = Se l’alimentazione e la rete funzionano, riavvia Daemon.
machines-restart = Riavvia Daemon
machines-software = Software
machines-screen = Controllo dello schermo
machines-connection = Connessione e versioni
machines-edit = Modifica
machines-unregister-title = Revocare la registrazione di “{ $name }”?

## The devices that are no machine

machines-devices = Altri dispositivi
machines-device-add = Aggiungi un dispositivo
machines-devices-none = Nessun dispositivo registrato.
machines-device-add-title = Aggiungi un dispositivo
machines-device-add-note = Apri Gasho sul nuovo dispositivo e inserisci l’indirizzo del server relay e questo codice.
machines-device-address = Indirizzo
machines-device-code = Codice di registrazione

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Aggiornare a { $version }?
machines-update-one = Aggiornare { $name } a { $version }?
machines-update-one-close = Aggiornare { $name } a { $version }?
machines-update-lock = Fino al termine (1–2 minuti) non puoi usare Gasho.
machines-update-goes-on = Le sessioni restano in esecuzione.
machines-update-app-last = Per ultima viene riaperta Gasho App.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = macchine aggiorna aggiornamento Gasho App Daemon Senju agenti accesso codice di registrazione
machines-shown-once-connected = Compariranno quando ci sarà la connessione al server relay.
machines-none = Ancora nessuna macchina
machines-count = { $count ->
    [one] { $count } macchina
   *[other] { $count } macchine
}
machines-lost-relay = Il server relay non è raggiungibile
machines-offline = Nessuna connessione al server relay
machines-db-failing = Il server relay non riesce a scrivere nel database
machines-does-not-check = Questo server relay non cerca le versioni più recenti
machines-lost-note = Il riavvio risale a più di 2 minuti fa e la macchina non è ancora raggiungibile. Consulta il suo log.
machines-lost-relay-note = Il riavvio risale a più di 2 minuti fa e il server relay non è ancora raggiungibile. Consulta il log sulla sua macchina.
machines-db-failed = Non è possibile scrivere nel database (hub.db) da { $elapsed } (ultimo errore: { $ago }). Le schermate continuano ad aggiornarsi e a funzionare, ma nel frattempo eventi, notifiche e azioni non vengono registrati. Sulla macchina del server relay, verifica lo spazio libero su disco e se si può scrivere in hub.db.
machines-agy-needs-relay = Per usarlo, aggiorna il server relay alla versione { $version } o successiva
machines-update-relay-title = Aggiornare il server relay a { $version }?
machines-revert-relay-title = Ripristinare la versione { $version } del server relay?
machines-restart-note = Le sessioni restano in esecuzione. Durante il riavvio (circa 10 secondi) Gasho non riceve notizie da questa macchina.

machines-gassho-on = Modalità Gassho attiva
machines-gassho-turn-off = Disattiva
machines-gassho-switched-on = La modalità Gassho è attiva. 🙏 sarà l’unica emoji nelle risposte.
machines-gassho-switched-off = La modalità Gassho è disattivata.
machines-gassho-not-saved = Impossibile salvare l’impostazione della modalità Gassho. { $error }
