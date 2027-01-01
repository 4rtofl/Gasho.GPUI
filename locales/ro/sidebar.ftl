# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Acasă
sidebar-devices = Dispozitive
sidebar-devices-update = Actualizare
sidebar-plugins = Pluginuri
sidebar-automations = Automatizări
sidebar-more = Alte instrumente
sidebar-more-plugin = Pluginul { $name }
sidebar-more-settings = Personalizează bara laterală
sidebar-settings = Setări
sidebar-accounts = Conturi
sidebar-accounts-login = Autentificare
sidebar-mark-updates = { $count ->
    [one] { $count } actualizare disponibilă
    [few] { $count } actualizări disponibile
   *[other] { $count } de actualizări disponibile
}
sidebar-mark-notices = { $count ->
    [one] { $count } notificare
    [few] { $count } notificări
   *[other] { $count } de notificări
}
sidebar-mark-update = Actualizare disponibilă
sidebar-reconnecting = Se reconectează…

## The Reactions

sidebar-reactions-none = Niciun Reaction deocamdată
sidebar-reactions-unfold = Extinde
sidebar-reactions-fold = Restrânge
sidebar-reactions-by-run = După ultima rulare
sidebar-reactions-not-run = Încă nu a rulat

## The list of worktrees

sidebar-worktrees = Worktree-uri
sidebar-worktrees-of = Worktree · { $repos }
sidebar-clone = Clonează un depozit
sidebar-order-reset = Revino la ordinea ultimei utilizări
sidebar-list-not-started = Nu a pornit încă
sidebar-list-not-shown = Se afișează worktree-urile, pentru că lista pluginului { $plugin } nu poate fi afișată (motivul apare pe ecranul pluginului).
sidebar-list-trouble = Lista de sesiuni din bara laterală: { $why }
sidebar-worktree-deleting = Se șterge
sidebar-worktree-waiting = Vă așteaptă
sidebar-worktree-unfold = Extinde
sidebar-worktree-fold = Restrânge
sidebar-worktree-branch = Ramura { $branch }
sidebar-worktree-folder = Folderul { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Filtrează după depozit
sidebar-filter-grouping = Grupează după
sidebar-filter-flat = Fără grupare
sidebar-filter-by-repo = Depozit
sidebar-filter-by-status = Lucrează sau inactive
sidebar-filter-by-hand = Stări proprii
sidebar-filter-view = Afișare
sidebar-filter-nest = Imbrică worktree-urile
sidebar-filter-manage = Adaugă sau elimină depozite…
sidebar-filter-button = Filtrează și grupează
sidebar-filter-button-on = Filtrează și grupează ({ $states })
sidebar-filter-on-repos = filtru: { $repos }
sidebar-filter-on-grouping = grupare: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Vă așteaptă
sidebar-group-waiting-tip = Worktree-uri cu o sesiune care așteaptă răspunsul la o cerere de permisiune sau la o întrebare ori aprobarea unui plan
sidebar-group-busy = Lucrează
sidebar-group-busy-tip = Worktree-uri cu o sesiune în care lucrează Claude
sidebar-group-idle = Inactive
sidebar-group-idle-tip = Worktree-uri în care Claude este gata de un nou prompt
sidebar-group-offline-tip = Worktree-uri cu sesiuni pe un server de lucru care nu este conectat
sidebar-group-none = Fără sesiuni
sidebar-group-none-tip = Worktree-uri fără sesiuni (cele ale căror sesiuni s-au încheiat și cele ale depozitelor adăugate, inclusiv de pe un server de lucru neconectat)
sidebar-group-other = Altele
sidebar-group-outside = În afara depozitelor
sidebar-group-outside-tip = { $machine } · Foldere din afara depozitelor
sidebar-group-folder-unknown = Folder necunoscut
sidebar-group-waiting-count = { $count } vă așteaptă

## Starting a session from a heading

sidebar-launch-in = Pornește o sesiune nouă în { $group }
sidebar-launch-with-agent = Pornește cu un agent
sidebar-launch-with-account = Pornește cu un agent și un cont
sidebar-launch-failed = Nu s-a putut porni sesiunea.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Se reia
sidebar-state-waiting = Vă așteaptă
sidebar-state-failed = Eroare
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = Încă { $count }

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Introduceți un nume.
sidebar-name-too-long = Numele poate avea cel mult { $count } de caractere.
sidebar-name-control = Numele nu poate conține sfârșituri de linie sau caractere de control.
sidebar-delete-outside = Folderele din afara unui depozit Git nu pot fi șterse din Gasho.
sidebar-delete-main = Worktree-ul principal al unui depozit (chiar folderul depozitului) nu poate fi șters.
sidebar-delete-outdated = gasho-daemon de pe { $machine } este prea vechi pentru a șterge worktree-uri. Actualizați gasho-daemon.
sidebar-remove-outdated = gasho-daemon de pe { $machine } este prea vechi pentru a elimina depozite. Actualizați gasho-daemon.
sidebar-remove-not-added = Acest depozit nu a fost adăugat pe { $machine }.
