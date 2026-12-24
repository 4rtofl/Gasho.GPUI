# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Avvia una nuova sessione
clone-launch-note = Avvia una sessione su un server di lavoro. Puoi scriverle da Gasho.
clone-launch-note-claude = Avvia { $command } su un server di lavoro. Puoi scrivere alla sessione da Gasho e usarla anche dall’app ufficiale.
clone-launch-no-server = Nessun server di lavoro può avviare una sessione. Ne serve uno connesso e in grado di aprire terminali per le sessioni (vedi la riga sui terminali in gasho-daemon doctor).
clone-launch-server = Server di lavoro
clone-launch-name = Nome (opzionale)
clone-launch-name-claude = Nome nell’app ufficiale (opzionale)
clone-launch-name-by-codex = Se vuoto, lo sceglie Codex
clone-launch-name-by-message = Se vuoto, dal primo messaggio
clone-launch-name-example = Es.: ricerca su Bobert
clone-launch-agent = Agente
clone-launch-account-default = { $name } (predefinito)
clone-launch-other-folder = Inserisci un’altra cartella…
clone-launch-folder-example = /home/rg/repos/… (percorso assoluto)
clone-launch-folders-note = L’elenco contiene le cartelle che Claude Code considera attendibili e quelle che le contengono. Se una cartella non è ancora attendibile per Claude Code, prima di avviarvi la sessione ti viene chiesto se considerarla tale.
clone-launch-folders-note-old = L’elenco contiene le cartelle che Claude Code considera già attendibili. Per usarne un’altra, avviaci una volta claude da un terminale e considerala attendibile.
clone-launch-start = Avvia
clone-launch-starting = Avvio in corso… (fino a 30 secondi)
clone-launch-started = La sessione è stata avviata.
clone-launch-open = Apri sessione

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Per creare cartelle e clonare repository, aggiorna gasho-daemon su { $server } alla versione 0.10.0 o successiva.
clone-launch-new-folder = Nuova cartella
clone-launch-from-github = Clona da GitHub
clone-launch-new-folder-name = Nome della cartella da creare in quella selezionata
clone-launch-make = Crea
clone-launch-making = Creazione in corso…
clone-launch-made = Cartella creata e selezionata
clone-launch-not-made = Impossibile creare la cartella.
clone-launch-repo = Repository (owner/name o un URL di GitHub)
clone-launch-repo-example = Es.: owner/repo
clone-launch-clone-name = Nome della cartella (opzionale; se vuoto, il nome del repository)
clone-launch-clone-name-empty = Inserisci un nome per la cartella in cui clonare.
clone-launch-clone-note = Esegue { $command } con la GitHub CLI su { $server }. gh deve aver effettuato l’accesso. I repository grandi richiedono qualche minuto.
clone-launch-clone = Clona
clone-launch-cloning = Clonazione in corso…
clone-launch-cloned = { $repo } clonato
clone-launch-pick-made = Usa questa cartella

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code non considera ancora attendibile questa cartella
clone-trust-note = Se la consideri attendibile, Claude Code potrà leggere e scrivere i file di questa cartella ed eseguire comandi. Verranno usate anche le impostazioni della cartella (come le autorizzazioni e gli hook in .claude/settings.json). Considera attendibile solo ciò che hai creato tu e i repository che conosci bene. Claude Code ricorderà la tua scelta e non te lo chiederà più.
clone-trust-warnings = Avvisi di Claude Code
clone-trust-mcp = Se il file .mcp.json della cartella contiene server MCP, Gasho non li attiva (la sessione si avvia con i server disattivati).
clone-trust-start = Considera attendibile e avvia

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Inserisci un nome per la cartella.
clone-folder-name-spaces = Il nome della cartella non può iniziare o finire con uno spazio.
clone-folder-name-reserved = Questo nome non si può usare.
clone-folder-name-slash = Il nome di una cartella non può contenere /.
clone-folder-name-control = Il nome di una cartella non può contenere ritorni a capo o caratteri di controllo.
clone-folder-name-dash = Il nome non può iniziare con “-”.
clone-folder-name-long = Il nome della cartella è troppo lungo.
clone-repo-empty = Inserisci un repository da clonare.
clone-repo-long = Il nome o l’URL del repository è troppo lungo.
clone-repo-form = Inserisci il repository come “owner/name” o con il suo URL di GitHub.
clone-parent-empty = Inserisci una cartella in cui clonare.
clone-parent-not-absolute = Inserisci il percorso assoluto della cartella in cui clonare.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Repository da clonare (owner/name o URL)
clone-search-place = Cerca o scrivi un percorso che inizia con /
clone-search-name = Nome della cartella
clone-step-repo = Repository
clone-step-place = Posizione
clone-step-name = Nome
clone-step-clone = Clona
clone-status-cloning = Clonazione in corso
clone-status-registering = Aggiunta alla barra laterale in corso
clone-status-done = Completato
clone-status-not-registered = Aggiunta non riuscita

## Its list where no working server can clone

clone-no-server = Nessun server di lavoro può clonare
clone-no-server-note = Serve un server di lavoro connesso con gasho-daemon 0.10.0 o successivo.
clone-servers = Server di lavoro
clone-server-old = gasho-daemon è precedente alla versione 0.10.0

## Its list of the repositories

