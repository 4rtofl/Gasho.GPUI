# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-lost = La connessione si è interrotta, quindi il risultato è sconosciuto. Se l’invio non è andato a buon fine, riprova.
dialogs-daemon-too-old = Per usarlo, aggiorna gasho-daemon su { $name } alla versione 0.9.0 o successiva.
dialogs-working-server = Server di lavoro
dialogs-sessions = { $count ->
    [one] { $count } sessione
   *[other] { $count } sessioni
}
dialogs-rename-run = Rinomina
dialogs-renaming = Modifica del nome in corso…
dialogs-not-renamed = Impossibile cambiare il nome
dialogs-not-deleted = Eliminazione non riuscita
dialogs-not-removed = “{ $name }”: { $error }
dialogs-session-gone = Impossibile trovare la sessione

## Registering repositories

dialogs-repos-title = Aggiungi o rimuovi repository
dialogs-repos-note = I worktree dei repository che aggiungi compaiono nella barra laterale anche senza una conversazione in Gasho. Ogni server di lavoro ha i propri repository.
dialogs-repos-no-server = Non ci sono server di lavoro.
dialogs-repos-old = La versione di gasho-daemon su questo server di lavoro è troppo vecchia per aggiungere repository. Aggiorna gasho-daemon.
dialogs-repos-offline = I repository che hai aggiunto compariranno qui quando il server sarà connesso.
dialogs-repos-none = Nessun repository aggiunto.
dialogs-repos-worktrees = { $count } worktree
dialogs-repos-unregister = Rimuovi
dialogs-repos-unregistering = Rimozione in corso…
dialogs-repos-not-unregistered = Rimozione non riuscita.
dialogs-repos-offered = Repository da aggiungere
dialogs-repos-search = Filtra per nome o percorso del repository
dialogs-repos-no-match = Nessun repository corrispondente.
dialogs-repos-offers-old = La versione di gasho-daemon su questo server di lavoro è troppo vecchia per suggerire repository. Aggiorna gasho-daemon per vedere i suggerimenti.
dialogs-repos-none-trusted = Non ci sono repository Git nelle cartelle che Claude Code considera attendibili.
dialogs-repos-all-registered = Tutti i repository nelle cartelle che Claude Code considera attendibili sono già stati aggiunti.
dialogs-repos-other-folder = Aggiungi una cartella non in elenco (se è un worktree o una cartella di worktree, viene aggiunto il loro repository)
dialogs-repos-register = Aggiungi
dialogs-repos-not-absolute = Inserisci il percorso assoluto della cartella.
dialogs-repos-registered = Aggiunto: { $path }
dialogs-repos-not-registered = Aggiunta non riuscita.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Rimuovere questo repository?
dialogs-repo-unregister-does = Rimuove { $name } dai repository aggiunti su { $server }. Le cartelle e i file non vengono eliminati.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree con sessioni ({ $sessions }) resterà nell’elenco.
   *[other] { $count } worktree con sessioni ({ $sessions }) resteranno nell’elenco.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree senza sessioni scomparirà dall’elenco.
   *[other] { $count } worktree senza sessioni scompariranno dall’elenco.
}
dialogs-repo-unregister-run = Rimuovi
dialogs-repo-unregister-running = Rimozione in corso…
dialogs-repo-unregister-failed = Impossibile rimuovere il repository.

## Naming a worktree, and several at once

dialogs-worktree-name-note = La barra laterale mostra questo nome al posto del branch, su tutti i dispositivi. Cancella il nome per tornare al branch.
dialogs-worktree-name-clear = Cancella nome
dialogs-worktree-names-title = Rinomina { $count } worktree
dialogs-worktree-names-note = Sostituisce il testo cercato ovunque compaia nei nomi attuali (o nel branch, se non c’è un nome).
dialogs-worktree-names-search = Cerca
dialogs-worktree-names-replace = Sostituisci con
dialogs-worktree-names-cleared = { $branch } (nome cancellato)
dialogs-worktree-names-unchanged = Nessuna modifica
dialogs-worktree-names-run = Rinomina { $count }

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Eliminare questo worktree?
dialogs-worktree-remove-does = Elimina i file su disco (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Termina { $count } sessione all’interno ed elimina i file su disco (git worktree remove).
   *[other] Termina { $count } sessioni all’interno ed elimina i file su disco (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Chiude Claude Code in { $count } sessione ed elimina i file su disco (git worktree remove).
   *[other] Chiude Claude Code in { $count } sessioni ed elimina i file su disco (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }Le sessioni ancora al lavoro si interrompono a metà.
dialogs-worktree-remove-kept = Le conversazioni restano su { $server }.
dialogs-worktree-remove-branch = Elimina anche il branch locale { $branch }
dialogs-worktree-remove-forced = Scarta le modifiche ed elimina
dialogs-worktree-no-branch = (nessuno)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } modifica senza commit
   *[other] { $count } modifiche senza commit
}
dialogs-changes-unpushed = { $count } commit senza push
dialogs-worktree-kept = Il worktree non è stato eliminato perché contiene { $changes }. Se lo elimini, andrà tutto perso.
dialogs-worktree-removing = Eliminazione in corso.
dialogs-worktree-server-gone = Il suo server di lavoro non è più nell’elenco.
dialogs-worktree-remove-not-sent = La connessione si è interrotta prima dell’invio della richiesta di eliminazione.
dialogs-bulk-remove-title = Eliminare { $count } worktree?
dialogs-bulk-remove-kept = Le conversazioni restano sui rispettivi server di lavoro.
dialogs-bulk-remove-left-out = Worktree che non verranno eliminati
dialogs-bulk-remove-branches = Elimina anche i loro branch locali
dialogs-bulk-remove-has = Contiene { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree non è stato eliminato perché contiene modifiche senza commit o commit senza push. Se lo elimini, queste modifiche andranno perse.
   *[other] { $count } worktree non sono stati eliminati perché contengono modifiche senza commit o commit senza push. Se li elimini, queste modifiche andranno perse.
}
dialogs-bulk-remove-done = Eliminato
dialogs-bulk-remove-run = Elimina { $count } worktree
dialogs-bulk-remove-running = Eliminazione in corso… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Spostare in Gasho le conversazioni di questo worktree?
dialogs-end-outside-note = Chiude Claude Code in queste conversazioni, aperte fuori da Gasho (in Orca o in un terminale).
dialogs-end-outside-working = Chiude Claude Code in queste conversazioni, aperte fuori da Gasho (in Orca o in un terminale). Quelle ancora al lavoro si interrompono a metà.
dialogs-end-outside-kept = Le conversazioni restano su { $server }. Puoi riaprire in Gasho quelle che vuoi continuare, dalle conversazioni passate a sinistra delle schede.
dialogs-end-outside-run = Chiudi Claude Code
dialogs-end-outside-running = Chiusura in corso…
dialogs-end-outside-failed = Impossibile chiudere Claude Code
dialogs-end-outside-changed = Le conversazioni, o il loro stato, sono cambiate. Verifica l’elenco, poi premi di nuovo “Chiudi Claude Code”.
dialogs-end-outside-none-left = Fuori da Gasho non ci sono più sessioni da terminare.
dialogs-end-outside-no-server = Impossibile trovare il server di lavoro.
dialogs-end-outside-offline = Il server di lavoro è offline.
dialogs-end-outside-old = Questo server di lavoro non può terminare le sessioni fuori da Gasho.

