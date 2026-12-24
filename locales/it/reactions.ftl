# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automazioni
reactions-automations-list = Tutte le automazioni
reactions-automations-none = Non ci sono automazioni. Per crearne una, chiedilo in una sessione, ad esempio: “Quando una PR riceve una revisione, esegui /auto-review-triage”.
reactions-with-chrome = Con Chrome
reactions-with-chrome-tip = Le sessioni che avvia includono Claude in Chrome
reactions-draft = Bozza (resta da decidere cosa fa e quando)
reactions-conditions = Condizioni: { $conditions }
reactions-folder-undecided = Non ancora decisa
reactions-prompt = Prompt
reactions-working-server = Eseguita su
reactions-last-run = Ultima volta
reactions-never-ran = Mai

## The list of the Reactions

reactions-new = Nuova Reaction
reactions-group-draft = Bozze
reactions-group-enabled = In funzione
reactions-group-paused = In pausa
reactions-enabled = In funzione
reactions-paused = In pausa
reactions-none-yet = Ancora nessuna Reaction
reactions-none-yet-how = Scegli un’emoji e un nome per crearne una, poi decidi nella sua conversazione cosa fa e quando.
reactions-older-daemon = gasho-daemon è obsoleto su { $names }, quindi le relative automazioni non sono mostrate qui. Aggiornalo per vederle come Reactions.

## A Reaction and its conversation

reactions-not-found = Impossibile trovare questa Reaction. È stata eliminata, oppure il suo server di lavoro è offline.
reactions-chat-preparing = Preparazione della conversazione in corso…
reactions-chat-failed = Impossibile preparare la conversazione.
reactions-offline = { $server } è offline. Quando tornerà connesso, potrai continuare la conversazione.
reactions-intro-draft = Decidi in questa conversazione cosa fa e quando. Ad esempio, scrivi: “Quando una revisione richiede modifiche a una PR in 4rtofl/Gasho.Epic, esegui /auto-review-triage nel suo worktree”.
reactions-intro = In questa conversazione puoi cambiare l’evento, le condizioni e il prompt, oppure metterla in pausa. A ogni esecuzione, il risultato viene pubblicato qui.
reactions-pause = Metti in pausa
reactions-resume = Riprendi
reactions-resume-undecided = Potrai attivarla quando sarà deciso cosa fa e quando
reactions-run-now = Esegui ora
reactions-run-undecided = Potrai eseguirla quando sarà deciso cosa fa e quando
reactions-run-needs-pr = Questa Reaction viene eseguita nel worktree del branch di una PR, quindi ora non può partire senza una PR
reactions-run-needs-session = Questa Reaction viene eseguita nella cartella di una sessione che si è fermata, quindi ora non può partire senza una sessione ferma
reactions-edit = Cambia nome ed emoji
reactions-delete-note = Verrà eliminata anche la conversazione.

## Its dialog

reactions-new-note = Scegli l’emoji e il nome mostrati nella barra laterale e nell’elenco. Dopo la creazione, deciderai nella sua conversazione cosa fa e quando.
reactions-edit-note = Cambia l’emoji e il nome mostrati nella barra laterale e nell’elenco.
reactions-emoji = Emoji dell’icona
reactions-no-emoji = Nessuna emoji (le iniziali del nome)
reactions-create = Crea
reactions-creating = Creazione in corso…
reactions-name-empty = Inserisci un nome.
reactions-name-long = I nomi possono avere al massimo { $max } caratteri.
reactions-name-taken = Su questo server di lavoro c’è già una Reaction con questo nome.
reactions-not-created = Creazione non riuscita.
reactions-not-run = Esecuzione non riuscita.

## What starts it (src/automation.rs)