clone-repos-mine = I tuoi repository GitHub
clone-repos-loading = Caricamento
clone-repos-matching = Repository corrispondenti
clone-repos-no-match = Nessun repository corrispondente. Scrivi owner/name o un URL per clonarlo così com’è.
clone-repos-failed = Impossibile recuperare i tuoi repository
clone-repos-failed-hint = Scrivi owner/name o un URL per clonarlo così com’è.
clone-repo-typed = Clona esattamente ciò che hai scritto

## Its list of the folders to clone into

clone-place-typed = Cartella che hai scritto
clone-place-repos = Contiene { $count } repository che hai aggiunto
clone-place-holder = { $count ->
    [one] Contiene { $count } cartella attendibile
   *[other] Contiene { $count } cartelle attendibili
}
clone-place-trusted = Attendibile per Claude Code
clone-place-no-match = Nessuna cartella corrispondente. Scrivi un percorso che inizia con / per clonare in quella cartella.
clone-place-server-offline = Offline: al momento non può clonare
clone-place-server-old = Al momento non può clonare: gasho-daemon precedente alla 0.10.0

## Its folder's name

clone-name-at = Clona in
clone-name-does = Clona { $repo } su { $server }
clone-name-taken = Questa cartella esiste già. Usa un altro nome.
clone-name-server-offline = Al momento non si può clonare su { $server } perché è offline. Scegli un’altra posizione.
clone-name-server-old = Al momento non si può clonare su { $server } perché il suo gasho-daemon è precedente alla versione 0.10.0. Scegli un’altra posizione.

## The clone as it goes, and how it ended

clone-stage-register = Aggiunta alla barra laterale
clone-stage-wait = I repository grandi possono richiedere fino a 10 minuti. Non puoi chiudere questa finestra finché non è finito.
clone-done-start = Avvia una sessione qui
clone-failed = Clonazione non riuscita
clone-failed-unknown = Clonazione non riuscita.
clone-failed-again = Scegli un altro repository
clone-not-registered = Clonato, ma non aggiunto
clone-not-registered-unknown = Il motivo è sconosciuto.
clone-not-registered-again = Prova di nuovo ad aggiungerlo

## The clone whose end is not known: the connection was lost

clone-lost-cloning = La clonazione potrebbe non essere riuscita
clone-lost-cloning-hub = La connessione al server Gasho si è interrotta durante la clonazione, che potrebbe essere ancora in corso sul server di lavoro.
clone-lost-cloning-server = Il server di lavoro ha perso la connessione al server Gasho durante la clonazione, che potrebbe essere ancora in corso.
clone-lost-cloning-hint = Questa cartella ci sarà quando la clonazione sarà finita. { $register }
clone-lost-cloning-server-hint = Questa cartella ci sarà quando la clonazione sarà finita. Attendi che il server di lavoro sia di nuovo connesso. { $register }
clone-lost-registering = Clonato, ma forse non aggiunto
clone-lost-registering-hub = La connessione al server Gasho si è interrotta durante l’aggiunta.
clone-lost-registering-server = Il server di lavoro ha perso la connessione al server Gasho durante l’aggiunta.
clone-lost-registering-hint = Non è nell’elenco della barra laterale? { $register }
clone-lost-registering-server-hint = Il server di lavoro è di nuovo connesso, ma non è ancora nell’elenco della barra laterale? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Cartella creata: { $path }
clone-left-folder-not-made = Impossibile creare la cartella: { $why }
clone-left-cloned = Repository clonato: { $path }
clone-left-not-cloned = Clonazione non riuscita: { $why }
clone-left-needs-trust = Claude Code chiede se consideri attendibile la cartella. Avvia di nuovo la sessione per rispondere.

## The panel that adds a repository, beside the worktrees' title

clone-add = Aggiungi repository
clone-add-search = Cerca o scrivi un percorso che inizia con /
clone-add-from-github = Clona da GitHub…
clone-add-offered = Repository da aggiungere
clone-add-typed = Cartella che hai scritto
clone-add-unreadable = Repository che non si possono leggere
clone-add-unregister = Rimuovi
clone-add-done = Aggiunto
clone-add-start = Avvia sessione
clone-add-registered = Già aggiunto
clone-add-failed = Aggiunta non riuscita.
clone-add-refused = Aggiunta di { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = Non ci sono server di lavoro.
clone-add-none-connected = Nessun server di lavoro è connesso.
clone-add-server-offline = { $server } è offline. Potrai aggiungere repository quando sarà connesso.
clone-add-server-old = La versione di gasho-daemon su { $server } è troppo vecchia per aggiungere repository. Aggiorna gasho-daemon.
clone-add-offers-old = La versione di gasho-daemon su { $server } è troppo vecchia per suggerire repository. Aggiorna gasho-daemon per vedere i suggerimenti.
clone-add-no-match =
    Nessun repository corrispondente.
    Scrivi un percorso che inizia con / per aggiungere una cartella non in elenco.
clone-add-none-trusted =
    Non ci sono repository Git nelle cartelle che Claude Code considera attendibili.
    Scrivi un percorso che inizia con / per aggiungere un’altra cartella.
clone-add-all-registered =
    Tutti i repository trovati sono già stati aggiunti.
    Scrivi un percorso che inizia con / per aggiungere un’altra cartella.

## The sidebar's list while it is empty

clone-add-none-yet = Ancora nessun repository.
clone-add-none-shown = Nessun repository da mostrare.
