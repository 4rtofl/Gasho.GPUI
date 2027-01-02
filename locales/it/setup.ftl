# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = Inizia
setup-method = Metodo di configurazione
setup-method-note = Puoi eseguire la configurazione dei server in qualsiasi momento.
setup-quick = Configurazione rapida
setup-quick-note-mac = Configura Gasho su questo Mac.
setup-quick-note-pc = Configura Gasho su questo PC.
setup-servers = Configurazione dei server
setup-servers-note = Si connette ai tuoi server via SSH e vi configura Gasho.
setup-have-server = Hai già un server Gasho?
setup-daemon-stopped = Daemon non è in esecuzione
setup-daemon-not-ready = Impossibile preparare Daemon.
setup-back = Torna alla configurazione

## The machines

setup-step-machines = Macchine
setup-step-software = Altro software
setup-machines-title = Macchine su cui eseguire gli agenti
setup-machines-note = Aggiungi via SSH le macchine su cui lavoreranno i tuoi agenti.
setup-machines-none = Non è stata trovata nessuna macchina a cui hai già effettuato una connessione.
setup-machine-add = Aggiungi una macchina
setup-os-unknown = OS sconosciuto
setup-connecting = Connessione in corso
setup-ssh-unreachable = Impossibile connettersi a { $host }. Verifica l’indirizzo e che il server SSH sia in esecuzione.
setup-next = Avanti

## Adding a machine

setup-add-title = Aggiungi una macchina
setup-add-name = Nome visualizzato
setup-add-host = Nome host
setup-add-more = Impostazioni avanzate
setup-add-port = Porta (opzionale)
setup-add = Aggiungi
setup-add-required = Inserisci un nome visualizzato e un nome host.
setup-port-invalid = Inserisci un numero di porta da 1 a 65535.
setup-add-already = { $host } è già nell’elenco.

## Editing how a machine is connected to

setup-edit = Modifica connessione
setup-edit-user = Nome utente
setup-edit-address = Indirizzo della macchina
setup-edit-port = Porta
setup-edit-rejoins = Dopo il salvataggio, la connessione viene ristabilita con i nuovi dati.
setup-edit-required = Inserisci un nome utente e l’indirizzo della macchina.
setup-edit-listed = { $host } è già nell’elenco.

## Connecting to a machine

setup-connect-title = Connetti alla macchina
setup-ssh-going = Connessione via SSH in corso…
setup-trust = È la prima volta che ti connetti a questa macchina. Verifica la sua impronta digitale. Continuare la connessione?
setup-trust-yes = Sì
setup-trust-no = No
setup-checking = Verifica in corso
setup-print-write = Inserisci l’impronta digitale
setup-print-label = Impronta digitale rilevata sulla macchina
setup-print-match = Confronta e connetti
setup-print-required = Inserisci l’impronta digitale.
setup-print-differs = Le impronte digitali non corrispondono.
setup-password = Password
setup-connect = Connetti
setup-password-required = Inserisci la password.
setup-password-wrong = La password è errata. Inseriscila di nuovo.
setup-refused = Impossibile connettersi con una chiave SSH e la macchina non consente l’uso di password.
setup-refused-mac = Registra la chiave pubblica di questo Mac sulla macchina, poi riprova a connetterti.
setup-refused-pc = Registra la chiave pubblica di questo PC sulla macchina, poi riprova a connetterti.

## What is to be installed, before it is

setup-confirm-title = Conferma l’installazione
setup-confirm-daemon = Macchine su cui installare Daemon
setup-confirm-daemon-note = Daemon è un’app che resta in esecuzione per permettere a Gasho di controllare gli agenti.
setup-confirm-windows = Daemon non può essere installato via SSH sulle macchine Windows.
setup-relay = Server relay
setup-relay-note = Gasho ha bisogno di un server relay che riunisca i Daemon.
setup-relay-windows = Su una macchina Windows il server relay va installato manualmente. Apri questo file sulla macchina scelta. Perché le altre macchine possano connettersi, consenti la porta TCP 7742 nel firewall di Windows di quella macchina.
setup-relay-windows-off = Il server relay non è in esecuzione su { $machine }. Apri il file scaricato su quella macchina, poi riprova.
setup-relay-best = Consigliata
setup-relay-find = Cerca macchine
setup-relay-none = Nessuna macchina trovata.
setup-install = Installa
setup-terminal-run = Esegui questo comando in un terminale su { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Installa altro software
setup-software-none = Serve almeno uno di questi agenti: Claude Code, Codex, Antigravity o Qwen Code.
setup-install-all = Installa su tutte
setup-login = Accedi
setup-git-set = Configura
setup-choose-machine = Scegli una macchina per { $product }
setup-do-install = Installa su { $machine }
setup-do-login = Accedi su { $machine }
setup-do-git = Configura su { $machine }
setup-waiting = In attesa
setup-installing = Installazione in corso
setup-failed = Errore
setup-logged-in = Accesso effettuato
setup-git-done = Configurato
setup-optional = Opzionale
setup-left = { $count ->
    [one] { $count } macchina rimanente
   *[other] { $count } macchine rimanenti
}
setup-installing-on = Installazione in corso su { $machines }
setup-core-installing = Installazione del server relay e di Daemon in corso
setup-not-installed = Installazione non riuscita su { $machine }: { $product }
setup-relay-unreachable = Impossibile connettersi a { $host }. Verifica l’indirizzo e che il server relay sia in esecuzione.
setup-relay-shut-out = Il server relay su { $host } non accetta connessioni da Tailscale. Aggiungi GASHO_ALLOW_NETS=lan,tailscale a ~/.config/gasho/hub.env su quella macchina, poi riavvia gasho-hub.
setup-relay-another = { $server } non è il server relay scelto. Verifica l’indirizzo.
setup-daemon-left = Impossibile revocare la registrazione di Daemon su { $machine }. Arresta lì Daemon da un terminale.
setup-open = Apri Gasho
setup-quick-title-mac = Gasho su questo Mac
setup-quick-title-pc = Gasho su questo PC
setup-quick-installing-mac = Installazione su questo Mac…
setup-quick-installing-pc = Installazione su questo PC…
setup-quick-agent = Installa un agente
setup-quick-failed = { $count ->
    [one] Installazione di { $count } elemento non riuscita
    [many] Installazione di { $count } di elementi non riuscita
   *[other] Installazione di { $count } elementi non riuscita
}

## The terms agreed to before a product is installed

setup-terms-title = Installa { $product }
setup-terms-note = Con l’installazione accetti questi termini.
setup-terms-on = Installa su: { $machines }
setup-terms-use = Termini di utilizzo
setup-terms-commercial = Termini commerciali
setup-terms-consumer = Termini per i consumatori
setup-terms-open = Apri “{ $terms }” ({ $maker })
setup-agree = Accetta e installa

## Logging in, and Git

setup-login-title = Accedi a { $product } su { $machine }
setup-quick-login = Accedi a { $product }
setup-login-next = Poi accederai su { $machines }.
setup-git-title = Configura Git
setup-git-note = Questo nome e questo indirizzo email vengono registrati nei tuoi commit.
setup-git-on = Macchine: { $machines }
setup-git-name = Nome
setup-git-email = Indirizzo email
setup-git-required = Inserisci un nome e un indirizzo email.
setup-git-email-invalid = Verifica il formato dell’indirizzo email.

## The server the person has already

setup-hub-title = Connetti a un server relay
setup-hub-address = Indirizzo del server relay
setup-hub-required = Inserisci l’indirizzo del server relay.
setup-hub-invalid = Verifica il formato dell’indirizzo.
