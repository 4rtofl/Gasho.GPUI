# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } ha finito
app-notification-error = Sessione { $session } interrotta da un errore
app-notification-question = { $session } ha una domanda per te
app-notification-plan = { $session } attende che tu approvi il piano
app-notification-permission = { $session } attende la tua autorizzazione
app-notification-idle = { $session } attende il prossimo prompt
app-notification-open = Apri

## Before the connection (src/ui/auth.rs)

app-connecting = Connessione a gasho-hub in corso…
app-connect-failed = Impossibile connettersi a gasho-hub
app-connect-failed-note = Verifica l’URL del server, poi riprova a connetterti.
app-server-url = URL del server
app-reconnect = Riconnetti
app-register-again = Registra di nuovo
app-register-title = Registra questo dispositivo
app-register-note = Per usare Gasho, registra questo dispositivo con un codice di registrazione.
app-registration-code = Codice di registrazione
app-device-name = Nome di questo dispositivo
app-code-how = Puoi ottenere un codice di registrazione in uno di questi modi. Ogni codice si può usare una sola volta, entro 10 minuti.
app-code-by-command = Esegui { $command } sul server Gasho
app-code-by-device = Su un dispositivo registrato, apri la schermata Dispositivi di Gasho
app-connects-to = Server: { $url }
app-change-server = Modifica

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Il server Gasho (gasho-hub) è più vecchio di questa app, quindi alcune cose non funzioneranno correttamente. Aggiorna il server Gasho dalla schermata Dispositivi.
app-outdated = L’app GPUI (gasho-gpui) è più vecchia del server Gasho, quindi alcune cose non funzioneranno correttamente. Aggiorna l’app GPUI.
app-open-devices = Apri Dispositivi
app-open-releases = Apri le release dell’app GPUI

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Home
app-worktree-not-listed = Questo worktree non è nella barra laterale.
app-worktree-empty = Questo worktree non ha sessioni. Avviane una con il + a destra delle schede, oppure riapri una conversazione passata dalla cronologia a sinistra.
app-worktree-of-registered = È un worktree di un repository che hai aggiunto, quindi resta nella barra laterale finché compare nell’elenco di Git.
app-worktree-of-registered-named = È un worktree di un repository che hai aggiunto ({ $repo }), quindi resta nella barra laterale finché compare nell’elenco di Git.
app-worktree-forget = Rimuovi dalla barra laterale
app-session-starting = Avvio della sessione in corso. Apparirà tra poco.
app-session-not-gasho = Questa sessione non viene mostrata perché non è stata avviata da Gasho.
app-session-missing = Impossibile trovare questa sessione. È terminata, oppure gasho-daemon su questo server di lavoro non è connesso.
app-session-missing-on = Impossibile trovare questa sessione. È terminata, oppure gasho-daemon su { $server } non è connesso.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Cerca worktree, sessioni e azioni
app-palette-none = Nessun risultato per “{ $query }”
app-palette-move = Naviga
app-palette-run = Esegui
app-palette-toggle = Apri o chiudi
app-palette-actions = Azioni
app-palette-pages = Pagine
app-palette-worktrees = Worktree
app-palette-sessions = Sessioni
app-palette-open-sidebar = Apri la barra laterale
app-palette-fold-sidebar = Comprimi la barra laterale
app-palette-next = Vai al worktree successivo
app-palette-no-next = Questo è l’ultimo worktree nella barra laterale.
app-palette-previous = Vai al worktree precedente
app-palette-no-previous = Questo è il primo worktree nella barra laterale.
app-palette-delete-session = Elimina la sessione aperta…
app-palette-no-session = Disponibile quando una sessione è aperta.
app-palette-new-session = Nuova sessione…
app-palette-repos = Aggiungi o rimuovi repository…
app-palette-clone = Clona un repository…
app-palette-settings = Impostazioni
app-palette-accounts = Account
app-palette-branch = Branch { $branch }
app-palette-folder = Cartella { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-name = Nuovo nome
app-new-heading-name = Nome della nuova intestazione
app-heading-name = Nome dell’intestazione
app-filter-conversations = Filtra per prompt o prima riga
app-search-settings = Cerca impostazioni
app-login-code = Codice
app-api-name = Es.: server di inferenza aziendale
app-reaction-name = Es.: epic-review
app-folder-name = Es.: my-workspace
app-clone-repo = owner/name o un URL di GitHub
app-clone-folder = Se vuoto, il nome del repository
app-other-answer = Altro (rispondi con parole tue)
app-plan-feedback = Scrivi cosa cambiare e Claude rifarà il piano
app-screen-feedback = Spiega a { $agent } il motivo o cosa fare invece (opzionale)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Per usarlo, imposta un modello e una chiave API in ~/.qwen/ su { $server }.
app-agent-needs-login = Per usarlo, esegui { $command } su { $server }.
app-agent-not-checked = Impossibile verificare { $agent } su { $server }.
app-launch-tip = { $action }: { $agent } (clic destro o pressione prolungata per scegliere un agente)
app-no-server-launches = Nessun server di lavoro può avviare una sessione.
app-folder-missing = Inserisci una cartella.
app-launched = Sessione avviata
app-launched-warning = Sessione avviata ({ $warning })
app-launch-failed = Avvio non riuscito
app-launch-failed-why = Avvio non riuscito: { $error }
app-not-launched = Avvio non riuscito.
app-not-launched-in = Nuova sessione in “{ $worktree }”: { $why }
app-unknown-reason = motivo sconosciuto
app-register-folder-in-panel = Puoi aggiungere questa cartella da “Aggiungi repository” nella barra laterale.
app-register-folder-in-menu = Puoi aggiungere questa cartella da “Aggiungi o rimuovi repository…” nel menu dei filtri.

## The open session (src/ui/mod.rs)

app-result-lost = La connessione si è interrotta prima che arrivasse il risultato. Se l’invio non è andato a buon fine, riprova.
app-refused = gasho-hub ha rifiutato la richiesta: { $error }
app-send-failed = Invio non riuscito
app-send-failed-why = Invio non riuscito: { $error }
app-not-sent = Invio non riuscito.
app-sent-unknown = La connessione al server Gasho si è interrotta, quindi il prompt potrebbe non essere stato inviato. Un prompt che arriva mentre Claude è al lavoro appare nella conversazione al termine del lavoro. Se non appare, rimettilo nella casella del messaggio e invialo di nuovo.
app-sent-unknown-unread = La connessione al server Gasho si è interrotta, quindi il prompt potrebbe non essere stato inviato. Un prompt che arriva mentre Claude è al lavoro appare nella conversazione al termine del lavoro. Scorri verso l’alto per caricare ciò che è stato detto durante l’interruzione. Se non è nemmeno lì, rimettilo nella casella del messaggio e invialo di nuovo.
app-hub-connection-lost = La connessione a gasho-hub si è interrotta.
app-resume-unknown = La connessione si è interrotta, quindi la sessione potrebbe non essere stata ripresa.
app-stopped = Interrotto
app-stop-failed = Interruzione non riuscita
app-task-not-stopped = Impossibile interrompere l’attività.
app-task-stop-failed = Impossibile interrompere l’attività
app-not-answered = Impossibile inviare la risposta.
app-cancel-failed = Annullamento non riuscito
app-background-not-kept = Impossibile salvare lo stato (aperto o chiuso) dell’elenco delle attività in background. { $error }
app-skills-outdated = La versione di gasho-daemon su questo server di lavoro è troppo vecchia per suggerire le skill. Aggiorna gasho-daemon.
app-skills-failed = Impossibile caricare le skill: { $error }
app-skills-not-loaded = motivo sconosciuto
app-skills-loading = Caricamento delle skill…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = In questa sessione non si possono allegare file.
app-attach-remove = In questa sessione non si possono allegare file. Rimuovi gli allegati.
app-attach-pick = Scegli i file da allegare
app-attach-pick-failed = Impossibile aprire la selezione dei file: { $error }
app-save-where-failed = Impossibile aprire la finestra di salvataggio: { $error }
app-file-saved = Salvato: { $path }
app-file-not-saved = Salvataggio non riuscito: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Impossibile caricare le conversazioni passate.
app-history-not-reopened = Impossibile riaprire la conversazione.
app-history-read-failed = Impossibile caricare la cronologia. { $error }
app-history-resume-failed = Ripresa non riuscita. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Impossibile uscire dall’account: { $error }
app-not-marked-read = Impossibile segnare le notifiche come lette: { $error }
app-worktree-not-moved = Impossibile spostare “{ $worktree }” ({ $reason }).
app-sidebar-not-kept = Impossibile salvare lo stato della barra laterale. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Disponibile
app-agent-logged-out = Accesso non effettuato
app-agent-unknown = Impossibile verificare lo stato
app-agy-missing = Impossibile trovare agy (mettilo nel PATH o indicane la posizione con GASHO_AGY_BIN)
app-agy-hub-outdated = Per usarlo, aggiorna il server Gasho alla versione { $version } o successiva

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Aperta
app-ref-draft = Bozza
app-ref-done = Completata
app-ref-not-planned = Non prevista
app-ref-merged = Merge eseguito
app-ref-closed = Chiusa
app-ref-issue-opened = ha aperto questa issue ({ $date })
app-ref-pr-opened = ha aperto questa PR ({ $date })
app-ref-pr-merged = · chiusa ({ $date })
app-ref-files = { $count } file
app-ref-no-changes = Nessuna modifica
app-ref-sub-issues = Sub-issue { $done }/{ $total }
app-ref-no-sub-issues = Nessuna sub-issue
app-ref-comments = { $count ->
    [one] { $count } commento
   *[other] { $count } commenti
}
app-ref-closed-on = Chiusa ({ $date })
app-ref-missing = Impossibile trovare #{ $number }
app-ref-failed = Impossibile caricare i dati da GitHub
app-ref-gh-logged-out = Su questa macchina gh non ha effettuato l’accesso. Per vedere i dati, esegui gh auth login in un terminale.
app-ref-rate-limit = È stato raggiunto il limite dell’API. Riprova tra un po’.
app-ref-gh-missing = gh non è installato su questa macchina.

## Small parts

app-resize-tip = Trascina per ridimensionare (doppio clic per ripristinare)
app-undo = Annulla
app-badge = { $count ->
    [one] { $count } sessione in attesa di te
   *[other] { $count } sessioni in attesa di te
}
app-desktop-comment = L’app nativa di { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Impossibile stabilire dove mettere il file delle impostazioni (imposta { $variable })
app-config-failed = Impossibile leggere o scrivere il file delle impostazioni: { $error }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = La registrazione di questo dispositivo non è più valida. Registralo di nuovo.
app-hub-too-old = Questo gasho-hub è troppo vecchio. Usa il protocollo { $protocol }, mentre questa app supporta le versioni { $from }–{ $to }.
app-hub-too-new = Questa app GPUI è troppo vecchia. gasho-hub usa il protocollo { $protocol }, mentre questa app supporta le versioni { $from }–{ $to }.
app-hub-url = L’URL deve iniziare con http:// o https://: { $url }
app-hub-not-there = { $url } non risponde come gasho-hub ({ $why }). { $then }
app-hub-not-where-told = { $hub }, indicato da { $url }, non risponde come gasho-hub ({ $why })
app-hub-no-answer = Impossibile connettersi: { $error }
app-hub-unreachable = Impossibile connettersi a gasho-hub: { $error }
app-hub-status = { $what } ha restituito { $status }
app-hub-status-why = gasho-hub ha restituito { $status }: { $why }
app-hub-odd-answer = La risposta di { $path } non è nel formato di gasho-hub
app-hub-not-ok = { $path } ha restituito ok: false
app-hub-path-unread = Impossibile leggere { $path }: { $error }
app-hub-not-json = La risposta di { $path } non è un JSON con { "{" }"hub"{ "}" }
app-hub-not-url = Il valore di hub in { $path } non è un URL: { $value }
app-hub-no-cookie = Nella risposta di gasho-hub manca il cookie gasho_device
app-hub-answer-unread = Impossibile leggere la risposta: { $error }
app-hub-file-unread = Impossibile leggere il file ({ $status })
app-hub-file-unread-why = Impossibile leggere il file ({ $status }): { $why }
app-hub-file-cut = Impossibile leggere il file per intero: { $error }
app-hub-file-too-large = Il file è troppo grande (limite: { $limit } MiB)
app-hub-image-failed = Impossibile leggere l’immagine: { $error }
app-hub-image-unread = Impossibile leggere l’immagine ({ $status })
app-hub-download-failed = Impossibile scaricare il file ({ $status })
app-hub-download-failed-why = Impossibile scaricare il file ({ $status }): { $why }
app-hub-save-cut = Impossibile salvare il file per intero: { $error }
app-hub-save-not-placed = Impossibile mettere il file nella posizione di salvataggio: { $error }
app-hub-no-temporary = Impossibile creare un file temporaneo
app-hub-no-temporary-why = Impossibile creare un file temporaneo: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = Impossibile connettersi a { $url }: { $error }
app-ws-cookie = Impossibile inserire il token salvato in un cookie
app-ws-no-wait = Impossibile predisporre l’attesa del WebSocket: { $error }
app-ws-no-thread = Impossibile avviare il thread del WebSocket: { $error }
app-ws-over = La connessione a gasho-hub è chiusa
app-ws-handshake = Tempo scaduto per l’handshake
app-ws-ping = gasho-hub non risponde ai ping
app-ws-closed = gasho-hub ha chiuso la connessione
app-ws-closed-code = gasho-hub ha chiuso la connessione ({ $code })
app-ws-closed-why = gasho-hub ha chiuso la connessione ({ $code }: { $reason })
app-ws-kind = Impossibile attendere su questo tipo di connessione
app-ws-address = Impossibile trovare un indirizzo per { $host }
