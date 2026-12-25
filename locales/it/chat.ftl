# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Nuova chat
chat-today = Oggi
chat-yesterday = Ieri
chat-earlier = Meno recenti
chat-none = Ancora nessuna chat.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = La schermata integrata di Just Chat non è disponibile.
chat-connecting = In attesa della connessione al server Gasho…
chat-missing = Impossibile trovare questa chat. È stata eliminata, oppure il suo server di lavoro è offline.

## The first screen of a new chat

chat-start-with = Chatta con { $agent }
chat-starting = Avvio in corso…
chat-runs-on = In esecuzione su { $server } ·{ " " }
chat-change-server = Cambia nelle impostazioni

## The chat open

chat-saving-name = Salvataggio…
chat-rename-tip = Rinomina
chat-delete-ends = Verrà terminata anche la sessione.
chat-offline = { $server } è offline. Quando tornerà connesso, potrai riprendere da dove avevi interrotto.
chat-not-started = La sessione di questa chat non è ancora stata avviata.
chat-start = Avvia
chat-not-reopened = Impossibile riaprire la conversazione di questa chat.
chat-open-again = Riprova
chat-start-another = Avvia una nuova chat
chat-waiting-session = In attesa della sessione…
chat-reopening = Riapertura della conversazione in corso…
chat-keep-session = Salva la sessione nell’elenco

## Why no chat can be started

chat-server-outdated = gasho-daemon su { $server } non può avviare chat. Aggiorna gasho-daemon.
chat-server-part-stopped = Just Chat non è in esecuzione su { $server }.
chat-open-plugins = Apri Plugin
chat-server-cannot = Su questo server di lavoro non si possono avviare chat.
chat-no-server = Nessun server di lavoro può avviare una chat. Aggiorna gasho-daemon a una versione che supporta le chat.
chat-daemon-cannot = Questa versione di gasho-daemon non può avviare chat.
chat-part-stopped = La parte daemon di Just Chat non è in esecuzione.
chat-agent-outdated = gasho-daemon su questo server di lavoro non può avviare questo agente.
chat-agent-not-installed = Non è installato su questo server di lavoro.
chat-agent-logged-out = Devi effettuare l’accesso.
chat-agent-cannot = Non si può avviare su questo server di lavoro.
chat-agent-no-chats = gasho-daemon su questo server di lavoro non supporta le chat con questo agente.

## What went wrong

chat-unknown-reason = Il motivo è sconosciuto.
chat-no-session-id = Non è stato restituito nessun ID di sessione.
chat-session-missing = Impossibile trovare la sessione ripresa.
chat-session-ended = La sessione della chat è terminata.
chat-session-not-ended = Impossibile terminare la sessione: { $error }
chat-session-not-kept = Impossibile salvare la sessione nell’elenco delle chat: { $error }
chat-launched-not-kept = La sessione è stata avviata, ma non è stato possibile salvarla nell’elenco delle chat: { $error }
chat-resumed-not-kept = La conversazione è ripresa, ma non è stato possibile salvarla nell’elenco delle chat: { $error }
chat-setting-not-kept = Salvataggio non riuscito: { $why }
chat-value-not-saved = Impossibile salvare il valore.
chat-answer-unread = Impossibile leggere la risposta di Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Crea una chat
chat-log-attach = Salva la sessione di una chat
chat-log-rename = Rinomina una chat
chat-log-delete = Elimina una chat

## Just Chat's settings

chat-settings-server = Server di lavoro
chat-settings-server-note = Le nuove chat si avviano su questo server di lavoro. Quelle esistenti restano in esecuzione sul server di lavoro su cui sono state create.
chat-settings-offline = { $server } (offline)