reactions-when-review = Quando una PR in { $repo } riceve una revisione
reactions-when-checks = Quando la CI di una PR in { $repo } termina
reactions-when-comment-issue = Quando una issue in { $repo } riceve un commento
reactions-when-comment-pr = Quando una PR in { $repo } riceve un commento
reactions-when-comment = Quando una issue o una PR in { $repo } riceve un commento
reactions-when-review-request = Quando viene richiesta una revisione per una PR in { $repo }
reactions-when-days = Ogni { $days } alle ore { $time }
reactions-when-every-day = Ogni giorno alle ore { $time }
reactions-when-stopped-question = Quando una sessione si ferma per fare una domanda
reactions-when-stopped-ended = Quando una sessione termina il turno
reactions-when-stopped-either = Quando una sessione si ferma per fare una domanda o termina il turno
reactions-when-stopped = Quando una sessione si ferma
reactions-when-unknown = Un trigger che questa versione di Gasho non riesce a leggere
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = Il worktree del branch della PR
reactions-folder-of-stopped = La cartella della sessione che si è fermata

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = revisione di { $author }
reactions-if-approved = approvata
reactions-if-changes-requested = modifiche richieste
reactions-if-commented = commentata
reactions-if-verdict = esito: { $state }
reactions-if-body = il testo contiene “{ $body }”
reactions-if-success = verifiche riuscite
reactions-if-failure = verifiche non riuscite
reactions-if-result = risultato: { $state }
reactions-if-comment-by = commento di { $author }
reactions-requested-of = richiesta a { $reviewer }
reactions-requested-of-me = richiesta a te
reactions-pr-of = PR di { $author }
reactions-if-session-in = sessione in { $folder }
reactions-if-question = la domanda contiene “{ $body }”
reactions-if-last-reply = l’ultima risposta contiene “{ $body }”
reactions-if-question-or-reply = la domanda o l’ultima risposta contiene “{ $body }”

## The event that ran it

reactions-event-review = Revisione
reactions-event-checks = CI terminata
reactions-event-comment = Commento
reactions-event-review-request = Richiesta di revisione
reactions-event-question = Domanda di una sessione
reactions-event-turn-ended = Turno terminato
reactions-event-stopped = Sessione ferma
reactions-event-schedule = Orario: { $time }
reactions-event-manual = Avvio manuale
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = approvata
reactions-verdict-changes-requested = modifiche richieste
reactions-verdict-commented = commentata
reactions-result-success = riuscita
reactions-result-failure = non riuscita

## What came of a run

reactions-skipped-no-worktree = Saltata perché manca il worktree
reactions-skipped-daily-limit = Saltata perché è stato raggiunto il limite giornaliero
reactions-not-started = Avvio non riuscito
reactions-running = In esecuzione
reactions-no-reply = Nessun testo di risposta
reactions-open-session = Apri sessione
reactions-session-ended = Sessione terminata

## The records of the runs

reactions-history = Cronologia
reactions-history-note = Cosa hanno fatto le Reactions a ogni esecuzione
reactions-filter-automations = Filtra le automazioni per nome o evento
reactions-filter = Filtra le Reactions per nome o evento
reactions-runs = { $count ->
    [one] { $count } esecuzione
   *[other] { $count } esecuzioni
}
reactions-no-runs = Ancora nessuna esecuzione.
reactions-runs-shown = Mostrate: { $shown } di { $total }
reactions-runs-more = { $count ->
    [one] Mostra { $count } altra
   *[other] Mostra altre { $count }
}
reactions-column-time = Ora
reactions-column-automation = Automazione
reactions-column-event = Evento
reactions-column-result = Risultato
reactions-sort-none = Ordina: ordine predefinito
reactions-sort-time = Ordina: ora
reactions-sort-automation = Ordina: automazione
reactions-sort-reaction = Ordina: Reaction
reactions-name-deleted = { $name } (eliminata)
reactions-history-not-loaded = Impossibile caricare la cronologia.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Evento:{ " " }
reactions-post-skipped = Saltata
reactions-post-done = Completata
reactions-post-working = Al lavoro…
reactions-post-no-reply = Nessun testo di risposta.
