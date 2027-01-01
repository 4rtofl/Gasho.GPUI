# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Home
sidebar-devices = Apparaten
sidebar-devices-update = Update
sidebar-plugins = Plug-ins
sidebar-automations = Automatiseringen
sidebar-more = Meer tools
sidebar-more-plugin = Plug-in { $name }
sidebar-more-settings = Zijbalk aanpassen
sidebar-settings = Instellingen
sidebar-accounts = Accounts
sidebar-accounts-login = Inloggen
sidebar-mark-updates = { $count ->
    [one] { $count } update beschikbaar
   *[other] { $count } updates beschikbaar
}
sidebar-mark-notices = { $count ->
    [one] { $count } melding
   *[other] { $count } meldingen
}
sidebar-mark-update = Update beschikbaar
sidebar-reconnecting = Opnieuw verbinden…

## The Reactions

sidebar-reactions-none = Nog geen Reactions
sidebar-reactions-unfold = Uitklappen
sidebar-reactions-fold = Inklappen
sidebar-reactions-by-run = Laatst uitgevoerd eerst
sidebar-reactions-not-run = Nog niet uitgevoerd

## The list of worktrees

sidebar-worktrees = Worktrees
sidebar-worktrees-of = Worktrees · { $repos }
sidebar-clone = Repository klonen
sidebar-order-reset = Weer sorteren op laatst gebruikt
sidebar-list-not-started = Nog niet gestart
sidebar-list-not-shown = Hier staan de worktrees, omdat de lijst van { $plugin } niet kan worden getoond (het scherm van de plug-in vertelt waarom).
sidebar-list-trouble = Sessielijst in de zijbalk: { $why }
sidebar-worktree-deleting = Verwijderen…
sidebar-worktree-waiting = Wacht op jou
sidebar-worktree-unfold = Uitklappen
sidebar-worktree-fold = Inklappen
sidebar-worktree-branch = Branch { $branch }
sidebar-worktree-folder = Map { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Filteren op repository
sidebar-filter-grouping = Groeperen op
sidebar-filter-flat = Niet groeperen
sidebar-filter-by-repo = Repository
sidebar-filter-by-status = Bezig of inactief
sidebar-filter-by-hand = Eigen statussen
sidebar-filter-view = Weergave
sidebar-filter-nest = Worktrees nesten
sidebar-filter-manage = Repository’s beheren…
sidebar-filter-button = Filteren en groeperen
sidebar-filter-button-on = Filteren en groeperen ({ $states })
sidebar-filter-on-repos = filter: { $repos }
sidebar-filter-on-grouping = groepering: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Wacht op jou
sidebar-group-waiting-tip = Worktrees met een sessie die wacht tot je een toestemmingsverzoek of vraag beantwoordt of een plan goedkeurt
sidebar-group-busy = Bezig
sidebar-group-busy-tip = Worktrees met een sessie waarin Claude bezig is
sidebar-group-idle = Inactief
sidebar-group-idle-tip = Worktrees waarin Claude klaar is voor je volgende prompt
sidebar-group-offline-tip = Worktrees met sessies op een werkserver die niet verbonden is
sidebar-group-none = Geen sessies
sidebar-group-none-tip = Worktrees zonder sessies (waarvan de sessies zijn beëindigd of die bij een toegevoegde repository horen, ook op een werkserver die niet verbonden is)
sidebar-group-other = Overig
sidebar-group-outside = Buiten repository’s
sidebar-group-outside-tip = { $machine } · Mappen buiten repository’s
sidebar-group-folder-unknown = Onbekende map
sidebar-group-waiting-count = { $count } wachtend

## Starting a session from a heading

sidebar-launch-in = Nieuwe sessie starten in { $group }
sidebar-launch-with-agent = Starten met een agent
sidebar-launch-with-account = Starten met een agent en account
sidebar-launch-failed = Kon de sessie niet starten.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Wordt hervat
sidebar-state-waiting = Wacht op jou
sidebar-state-failed = Fout
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = Nog { $count }

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Voer een naam in.
sidebar-name-too-long = Namen mogen maximaal { $count } tekens lang zijn.
sidebar-name-control = Namen mogen geen regeleinden of besturingstekens bevatten.
sidebar-delete-outside = Mappen buiten een Git-repository kunnen niet vanuit Gasho worden verwijderd.
sidebar-delete-main = De hoofdworktree van een repository (de map van de repository zelf) kan niet worden verwijderd.
sidebar-delete-outdated = De gasho-daemon op { $machine } is te oud om worktrees te verwijderen. Werk gasho-daemon bij.
sidebar-remove-outdated = De gasho-daemon op { $machine } is te oud om repository’s weg te halen. Werk gasho-daemon bij.
sidebar-remove-not-added = Deze repository is niet toegevoegd op { $machine }.
