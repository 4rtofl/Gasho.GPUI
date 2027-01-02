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
app-notice-done = Risposta completata
app-notice-permission = In attesa di te
app-notice-idle = Pronta per l’input
app-notice-error = Interrotta da un errore
app-notification-open = Apri

## Before the connection (src/ui/auth.rs)

app-connecting = Connessione al server Gasho in corso…
app-connect-failed = Impossibile connettersi al server Gasho
app-connect-failed-note = Gasho riprova automaticamente. Se hai cambiato l’URL, premi “Riconnetti”.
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
app-list-unread-newer = Impossibile leggere il nuovo elenco ricevuto dal server Gasho (gasho-hub). Quello mostrato è il precedente, quindi alcune informazioni non sono aggiornate.
app-list-unread-first = Impossibile leggere l’elenco ricevuto dal server Gasho (gasho-hub), quindi non si possono mostrare i server di lavoro e le sessioni.
app-list-unread-update = { $told } Aggiorna l’app GPUI e il server Gasho all’ultima versione.
app-list-unread = Impossibile leggere l’elenco.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = È disponibile la versione { $version }. Aggiorna l’app nello stesso modo in cui l’hai installata.
app-update-by-package = È disponibile la versione { $version }. Aggiorna l’app con questo comando.
app-update-move-app = È disponibile la versione { $version }. Per aggiornare da qui, sposta { $app }.app nella cartella Applicazioni e riapri l’app.
app-update-downloading = Download di { $version } in corso ({ $percent }%)
app-update-checking = Verifica di { $version } in corso…
app-update-ready = La versione { $version } è pronta. Se riapri l’app, il testo non inviato andrà perso.
app-update-ready-unsaved = La versione { $version } è pronta. Se riapri l’app, il testo non inviato e le modifiche ai file non salvate andranno persi.
app-update-leave = Riapri
app-update-leaving = Riapertura con { $version } in corso…
app-update-failed = Aggiornamento a { $version } non riuscito. { $why }.
app-update-again = Riprova
app-update-open-release = Apri la release
app-update-did-not-start = La versione { $version } non si è avviata, quindi è stata ripristinata la { $this }.
app-update-not-put = Impossibile passare a { $version }, quindi è stata riaperta la { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Home
app-worktree-not-listed = Questo worktree non è nella barra laterale.
app-worktree-empty = Questo worktree non ha sessioni. Avviane una con il + a destra delle schede, oppure riapri una conversazione passata dalla cronologia a sinistra.
app-worktree-empty-without-tabs = Questo worktree non ha sessioni. Avviane una, oppure riapri una conversazione passata dalla cronologia, a sinistra nella riga in alto.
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
app-palette-next-session = Vai alla sessione successiva
app-palette-no-next-session = Questa è l’ultima sessione nella barra laterale.
app-palette-previous-session = Vai alla sessione precedente
app-palette-no-previous-session = Questa è la prima sessione nella barra laterale.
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
app-folder-missing = Inserisci una cartella.
app-launched = Sessione avviata
app-launched-warning = Sessione avviata ({ $warning })
app-not-launched = Avvio non riuscito.
app-not-launched-in = Nuova sessione in “{ $worktree }”: { $why }
app-unknown-reason = motivo sconosciuto
app-register-folder-in-panel = Puoi aggiungere questa cartella da “Aggiungi repository” nella barra laterale.
app-register-folder-in-menu = Puoi aggiungere questa cartella da “Aggiungi o rimuovi repository…” nel menu dei filtri.

## The open session (src/ui/mod.rs)

app-send-failed = Invio non riuscito
app-not-sent = Invio non riuscito.
app-task-not-stopped = Impossibile interrompere l’attività.
app-not-answered = Impossibile inviare la risposta.
app-cancel-failed = Annullamento non riuscito.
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

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Impossibile uscire dall’account: { $error }
app-worktree-not-moved = Impossibile spostare { $worktrees } ({ $reason }).
app-worktree-not-moved-first = “{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, “{ $worktree }”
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
app-settings-not-kept = Impossibile salvare le impostazioni. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Questo dispositivo non è registrato.
app-hub-shuts-out = Il server Gasho non consente le connessioni dalla rete di questo dispositivo. Verifica le impostazioni del server Gasho (GASHO_ALLOW_NETS) oppure usa un URL https://.
app-hub-too-old = Questo gasho-hub è troppo vecchio. Usa il protocollo { $protocol }, mentre questa app supporta le versioni { $from }–{ $to }.
app-hub-too-new = Questa app GPUI è troppo vecchia. gasho-hub usa il protocollo { $protocol }, mentre questa app supporta le versioni { $from }–{ $to }.
app-hub-url = L’URL deve iniziare con http:// o https://: { $url }
app-hub-not-there = { $url } non risponde come server Gasho ({ $why }). { $then }
app-hub-not-where-told = { $hub }, indicato da { $url }, non risponde come server Gasho ({ $why })
app-hub-unreachable = Impossibile connettersi al server Gasho.
app-hub-status = { $path } ha restituito { $status }
app-hub-status-alone = Il server Gasho ha restituito { $status }
app-hub-status-why = Il server Gasho ha restituito { $status }: { $why }
app-hub-odd-answer = La risposta di { $path } non è nel formato di un server Gasho
app-hub-not-ok = { $path } ha restituito ok: false
app-hub-not-json = La risposta di { $path } non è un JSON con { "{" }"hub"{ "}" }
app-hub-not-url = Il valore di hub in { $path } non è un URL: { $value }
app-hub-redirect-not-followed = Questa app non passa automaticamente all’indirizzo a cui reindirizza { $path }. Se hai spostato il server, registra di nuovo il dispositivo con il nuovo URL.
app-hub-not-followed = Questa app non passa automaticamente a { $hub }, l’indirizzo indicato da { $path }. Se hai spostato il server, registra di nuovo il dispositivo con il nuovo URL.
app-hub-no-cookie = Nella risposta del server Gasho manca il cookie gasho_device
app-hub-refused-too-often = Troppi tentativi. Attendi qualche minuto, poi inserisci di nuovo il codice.
app-hub-refused-code = Il codice è errato, già usato o scaduto.
app-hub-refused = Errore ({ $status }): { $why }
app-hub-answer-unread = Impossibile leggere la risposta: { $error }
app-hub-file-unread = Impossibile leggere il file ({ $status })
app-hub-file-unread-why = Impossibile leggere il file ({ $status }): { $why }
app-hub-file-cut = Impossibile leggere il file per intero: { $error }
app-hub-file-cut-or-changed = La connessione si è interrotta o il file è cambiato durante la lettura
app-hub-file-size-unknown = Impossibile conoscere la dimensione del file
app-hub-file-refused = Il server di lavoro non è riuscito a leggere questo file (403)
app-hub-file-gone = Il file non esiste (è stato eliminato o spostato)
app-hub-file-offline = Impossibile leggere il file perché il server di lavoro è offline (503)
app-hub-file-no-answer = Il server di lavoro non ha risposto (504)
app-hub-file-too-large = Il file è troppo grande (limite: { $limit } MiB)
app-hub-image-failed = Impossibile leggere l’immagine: { $error }
app-hub-image-unread = Impossibile leggere l’immagine ({ $status })
app-hub-download-failed = Impossibile scaricare il file ({ $status })
app-hub-download-failed-why = Impossibile scaricare il file ({ $status }): { $why }
app-hub-save-cut = Impossibile salvare il file per intero: { $error }
app-hub-save-not-placed = Impossibile mettere il file nella posizione di salvataggio: { $error }
app-hub-no-temporary = Impossibile creare un file temporaneo
app-hub-no-temporary-why = Impossibile creare un file temporaneo: { $error }
app-hub-no-connection = Impossibile connettersi a gasho-hub: { $error }
app-hub-component-refused = Impossibile scaricare il componente ({ $status })
app-hub-component-refused-why = Impossibile scaricare il componente ({ $status }): { $why }
app-hub-component-failed = Impossibile scaricare il componente: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = È già in corso un altro aggiornamento. Attendi che finisca.
app-update-unreachable = Impossibile connettersi al sito di download: { $error }
app-update-status = Il sito di download ha restituito { $status }
app-update-answer-unread = Impossibile leggere la risposta del sito di download: { $error }
app-update-cut = Il download si è interrotto: { $error }
app-update-no-folder = Impossibile creare una cartella per l’aggiornamento: { $error }
app-update-no-lock = Impossibile acquisire il lock per l’aggiornamento: { $error }
app-update-not-written = Impossibile salvare il file scaricato: { $error }
app-update-wrong-size = { $file } è di { $came } B, ma il sito di download indica { $told } B
app-update-wrong-sha256 = L’hash SHA-256 di { $file } non corrisponde a quello indicato dal sito di download
app-update-not-unpacked = Impossibile estrarre { $file }: { $error }
app-update-bad-path = L’archivio contiene un percorso che porta fuori dall’archivio stesso o un link: { $path }
app-update-without-app = { $file } non contiene questa app
app-update-no-program = L’archivio non contiene programmi eseguibili
app-update-not-run = Impossibile eseguire la nuova versione: { $error }
app-update-run-failed = Impossibile eseguire la nuova versione ({ $status })
app-update-says-nothing = La nuova versione non indica di quale app si tratta
app-update-says-unread = Impossibile leggere la risposta della nuova versione
app-update-other-app = L’archivio contiene { $found }, non { $told }
app-update-not-started = Impossibile avviare il processo di aggiornamento: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Impossibile connettersi a { $url }: { $error }
app-ws-cookie = Impossibile inserire il token salvato in un cookie
app-ws-no-wait = Impossibile predisporre l’attesa del WebSocket: { $error }
app-ws-no-thread = Impossibile avviare il thread del WebSocket: { $error }
app-ws-handshake = Tempo scaduto per l’handshake
app-ws-ping = gasho-hub non risponde ai ping
app-ws-closed = gasho-hub ha chiuso la connessione
app-ws-closed-code = gasho-hub ha chiuso la connessione ({ $code })
app-ws-closed-why = gasho-hub ha chiuso la connessione ({ $code }: { $reason })
app-ws-cut = La connessione a gasho-hub si è interrotta
app-ws-kind = Impossibile attendere su questo tipo di connessione
app-ws-address = Impossibile trovare un indirizzo per { $host }
app-ws-full = Invio non riuscito perché gasho-hub non accetta messaggi
app-ws-too-large = Impossibile inviare il messaggio perché è troppo grande

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = Nella pagina manca gashoHost
app-page-version = Le versioni di gashoHost non corrispondono (pagina: { $page }, questa app: { $app })
app-page-stopped = L’app si è arrestata: { $error }
app-page-no-reason = La pagina non ha indicato il motivo
app-page-no-answer = La pagina non ha risposto
app-direct-registers-both = Viene registrato anche il gasho-daemon di questa macchina; intestazioni e impostazioni restano.
app-direct-back = Usa senza registrare
app-direct-moved = Il gasho-daemon di questa macchina è stato registrato su un server Gasho. Registra anche questo dispositivo per riprendere da dove eri.
app-direct-not-registered = Impossibile registrare il gasho-daemon di questa macchina: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = L’app Android non ha fornito un host
