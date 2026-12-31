# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count ->
    [one] { $count } chiamata a strumento
   *[other] { $count } chiamate a strumenti
}
conversation-tool-input = Input
conversation-tool-result = { $count ->
    [one] Risultato ({ $count } carattere)
   *[other] Risultato ({ $count } caratteri)
}
conversation-tool-error = { $count ->
    [one] Errore ({ $count } carattere)
   *[other] Errore ({ $count } caratteri)
}
conversation-tool-result-label = Risultato
conversation-tool-no-result = (Non ancora disponibile)
conversation-tool-no-output = (Nessun output)
conversation-tool-failed = Errore
conversation-tools-failed = { $count ->
    [one] { $count } errore
   *[other] { $count } errori
}
conversation-subagent = Subagente
conversation-copy = Copia
conversation-copied = Copiato

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Il server di lavoro “{ $server }” è offline. Il resto verrà caricato quando il server sarà connesso.
conversation-not-loaded = Impossibile caricare la conversazione: { $error }
conversation-empty = Ancora nessun messaggio
conversation-loading-older = Caricamento dei messaggi precedenti…

## Lines of the conversation

conversation-unreadable = Impossibile mostrare questa riga
conversation-interrupted = Interrotto
conversation-summarized = Conversazione riassunta
conversation-link-disabled = Link disattivato per sicurezza

## What the person sent

conversation-sent = Messaggi inviati da te
conversation-image = Immagine
conversation-pending-command = In attesa di esecuzione (al termine del lavoro)
conversation-pending-running = Esecuzione in corso…
conversation-pending-message = In attesa di invio (al termine del lavoro)
conversation-pending-step = In attesa di invio (dopo il passaggio attuale)

## Files and images

conversation-press-to-show = { $name } (fai clic per visualizzare)
conversation-press-to-save = { $name } (fai clic per salvare)
conversation-press-to-enlarge = { $name } (fai clic per ingrandire)
conversation-files-offline = Il server di lavoro è offline, quindi non è possibile salvare i file.
conversation-media-offline = Il server di lavoro è offline, quindi non è possibile mostrare immagini e video.
conversation-media-files-offline = Il server di lavoro è offline, quindi non è possibile mostrare immagini e video né salvare i file.
conversation-files-not-sent = Invio non riuscito: { $error }
conversation-no-reason = (nessun motivo registrato)
conversation-image-named = Immagine: { $name }
conversation-image-unsupported = { $name }: impossibile mostrare questo formato ({ $type })
conversation-image-missing = { $name }: impossibile mostrare l’immagine (il file potrebbe essere stato eliminato o spostato)
conversation-type-unknown = tipo sconosciuto

## An image over the whole window

conversation-viewer-previous = Precedente (←)
conversation-viewer-next = Successiva (→)
conversation-viewer-unsupported = Impossibile mostrare questo formato ({ $type })
conversation-viewer-missing = Impossibile mostrare l’immagine (il file potrebbe essere stato eliminato o spostato)
conversation-viewer-unreadable = Impossibile leggere l’immagine. Il file potrebbe non esserci più, oppure il server di lavoro potrebbe non essere connesso.
conversation-viewer-scale = Zoom
conversation-viewer-fit = Adatta
conversation-viewer-fit-tip = Adatta alla vista l’intera immagine
conversation-subtasks = Lavoro affidato
conversation-subtask-open = Apri
conversation-subtask-stop = Interrompi
conversation-subtask-stopping = Interruzione in corso…
conversation-subtask-stop-tip = Interrompe questo lavoro. La conversazione resta e puoi aprirla più tardi
conversation-subtask-not-stopped = Impossibile interromperlo
conversation-subtask-full = Apri a schermo intero
conversation-subtasks-given = Attività delegate: { $count }
conversation-subtask-working = Al lavoro
conversation-subtask-done = Completato
conversation-subtask-stopped = Interrotto
conversation-subtask-unfinished = Non completato
conversation-subtask-not-started = Impossibile avviarlo: { $error }
conversation-subtasks-used = Agenti incaricati
conversation-subtasks-more = { $count ->
    [one] { $count } altro
   *[other] Altri { $count }
}
