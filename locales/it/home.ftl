# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Home
home-server-count = { $count } server di lavoro
home-session-count = { $count ->
    [one] { $count } sessione
   *[other] { $count } sessioni
}
home-new-session = Nuova sessione
home-reset-order = Ripristina disposizione
home-reset-order-tip = Rimette i riquadri nell’ordine originale
home-order-not-saved = Impossibile salvare l’ordine dei riquadri. { $error }
home-tile-move = Trascina per spostare (anche con i tasti freccia)

## The numbers at the top

home-busy = Al lavoro
home-waiting = In attesa di te
home-idle = Inattive
home-sent = Prompt inviati
home-tokens = Token
home-names-more = { $count ->
    [one] { $names } e { $count } altra
   *[other] { $names } e altre { $count }
}
home-names-none = Nessuna
home-last-day = Ultime 24 ore
home-last-day-both = Ultime 24 ore (Claude Code e Codex)
home-last-day-subagents = Ultime 24 ore (con i subagenti)
home-day-before = Rispetto alle 24 ore precedenti
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Sessioni
home-sessions-none = Ancora nessuna sessione avviata da Gasho.
home-sessions-loading = In attesa dell’elenco…
home-start-session = Avvia una sessione
home-show-less = Mostra meno
home-show-all = Mostra tutte ({ $count })
home-queued = { $count } in coda
home-session-tokens = { $total } token
home-session-tokens-with = Token usati finora da questa sessione (subagenti inclusi)
home-session-tokens-without = Token usati finora da questa sessione (subagenti esclusi)
home-cost = ${ $cost }
home-needs-permission = Richiesta di autorizzazione
home-needs-answer = In attesa di una risposta
home-waits-for-answer = In attesa che tu risponda a una domanda
home-waits-for-plan = In attesa che tu approvi il piano
home-waits = In attesa di te

## The notifications

home-notifications = Notifiche
home-notifications-count = { " " }({ $count })
home-notifications-spread = Mostra tutte
home-notifications-stack = Raggruppa
home-notifications-read = Segna lette
home-notifications-none = Nessuna nuova notifica

## The tokens

home-breakdown = Ripartizione dei token (ultime 24 ore)
home-breakdown-none = Nessun token usato nelle ultime 24 ore.
home-tokens-input = Input
home-tokens-output = Output
home-tokens-cache-write = Scritture nella cache
home-tokens-cache-read = Letture dalla cache
home-tokens-cache-read-note = Le letture dalla cache sono la conversazione fino a quel punto, riletta ogni volta.
home-heatmap = Mappa di calore dei token
home-heatmap-loading = Caricamento…
home-heatmap-none = Ancora nessun token usato. Quando una sessione avviata da Gasho ne userà, qui comparirà la quantità di ogni giorno.
home-heatmap-outdated = Nessun gasho-daemon invia il conteggio giornaliero dei token. Aggiorna gasho-daemon per vederlo qui.
home-heatmap-note = I giorni seguono l’ora del Giappone. I subagenti sono inclusi.
home-heatmap-note-both = I giorni seguono l’ora del Giappone. I subagenti sono inclusi per Claude Code, ma non per Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = token
home-heatmap-less = Meno
home-heatmap-more = Più
home-heatmap-best = Picco: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } nell’ultimo anno
home-heatmap-months = { $count ->
    [one] { $total } { $unit } nell’arco di { $count } mese
   *[other] { $total } { $unit } negli ultimi { $count } mesi
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } nell’arco di { $count } settimana
   *[other] { $total } { $unit } nelle ultime { $count } settimane
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] { $count } file inviato
   *[other] { $count } file inviati
}
home-did-send-prompt = Prompt inviato
home-did-what = { $did }: { $what }
home-did-allow = Consentito
home-did-allow-always = Consentito sempre
home-did-deny = Negato
home-did-answer = Risposta a una domanda
home-did-approve = Piano approvato
home-did-revise = Richieste modifiche al piano
home-did-answer-permission = Risposta a una richiesta di autorizzazione
home-did-stop-at-question = Interruzione senza rispondere alla domanda
home-did-stop-at-plan = Interruzione senza approvare il piano
home-did-screen = Azione sullo schermo
home-did-screen-times = { $count ->
    [one] { $count } azione sullo schermo
   *[other] { $count } azioni sullo schermo
}
home-did-screen-times-on = { $count ->
    [one] { $count } azione sullo schermo · { $device }
   *[other] { $count } azioni sullo schermo · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } azione sullo schermo · { $device } e altri
   *[other] { $count } azioni sullo schermo · { $device } e altri
}
home-did-enable-plugin = Plugin attivato
home-did-disable-plugin = Plugin disattivato
home-did-move-plugin = Modificati i server di lavoro di un plugin
home-did-set-plugin = Impostazione di un plugin modificata
home-did-add-plugin = Plugin aggiunto
home-did-update-plugin = Plugin aggiornato
home-did-remove-plugin = Plugin rimosso
home-did-update-daemon = gasho-daemon aggiornato
home-did-open-terminal = Terminale aperto
home-did-close-terminal = Terminale chiuso
home-did-end-terminal = Shell terminata
home-did-create-folder = Cartella creata
home-did-start = Sessione avviata
home-did-trust-and-start = Cartella resa attendibile e sessione avviata
home-did-clone = Repository clonato
home-did-add-repo = Repository aggiunto
home-did-remove-repo = Repository rimosso
home-did-create-file = File creato
home-did-save-file = File salvato
home-did-interrupt = Lavoro interrotto
home-did-stop-task = Attività in background interrotta
home-did-stop-tasks = Tutte le attività in background interrotte
home-did-rename = Sessione rinominata
home-did-rename-unnamed = Sessione rinominata
home-did-fork = Fork
home-did-fork-unnamed = Fork di una sessione
home-did-delete = Sessione eliminata
home-did-delete-unnamed = Sessione eliminata
home-did-pin = Scheda bloccata
home-did-unpin = Scheda sbloccata
home-did-end-outside = Conversazione fuori da Gasho terminata
home-did-delete-worktree = Worktree eliminato
home-did-delete-worktree-force = Worktree eliminato (modifiche scartate)
home-operations = Azioni recenti
home-operations-none = Ancora nessuna azione.
home-operation-of-plugin = Plugin
home-operation-of-ended = Sessione terminata

## The working servers

home-machines = Server di lavoro
home-machines-none = Nessun server di lavoro registrato.
home-machine-sessions = { $count ->
    [one] { $count } sessione
   *[other] { $count } sessioni
}
home-machine-can-update = { $facts } (aggiornamento disponibile)
home-machine-offline = Offline · Ultima connessione: { $when }

## The memory

home-memory = Memoria
home-memory-caution = Attenzione
home-memory-warning = Critica
home-memory-unsupported = Non supportata