## Forking a session

dialogs-fork-title = Fork
dialogs-fork-note = Avvia nella stessa cartella una nuova sessione con la conversazione fino a questo punto. Puoi continuare a usare la sessione originale.
dialogs-fork-name = Nome della nuova sessione (mostrato anche nell’app ufficiale)
dialogs-fork-name-codex = Nome della nuova sessione (mostrato anche in Codex)
dialogs-fork-name-of = { $name } (fork)
dialogs-fork-name-empty = Inserisci un nome.
dialogs-fork-name-long = Il nome può avere al massimo 60 caratteri.
dialogs-fork-name-control = Il nome non può contenere ritorni a capo o caratteri di controllo.
dialogs-fork-account-own = { $name } (lo stesso della sessione originale)
dialogs-fork-run = Crea fork
dialogs-fork-running = Avvio in corso…
dialogs-fork-failed = Impossibile creare un fork della sessione.
dialogs-fork-opened = Il fork è aperto.

## Renaming a session

dialogs-session-rename-claude = Cambia il nome in Gasho e nell’app ufficiale. Claude Code viene informato con /rename (se è al lavoro, quando ha finito).
dialogs-session-rename-codex = Cambia il nome in Gasho e in Codex.
dialogs-session-rename-antigravity = Cambia il nome in Gasho. Il titolo della conversazione in Antigravity resta com’è.
dialogs-session-rename-qwen = Cambia il nome in Gasho. Il titolo della conversazione in Qwen Code resta com’è.
dialogs-session-renamed = Il nome è stato cambiato.
dialogs-session-not-renamed = Impossibile cambiare il nome.

## Deleting a session

dialogs-session-remove-title = Eliminare questa sessione?
dialogs-session-remove-does = Rimuove “{ $name }” dall’elenco di Gasho.
dialogs-session-remove-does-claude = Chiude Claude Code in “{ $name }” e rimuove la sessione dall’elenco di Gasho.
dialogs-session-remove-stops = { " " }Il lavoro si interrompe a metà.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } messaggio in attesa non verrà inviato.
   *[other] { " " }{ $count } messaggi in attesa non verranno inviati.
}
dialogs-session-remove-kept = La conversazione resta su { $server }. Puoi riaprirla dalle conversazioni passate a sinistra delle schede.
dialogs-session-remove-kept-terminal = La conversazione resta su { $server }. Puoi riaprirla con { $command } in un terminale.
dialogs-session-remove-kept-codex = La conversazione resta in Codex. Puoi aprirla con codex resume su { $server }.
dialogs-session-remove-kept-agent = La conversazione resta in { $agent } su { $server }. Puoi riaprirla dalle conversazioni passate a sinistra delle schede (senza le immagini che hai inviato).

## The menus a right click opens

dialogs-menu-rename = Rinomina…
dialogs-menu-delete = Elimina…
dialogs-menu-unregister = Rimuovi…
dialogs-menu-unregister-named = Rimuovi { $name }…
dialogs-menu-worktrees = { $count ->
    [one] { $count } worktree selezionato
   *[other] { $count } worktree selezionati
}
dialogs-menu-worktrees-kept = Nessuno dei worktree selezionati si può eliminare.
dialogs-menu-fork = Crea fork…
dialogs-menu-pin = Blocca scheda
dialogs-menu-unpin = Sblocca scheda
dialogs-menu-account-add = Aggiungi a { $server }
dialogs-menu-account-add-old = Per usarlo, aggiorna gasho-daemon
dialogs-menu-account-default = Rendi predefinito per { $provider }
dialogs-menu-account-cvp = CVP attivo
dialogs-menu-account-remove = Rimuovi…
dialogs-menu-account-logout = Esci…
