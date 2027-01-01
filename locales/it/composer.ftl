# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Predefinito ({ $model })
composer-model-default-note = Il modello predefinito (consigliato) di Claude Code
composer-model-opus-note = Per lavori complessi e attività quotidiane
composer-model-fable-note = Per i problemi più difficili
composer-model-sonnet-note = Efficiente per le attività semplici
composer-model-haiku-note = Le risposte più rapide alle domande brevi
composer-model-now = Modello attuale
composer-model-api-note = Il modello della connessione API (non si può cambiare)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Altri modelli
composer-switches-on-send = Cambierà all’invio
composer-switches-on-send-simplify = Cambierà all’invio (Semplifica le risposte: sì)
composer-switches-on-send-to = Passerà a { $names } all’invio
composer-effort-low = Dà la precedenza alla velocità
composer-effort-medium = Standard
composer-effort-high = Ragiona con attenzione
composer-effort-xhigh = Ragiona con ancora più attenzione
composer-effort-max = Ragiona con la massima attenzione
composer-effort-and-ultracode = Effort e Ultracode
composer-tools-heading = Strumenti
composer-tools-both = Ultracode e Fast
composer-tools-simplify = Semplifica le risposte
composer-tools-simplify-on = Semplifica le risposte (sì)
composer-tools-goal = Obiettivo
composer-tools-goal-about = Il prossimo messaggio diventa l’obiettivo

## The message box

composer-placeholder = Scrivi un prompt per l’agente…
composer-chat-placeholder = Scrivi un messaggio…
composer-read-only = Non puoi scrivere a questa sessione da Gasho
composer-shell = Shell
composer-shell-tip = Il testo che inizia con “!” viene eseguito così com’è come comando shell, nella modalità shell di Claude Code
composer-send = Invia
composer-send-run = Esegui
composer-send-schedule = Programma
composer-send-stop = Interrompi (Esc)
composer-session-starting = In attesa dell’avvio della sessione…
composer-session-ended = Questa sessione è terminata

## The line under the message box

composer-hint-send = { $keys } per inviare
composer-hint-run = { $keys } per eseguire il comando shell
composer-hint-break = { $keys } per andare a capo
composer-hint-not-started-here = Questa sessione non è stata avviata da Gasho, quindi non puoi scriverle
composer-too-long = Il messaggio è troppo lungo. Non superare i 20.000 caratteri.
composer-waiting-to-send = { $count ->
    [one] { $count } messaggio in attesa. Verrà inviato al termine del lavoro.
   *[other] { $count } messaggi in attesa. Verranno inviati in ordine al termine del lavoro.
}
composer-waiting-elsewhere = Non puoi rispondere a questa richiesta da Gasho. Rispondi nel terminale o nell’app ufficiale.
composer-unsent = La connessione si è interrotta, quindi l’ultimo prompt potrebbe non essere arrivato.
composer-unsent-put-back = Rimetti nella casella del messaggio
composer-unsent-put-back-of = { $count ->
    [one] Rimetti nella casella del messaggio ({ $count } rimasto)
   *[other] Rimetti nella casella del messaggio ({ $count } rimasti)
}
composer-session-no-model = Non puoi cambiare modello in questa sessione.
composer-session-no-effort = Non puoi cambiare l’Effort in questa sessione.
composer-session-no-ultracode = Non puoi usare Ultracode in questa sessione.
composer-session-no-fast = Non puoi usare Fast in questa sessione.
composer-model-no-model = Il modello attuale non permette di cambiare modello.
composer-model-no-effort = Il modello attuale non permette di cambiare l’Effort.
composer-model-no-ultracode = Non puoi usare Ultracode con il modello attuale.
composer-model-no-fast = Non puoi usare Fast con il modello attuale.

## Attachments (src/attachment.rs)

composer-attach = Allega file
composer-plus-tip = Allega file e altro
composer-drop = Rilascia per allegare
composer-attach-not-to-shell = Non si possono allegare file a un comando shell
composer-attach-shell = Non si possono allegare file a un comando shell.
composer-attach-shell-remove = Non si possono allegare file a un comando shell. Rimuovi gli allegati.
composer-attach-too-many = Puoi allegare al massimo { $count } file
composer-attach-too-large = { $name } supera { $size } MB
composer-attach-too-large-together = Gli allegati possono raggiungere in totale { $size } MB
composer-attach-too-large-to-send = Gli allegati possono raggiungere in totale { $size } MB.
composer-attach-unreadable = Impossibile leggere { $name }: { $error }
composer-attach-folder = Impossibile allegare { $name } perché è una cartella
composer-attach-not-a-file = Impossibile allegare { $name } perché non è un file normale
composer-attach-problems = { $count ->
    [one] { $first } (e { $count } altro problema)
   *[other] { $first } (e altri { $count } problemi)
}

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] { $count } prompt inviato
   *[other] { $count } prompt inviati
}
composer-waiting-cancel = Annulla
composer-waiting-sending = Invio in corso…
composer-waiting-until-done = Verrà inviato al termine del lavoro
composer-waiting-until-done-turn = Verrà inviato al termine del lavoro · sarà il turno { $turn }
composer-waiting-for-step = Arriverà dopo il passaggio attuale · non si può annullare
composer-waiting-until-step = Arriverà dopo il passaggio attuale
composer-waiting-for-answer = Arriverà quando risponderai alla richiesta
composer-waiting-to-join = Si unirà al lavoro sul prompt precedente

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Programma un messaggio
composer-schedule-at = { $date }, { $hour }:{ $minute }
composer-schedule-sending = Invio: { $time } ({ $left })
composer-schedule-soon = a momenti
composer-schedule-in-minutes = tra { $count } min
composer-schedule-in-hours = tra { $count } h
composer-schedule-in-hours-minutes = tra { $hours } h { $minutes } min
composer-schedule-in-days = { $count ->
    [one] tra { $count } giorno
   *[other] tra { $count } giorni
}
composer-schedule-in-days-hours = { $days ->
    [one] tra { $days } giorno e { $hours } h
   *[other] tra { $days } giorni e { $hours } h
}
composer-schedule-sends-note = { $sending }. Verrà inviato anche se questa schermata è chiusa.
composer-schedule-failed = Invio non riuscito: { $time }
composer-schedule-change = Modifica
composer-schedule-cancel = Annulla
composer-schedule-dismiss = Rimuovi
composer-schedule-no-files = Non si può programmare un messaggio con allegati. Rimuovili o non programmarlo.
composer-schedule-no-goal = Non si può programmare un obiettivo. Disattiva Obiettivo o non programmare il messaggio.
composer-schedule-past = L’ora di invio è già passata. Scegline un’altra.
composer-schedule-not-kept = Programmazione non riuscita.
composer-schedule-not-canceled = Annullamento non riuscito.
composer-schedule-heading = Programma un messaggio
composer-schedule-edit-heading = Modifica data e ora di invio
composer-schedule-time = Ora
composer-schedule-pick-later = Non puoi scegliere un’ora già passata.
composer-schedule-confirm = Conferma
composer-schedule-not-changed = Impossibile modificare l’ora.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Turno { $turn } · { $heading }
composer-next-if-stopped = Se interrompi senza rispondere, si passa al primo prompt che hai inviato
composer-next-if-denied = Se neghi, si passa al primo prompt che hai inviato

