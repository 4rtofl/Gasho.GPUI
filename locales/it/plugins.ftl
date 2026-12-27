# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Plugin
plugins-search = Cerca per nome o funzione
plugins-tab-installed = Installati
plugins-tab-find = Esplora
plugins-tab-updates = Aggiornamenti
plugins-none-match = Nessun plugin corrispondente.
plugins-none-to-update = Non ci sono plugin da aggiornare.
plugins-none-installed = Ancora nessun plugin installato.
plugins-no-catalog = Il catalogo GashoPlugins non è disponibile.
plugins-catalog-loading = Caricamento del catalogo…
plugins-catalog-empty = GashoPlugins non contiene plugin.
plugins-catalog-not-loaded = Il catalogo non è stato ancora caricato.
plugins-on-server = I plugin installati sul server Gasho.
plugins-catalog-failed = Impossibile caricare il catalogo: { $why }

## Updating them all

plugins-update-all = Aggiorna tutti ({ $count })
plugins-updating-all = Aggiornamento in corso ({ $index }/{ $total }): { $name }
plugins-update-all-ask = Aggiornare { $count } plugin?
plugins-update-all-how = Le nuove versioni vengono scaricate da GashoPlugins e installate una alla volta. Ognuna entra subito in funzione, nelle schermate aperte e in gasho-daemon.
plugins-update-all-failed-one = Se un plugin non si può aggiornare, resta com’è e si passa al successivo.
plugins-update-all-leaving = Se esci da questa schermata, l’aggiornamento in corso viene completato, ma quelli successivi non vengono eseguiti.
plugins-confirm-update = Aggiorna

## A card and its button

plugins-actions = { $count ->
    [one] { $count } azione
   *[other] { $count } azioni
}
plugins-asks = Cosa chiede di fare a Gasho
plugins-runs = Comandi che esegue
plugins-install = Installa
plugins-installing = Installazione…
plugins-installed = Installato
plugins-is-installed = Installato
plugins-update = Aggiorna
plugins-updating = Aggiornamento…
plugins-updated = Aggiornato

## What a plugin may do, one to a line

plugins-may-input = Inviare messaggi alle sessioni
plugins-may-launch = Avviare sessioni
plugins-may-remove-session = Eliminare sessioni
plugins-may-remove-worktree = Eliminare worktree
plugins-may-notification = Ricevere le notifiche delle sessioni
plugins-may-terminal = Aprire terminali
plugins-may-process = Eseguire comandi
plugins-may-github-read = Leggere da GitHub
plugins-may-github-write = Scrivere su GitHub
plugins-may-files-read = Leggere i file dei repository
plugins-may-session-read = Leggere le conversazioni delle sessioni
plugins-may-session-ask = Fare domande a una copia di una sessione
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = Autorizzazioni: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Non è in esecuzione su un server di lavoro.
plugins-old-daemon = gasho-daemon è obsoleto su un server di lavoro.
plugins-old-daemons = gasho-daemon è troppo vecchio su { $servers }, quindi lì questa versione del plugin non funzionerà. Aggiorna prima gasho-daemon.
plugins-old-daemons-of-all = gasho-daemon è troppo vecchio su { $servers }, quindi lì le nuove versioni di questi plugin non funzioneranno: { $plugins }. Aggiorna prima gasho-daemon.
plugins-not-in-catalog = Non è nel catalogo GashoPlugins.
plugins-absorbed = Ora fa parte di Gasho. Rimuovi il plugin.
plugins-two-themes = Sono attivi due o più temi; quello in uso è { $theme }. Disattiva quelli che non usi.
plugins-version-needs-api = { $version } richiede l’API { $api }.
plugins-needs-api = Non utilizzabile in questo Gasho (richiede l’API { $api }).
plugins-disabled = È disattivato.
plugins-in-development = In sviluppo (collegato da una cartella)
plugins-web-part = Ciò che aggiunge alle schermate non funziona nell’app desktop (usa Gasho nel browser).
plugins-component-views = Ciò che aggiunge alle schermate non funziona in questo Gasho (funziona in Gasho Canary).

## Its detail

