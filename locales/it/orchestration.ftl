# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orchestrazione

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Questa sessione diventa l’orchestratore: affida il lavoro a sessioni di altri agenti e modelli, poi ne riunisce i risultati.
orchestration-commander-model = Modello dell’orchestratore
orchestration-launch = Avvia con orchestrazione…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } di { $agent }
orchestration-limit-of-account = { $limit } di { $agent } ({ $account })
orchestration-limit-of-model = Limite per { $model }
orchestration-reached = { $limit } raggiunto.
orchestration-used = { $limit }: { $percent }% utilizzato.
orchestration-near = { $limit } quasi raggiunto.
orchestration-as-reached = { $limit } raggiunto
orchestration-as-used = { $limit }: { $percent }% utilizzato
orchestration-as-near = { $limit } quasi raggiunto
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Il reset è già avvenuto.
orchestration-stays-once-usable = Potrai continuare in questa conversazione quando il limite lo permetterà di nuovo
orchestration-stays-after-reset = Potrai continuare in questa conversazione dopo il reset
orchestration-stays = Puoi continuare in questa conversazione così com’è
orchestration-not-switched = “Non cambiare”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Passaggio di consegne dell’orchestratore
orchestration-handoff-about = “Passa le consegne” rende il modello scelto il nuovo orchestratore. Il modello riceve l’avanzamento dei passaggi e i lavori in corso, poi continua. Questa conversazione viene conservata.
orchestration-handoff-none = Al momento nessun modello può subentrare: sono tutti non disponibili o vicini al limite di utilizzo. Questa conversazione viene conservata.
orchestration-handoff-best = Consigliato
orchestration-handoff-keep = Non cambiare
orchestration-handoff-go = Passa le consegne
orchestration-handoff-going = Passaggio in corso…
orchestration-handoff-failed = Qualcosa è andato storto. Riprova.
orchestration-handoff-notice = Passaggio di consegne di “{ $session }”: { $says }
orchestration-rerouted = Passato da { $from } a { $to }
orchestration-trust = Attendibilità della cartella
orchestration-trust-asks = Considerare attendibile questa cartella e avviare “{ $name }”?
orchestration-trust-about = Se la consideri attendibile, Claude Code potrà leggere e scrivere i file di questa cartella ed eseguire comandi. Le impostazioni e gli hook della cartella possono essere eseguiti senza chiedertelo. Claude Code ricorderà la tua scelta e non te lo chiederà più.
orchestration-trust-changed = Gli avvisi di Claude Code sono cambiati, quindi la cartella non è ancora considerata attendibile. Controlla i nuovi avvisi e rispondi di nuovo.
orchestration-trust-refusing = “Non attendibile”: l’attività non si avvia e l’orchestratore ne viene informato
orchestration-trust-refuse = Non attendibile
orchestration-trust-go = Considera attendibile e avvia
orchestration-trust-going = Avvio in corso…
orchestration-trust-notice = Attendibilità della cartella di “{ $name }”: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } non è installato
orchestration-logged-out = Accesso a { $agent } non effettuato
orchestration-untold = Impossibile verificare { $agent }
orchestration-no-account = Questa connessione API non esiste

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } ruolo · { $changed }
   *[other] { $count } ruoli · { $changed }
}
orchestration-value-built-in = senza modifiche
orchestration-value-changed = con modifiche
orchestration-needs-update = Aggiornamento necessario
orchestration-old-hub = Serve una versione del server Gasho (gasho-hub) in grado di salvare queste impostazioni. Aggiorna gasho-hub per modificarle qui.
orchestration-old-daemon = Nessun server di lavoro ha una versione di gasho-daemon che supporta queste impostazioni. Aggiorna gasho-daemon per modificarle qui.
orchestration-not-saved-yet = Ciò che vedi qui non è ancora salvato. Gli altri dispositivi e gasho-daemon usano ancora le impostazioni precedenti.
orchestration-not-kept = Salvataggio non riuscito: { $why }
orchestration-discard = Scarta le modifiche
orchestration-save-again = Salva di nuovo
orchestration-reset = Ripristina predefinite
orchestration-reset-ask = Eliminare tutte le impostazioni di orchestrazione e tornare ai valori predefiniti integrati? Verranno eliminati anche i ruoli che hai aggiunto e i punti di forza che hai modificato.
orchestration-reset-confirm = Torna ai valori predefiniti integrati