## A permission request

composer-permission-heading = Richiesta di autorizzazione
composer-permission-input = Input
composer-permission-allow = Consenti
composer-permission-always = Consenti sempre ({ $what })
composer-permission-always-tip = D’ora in poi lo consente senza chiedere: { $what }
composer-permission-deny = Nega
composer-permission-deny-claude = Claude smette di lavorare e attende il tuo prossimo prompt
composer-permission-deny-agent = Comunica a { $agent } che hai negato l’autorizzazione, e { $agent } risponde di conseguenza
composer-permission-old-daemon = Impossibile rispondere da Gasho: la versione di gasho-daemon su questo server di lavoro è troppo vecchia. Rispondi nel terminale o nell’app ufficiale.

## A question

composer-question-from = Domanda di { $agent }
composer-question-many = Scegli tutte le opzioni che vuoi
composer-question-as-message = Non puoi rispondere a questa domanda direttamente da Gasho. Quando rispondi, la domanda nel terminale viene chiusa e la risposta viene inviata a Claude come messaggio successivo.
composer-question-answered = Risposte: { $answered } di { $total }
composer-question-sent = Risposta inviata
composer-question-answer = Rispondi
composer-question-answer-all = Rispondi a tutte le domande
composer-question-stop = Interrompi senza rispondere
composer-question-stop-claude = Interrompe Claude senza rispondere. Claude attende il tuo prossimo prompt.
composer-question-stop-agent = La domanda torna a { $agent } senza risposta
composer-question-bubble = ✋ Domanda

## A question to answer in the terminal

composer-terminal-badge = Rispondi nel terminale
composer-terminal-expired = La domanda è scaduta e non si può più rispondere da Gasho. Rispondi nel terminale.
composer-terminal-undelivered = Questa domanda non è arrivata a Gasho, quindi non si può rispondere da qui. Rispondi nel terminale.
composer-terminal-unanswerable = Non si può più rispondere a questa domanda da Gasho. Rispondi nel terminale.
composer-terminal-attach = Esegui questo comando sul server di lavoro per aprire il terminale di questa sessione (Ctrl+] per uscire).
composer-terminal-list = Esegui questo comando sul server di lavoro per elencare i terminali delle sessioni.
composer-terminal-pick = Trova nell’elenco il nome per la cartella di questa sessione ({ $folder }) e aprilo con { $command } (Ctrl+] per uscire).
composer-terminal-pick-command = gasho-daemon attach <nome>
composer-open-official-app = Apri nell’app ufficiale

## A plan to approve

composer-plan-heading = Approvazione del piano
composer-plan-question = { $agent } ha preparato un piano. Procedere?
composer-plan-auto = Sì, in modalità auto
composer-plan-edits = Sì, ma approvo le modifiche una per una
composer-plan-edits-tip = Chiede l’autorizzazione ogni volta che modifica un file
composer-plan-revise = Indica cosa cambiare
composer-plan-send = Invia
composer-plan-stop = Interrompi
composer-plan-stop-tip = Interrompe Claude senza approvare il piano. Claude attende il tuo prossimo prompt.

## The work running in the background

composer-background-heading = In esecuzione in background
composer-background-show = Mostra cosa è in esecuzione in background
composer-background-hide = Nascondi cosa è in esecuzione in background
composer-background-stop = Interrompi
composer-background-stop-tip = Interrompe l’attività nell’elenco delle attività di Claude Code. Claude ne viene informato.
composer-background-stop-all = Interrompi tutto
composer-background-stop-all-tip = Interrompe tutto ciò che è in esecuzione in background
composer-background-stopping = Interruzione in corso…

## A paused session coming back

composer-resuming = Ripresa di { $agent } in corso.
composer-not-resumed = Ripresa non riuscita: { $error }
composer-resume-again = Riprova