plugins-asks-nothing = Non agisce su sessioni o worktree
plugins-where = Dove è in esecuzione
plugins-where-everywhere = Nell’app e su ogni server di lavoro
plugins-where-app = Solo nell’app
plugins-where-hub = Nell’app e sul server Gasho
plugins-where-hub-and-everywhere = Nell’app, sul server Gasho e su ogni server di lavoro
plugins-where-unknown = Può essere in esecuzione anche fuori dall’app
plugins-open-settings = Apri le impostazioni di questo plugin
plugins-enabled-at-once = Viene attivato subito dopo l’installazione.
plugins-detail-installing = Installazione in corso…
plugins-detail-updating = Aggiornamento in corso…
plugins-detail-changing = Modifica in corso…
plugins-update-to = Aggiorna a v{ $version }
plugins-enable = Attiva
plugins-disable = Disattiva
plugins-remove = Rimuovi
plugins-remove-link = Rimuovi (elimina il collegamento)
plugins-disabled-everywhere = È disattivato, quindi non è in esecuzione su nessun server di lavoro.
plugins-no-working-servers = Ancora nessun server di lavoro registrato.

## How its part on a working server stands

plugins-state-running = In esecuzione
plugins-state-stopped = Avvio in corso
plugins-state-off = Disattivato
plugins-state-old = gasho-daemon è obsoleto
plugins-state-failed = Errore

## Before it is installed

