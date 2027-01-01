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
