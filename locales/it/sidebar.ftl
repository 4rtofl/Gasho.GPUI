# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Home
sidebar-devices = Dispositivi
sidebar-devices-update = Aggiorna
sidebar-plugins = Plugin
sidebar-automations = Automazioni
sidebar-more = Altri strumenti
sidebar-more-plugin = Plugin { $name }
sidebar-more-settings = Personalizza la barra laterale
sidebar-settings = Impostazioni
sidebar-accounts = Account
sidebar-accounts-login = Accedi
sidebar-mark-updates = { $count ->
    [one] { $count } aggiornamento disponibile
   *[other] { $count } aggiornamenti disponibili
}
sidebar-mark-notices = { $count ->
    [one] { $count } notifica
   *[other] { $count } notifiche
}
sidebar-mark-update = Aggiornamento disponibile
sidebar-reconnecting = Riconnessione in corso…

## The Reactions

sidebar-reactions-none = Ancora nessuna Reaction
sidebar-reactions-unfold = Espandi
sidebar-reactions-fold = Comprimi
sidebar-reactions-by-run = Ultime eseguite
sidebar-reactions-not-run = Mai eseguita

## The list of worktrees

sidebar-worktrees = Worktree
sidebar-worktrees-of = Worktree · { $repos }
sidebar-clone = Clona un repository
sidebar-order-reset = Ripristina ordine per ultimo utilizzo
sidebar-list-not-started = Non è ancora in esecuzione
sidebar-list-not-shown = Vengono mostrati i worktree perché l’elenco di { $plugin } non è disponibile (il motivo è nella schermata del plugin).
sidebar-list-trouble = Elenco delle sessioni nella barra laterale: { $why }
sidebar-worktree-deleting = Eliminazione
sidebar-worktree-waiting = In attesa
sidebar-worktree-unfold = Espandi
sidebar-worktree-fold = Comprimi
sidebar-worktree-branch = Branch { $branch }
sidebar-worktree-folder = Cartella { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Filtra per repository
sidebar-filter-grouping = Raggruppa per
sidebar-filter-flat = Nessun raggruppamento
sidebar-filter-by-repo = Repository
sidebar-filter-by-status = Al lavoro o inattivi
sidebar-filter-by-hand = Stati personalizzati
sidebar-filter-view = Visualizzazione
sidebar-filter-nest = Annida i worktree
sidebar-filter-manage = Aggiungi o rimuovi repository…
sidebar-filter-button = Filtra e raggruppa
sidebar-filter-button-on = Filtra e raggruppa ({ $states })
sidebar-filter-on-repos = filtro: { $repos }
sidebar-filter-on-grouping = raggruppamento: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = In attesa di te
sidebar-group-waiting-tip = Worktree con una sessione che attende una tua autorizzazione, la risposta a una domanda o l’approvazione di un piano
sidebar-group-busy = Al lavoro
sidebar-group-busy-tip = Worktree con una sessione in cui Claude è al lavoro
sidebar-group-idle = Inattivi
sidebar-group-idle-tip = Worktree in cui Claude è pronto per il tuo prossimo prompt
sidebar-group-offline-tip = Worktree con sessioni su un server di lavoro non connesso
sidebar-group-none = Senza sessioni
sidebar-group-none-tip = Worktree senza sessioni (quelli le cui sessioni sono terminate e quelli dei repository aggiunti, anche su un server di lavoro non connesso)
sidebar-group-other = Altro
sidebar-group-outside = Fuori dai repository
sidebar-group-outside-tip = { $machine } · Cartelle fuori dai repository
sidebar-group-folder-unknown = Cartella sconosciuta
sidebar-group-waiting-count = { $count } in attesa

## Starting a session from a heading

sidebar-launch-in = Avvia una nuova sessione in { $group }
sidebar-launch-with-agent = Avvia scegliendo l’agente
sidebar-launch-with-account = Avvia scegliendo agente e account
sidebar-launch-failed = Impossibile avviare la sessione.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Ripresa in corso
sidebar-state-waiting = In attesa
sidebar-state-failed = Errore
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = Altre sessioni: { $count }

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Inserisci un nome.
sidebar-name-too-long = I nomi possono avere al massimo { $count } caratteri.
sidebar-name-control = I nomi non possono contenere ritorni a capo o caratteri di controllo.
sidebar-delete-outside = Le cartelle fuori da un repository Git non si possono eliminare da Gasho.
sidebar-delete-main = Il worktree principale di un repository (la cartella stessa del repository) non si può eliminare.
sidebar-delete-outdated = La versione di gasho-daemon su { $machine } è troppo vecchia per eliminare i worktree. Aggiorna gasho-daemon.
sidebar-remove-outdated = La versione di gasho-daemon su { $machine } è troppo vecchia per rimuovere i repository. Aggiorna gasho-daemon.
sidebar-remove-not-added = Questo repository non è stato aggiunto su { $machine }.