plugins-install-ask = Installare { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Viene attivato subito dopo l’installazione. I plugin funzionano con le stesse autorizzazioni delle schermate di Gasho.
plugins-install-servers = La parte destinata ai server di lavoro viene eseguita su tutti, compresi quelli che registrerai in seguito.

## Removing it, with 元に戻す

plugins-removed = { $name } rimosso
plugins-restored = { $name } ripristinato

## Its settings

plugins-setting-shared = In comune tra tutti i dispositivi
plugins-not-a-number = Inserisci un numero.

## Errors

plugins-not-installed-now = Installazione non riuscita.
plugins-not-updated = Aggiornamento non riuscito.
plugins-not-updated-to = Aggiornamento a { $version } non riuscito.
plugins-not-removed = Rimozione non riuscita.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = Il plugin non è installato.
plugins-is-disabled = Il plugin è disattivato.
plugins-api-unsupported = Questa versione dell’API dei plugin non è supportata.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Questo plugin non ha un componente che viene eseguito nell’app (app).
plugins-part-newer-api = Questo Gasho può eseguire la parte app dei plugin fino all’API { $api } (questo plugin richiede l’API { $wanted }).
plugins-part-disabled = { $name } è disattivato.
plugins-part-unavailable = Su questo computer non si può eseguire la parte app dei plugin.
plugins-part-not-here = In questa schermata non si può eseguire la parte app dei plugin.
plugins-part-no-wasmtime = Impossibile preparare wasmtime: { $error }
plugins-part-no-thread = Impossibile avviare il thread del plugin: { $error }
plugins-part-no-runtime = Impossibile predisporre l’ambiente di esecuzione del plugin: { $error }
plugins-part-stopped = Il plugin si è arrestato.
plugins-part-panicked = Il plugin è stato arrestato perché Gasho ha avuto un problema durante l’esecuzione.
plugins-part-failed = Si è verificato un errore. Per i dettagli, consulta il log di Gasho.
plugins-component-wrong-shape = Il componente non ha la forma prevista: { $error }
plugins-component-too-large = Il componente è troppo grande ({ $size } B).
plugins-component-unread = Impossibile leggere il componente: { $error }
plugins-call-no-answer = Il server Gasho non ha risposto.
plugins-call-not-sent = Invio al server Gasho non riuscito.
plugins-call-bad-json = Il valore non è un JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Questa vista non esiste più. Riaprila.
plugins-view-unknown-part = Questa versione di Gasho non può mostrare questo elemento
plugins-view-bad-tree = L’albero della vista non ha la forma prevista.
plugins-view-no-part = La parte del plugin che mostra questa schermata non è in esecuzione.
plugins-view-starting = Avvio in corso…
plugins-view-old-daemon = La versione di gasho-daemon su questo server di lavoro è troppo vecchia per eseguire questo plugin. Aggiorna gasho-daemon.
plugins-view-part-failed = Impossibile eseguire il plugin.
plugins-view-server-missing = Impossibile trovare il server di lavoro di questa schermata.
plugins-view-server-offline = Impossibile mostrare questa schermata: nessuna connessione a { $server }.
plugins-view-unusable = Impossibile mostrare questa schermata: { $plugin } non si può usare su { $server } ({ $why }).
plugins-view-why-old = la versione in esecuzione non può mostrarla
plugins-view-why-not-there = non è installato
plugins-view-too-many = Ci sono troppe schermate di plugin aperte. Chiudi le altre.
plugins-view-timed-out = L’operazione richiedeva troppo tempo, quindi è stata interrotta.
plugins-view-offline = Il server di lavoro è offline. Quando tornerà connesso, potrai riprendere da dove avevi interrotto.
plugins-view-still-loading = La schermata è in caricamento. Attendi un momento, poi riprova.
plugins-view-not-sent-why = Invio non riuscito. { $why }
plugins-view-hub-lost-unsent = Invio non riuscito: la connessione al server Gasho si è interrotta.
plugins-view-server-lost = La connessione al server di lavoro si è interrotta, quindi il risultato è sconosciuto.
plugins-view-server-lost-unsent = Invio non riuscito: la connessione al server di lavoro si è interrotta.
plugins-view-part-lost = Il plugin si è arrestato, quindi il risultato è sconosciuto.
plugins-view-part-lost-unsent = Invio non riuscito: il plugin si è arrestato.
plugins-view-no-terminal = Il terminale di questa sessione non è aperto.
plugins-number-between = Inserisci un numero da { $min } a { $max }.
plugins-number-at-least = Inserisci un numero uguale o superiore a { $min }.
plugins-number-at-most = Inserisci un numero uguale o inferiore a { $max }.
plugins-view-board-keys = Sposta con i tasti freccia e rilascia con Enter. Esc annulla lo spostamento.
plugins-view-menu = Menu
plugins-view-details = Dettagli
plugins-view-pick = Scegli
plugins-view-choose = Scegli un’opzione
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = Rimuovi { $name }
plugins-view-lines-before = { $count ->
    [one] Mostra { $count } riga precedente
   *[other] Mostra { $count } righe precedenti
}
plugins-view-lines-after = { $count ->
    [one] Mostra { $count } altra riga
   *[other] Mostra altre { $count } righe
}
plugins-view-bad-image = Formato non leggibile
plugins-view-filter = Filtra
plugins-view-create = Crea “{ $name }”
plugins-view-picker-loading = Caricamento…
plugins-view-picker-none = Nessun risultato.
plugins-view-picker-more = Ci sono altri risultati. Continua a digitare il nome.
plugins-view-picker-apply = Applica
plugins-view-unknown-server = Server di lavoro sconosciuto: { $server }.
plugins-view-no-session = Impossibile trovare questa sessione ({ $id }). È terminata, oppure gasho-daemon sul suo server di lavoro non è connesso.
plugins-view-no-worktree = Impossibile trovare questo worktree ({ $path }).
plugins-view-one-talk = Una schermata può mostrare una sola conversazione.
plugins-view-not-managed = Questa sessione non viene mostrata perché non è stata avviata da Gasho.
plugins-view-may-not-send = { $plugin } non è autorizzato a inviare messaggi alle sessioni (permissions in gasho-plugin.json).
plugins-view-talk-unread = Impossibile leggere la conversazione: { $why }
plugins-view-talk-waits = In attesa di te. Rispondi nella schermata della sessione.
plugins-view-talk-works = Al lavoro…
plugins-no-page = Questa pagina non esiste.
plugins-no-panel = Questo pannello non esiste.
plugins-no-settings = Non c’è una schermata delle impostazioni.
plugins-no-tile = Questo riquadro non esiste.
plugins-no-view = Questa schermata non esiste.
plugins-not-on-server = Questo plugin non è installato sul server Gasho.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = Impossibile spostare “{ $session }” ({ $why }).