## Its orchestrator

orchestration-commander = Orchestratore
orchestration-commander-about = Il modello selezionato all’inizio quando attivi “Orchestrazione” nella schermata di avvio della sessione
orchestration-commander-none = Non impostato (lo scegli nella schermata di avvio della sessione)
orchestration-own-model = Modello predefinito
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (connessione API)
orchestration-api-of = Connessione API per { $agent }

## Its roles

orchestration-roles = Modelli per ogni ruolo
orchestration-roles-about = I ruoli sono i tipi di lavoro che l’orchestratore affida. Ogni ruolo va al primo candidato utilizzabile, a partire dall’alto. Uguale su tutti i dispositivi.
orchestration-role = Ruolo
orchestration-role-model = Modello
orchestration-role-and-model = Ruolo e modello
orchestration-role-own = Personalizzato
orchestration-role-changed = Modificato
orchestration-role-no-model = Al momento nessun modello è disponibile
orchestration-role-others = { $count ->
    [one] e { $count } altro
   *[other] e altri { $count }
}
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon legge l’elenco dei modelli di { $agent } la prima volta che gli affida un lavoro
orchestration-unread-short = Disponibilità non ancora nota
orchestration-role-reset = Ripristina questo ruolo
orchestration-role-delete = Elimina questo ruolo
orchestration-candidate-add = Aggiungi un modello…
orchestration-candidate-remove = Rimuovi dai candidati
orchestration-role-new = Aggiungi un ruolo
orchestration-role-new-name = Nome del ruolo (es.: Traduzione)
orchestration-role-new-model = Modello…
orchestration-role-new-add = Aggiungi
orchestration-role-no-name = Inserisci un nome per il ruolo.
orchestration-role-there = “{ $name }” esiste già.
orchestration-role-pick-model = Scegli un modello per il ruolo.
orchestration-role-too-many = Puoi modificare o aggiungere al massimo { $max } ruoli in totale.

## The Effort of a role

orchestration-effort-recommended = Consigliato
orchestration-effort-recommended-of = Consigliato ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Fisso
orchestration-effort-as-role = Uguale al ruolo
orchestration-effort-fixed-about = Usa questo livello qualunque cosa decida l’orchestratore, o uno vicino se il modello non lo ha.
orchestration-effort-about = Decide l’orchestratore, in base alla difficoltà del lavoro.
orchestration-effort-usual-about = Di solito { $usual }. L’orchestratore può cambiarlo in base al lavoro.
orchestration-effort-range-about = Di solito { $usual }, e { $hard } per i lavori difficili. L’orchestratore può cambiarlo.

## What the models are good at

orchestration-models = Punti di forza dei modelli
orchestration-models-about = L’orchestratore li legge quando sceglie il modello a cui affidare un lavoro. Uguale su tutti i dispositivi.
orchestration-models-others = Altri modelli ({ $count })
orchestration-models-none = Ancora nessun punto di forza indicato
orchestration-tags = Punti di forza (separati da virgole)
orchestration-tags-example = Es.: velocità, ricerca
orchestration-tags-too-many = Puoi inserire al massimo { $max } punti di forza.
orchestration-tag-too-long = Ogni punto di forza può avere al massimo { $max } caratteri.
orchestration-note = Note
orchestration-note-example = Es.: bravo nella revisione di codice Rust
orchestration-model-reset = Ripristina valori integrati
orchestration-model-clear = Cancella

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Quando un limite è vicino
orchestration-limits-about = Quanta parte di un limite si può usare prima di passare a un altro modello, così il lavoro non si ferma. Il lavoro affidato cambia modello automaticamente; per l’orchestratore, Gasho ti chiede prima conferma. Uguale su tutti i dispositivi.
orchestration-limits-worker = Lavoro affidato
orchestration-limits-worker-about = Oltre questa percentuale, il lavoro passa automaticamente al candidato successivo del ruolo
orchestration-limits-commander-about = Oltre questa percentuale, nella conversazione ti viene chiesto se passare le consegne a un altro modello
orchestration-limits-default = { $share }% (predefinito)
