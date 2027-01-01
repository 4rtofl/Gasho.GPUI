# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Hjem
sidebar-devices = Enheter
sidebar-devices-update = Oppdater
sidebar-plugins = Pluginer
sidebar-automations = Automatiseringer
sidebar-more = Flere verktøy
sidebar-more-plugin = Pluginen { $name }
sidebar-more-settings = Tilpass sidepanelet
sidebar-settings = Innstillinger
sidebar-accounts = Kontoer
sidebar-accounts-login = Logg inn
sidebar-mark-updates = { $count ->
    [one] { $count } oppdatering tilgjengelig
   *[other] { $count } oppdateringer tilgjengelig
}
sidebar-mark-notices = { $count ->
    [one] { $count } varsel
   *[other] { $count } varsler
}
sidebar-mark-update = Oppdatering tilgjengelig
sidebar-reconnecting = Kobler til på nytt …

## The Reactions

sidebar-reactions-none = Ingen Reactions ennå
sidebar-reactions-unfold = Utvid
sidebar-reactions-fold = Skjul
sidebar-reactions-by-run = Sist kjørt først
sidebar-reactions-not-run = Har ikke kjørt ennå

## The list of worktrees

sidebar-worktrees = Worktreer
sidebar-worktrees-of = Worktreer · { $repos }
sidebar-clone = Klon et repo
sidebar-order-reset = Gjenopprett rekkefølgen (sist brukt først)
sidebar-list-not-started = Har ikke startet ennå
sidebar-list-not-shown = Viser worktreer fordi listen til { $plugin } ikke kan vises (årsaken står på siden til pluginen).
sidebar-list-trouble = Listen over økter i sidepanelet: { $why }
sidebar-worktree-deleting = Sletter
sidebar-worktree-waiting = Venter
sidebar-worktree-unfold = Utvid
sidebar-worktree-fold = Skjul
sidebar-worktree-branch = Gren { $branch }
sidebar-worktree-folder = Mappe { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Filtrer på repo
sidebar-filter-grouping = Grupper etter
sidebar-filter-flat = Ingen
sidebar-filter-by-repo = Repo
sidebar-filter-by-status = Jobber eller ledig
sidebar-filter-by-hand = Egne statuser
sidebar-filter-view = Visning
sidebar-filter-nest = Nøst worktreer
sidebar-filter-manage = Legg til eller fjern repoer …
sidebar-filter-button = Filtrer og grupper
sidebar-filter-button-on = Filtrer og grupper ({ $states })
sidebar-filter-on-repos = filter: { $repos }
sidebar-filter-on-grouping = gruppering: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Venter på deg
sidebar-group-waiting-tip = Worktreer med en økt som venter på at du svarer på en forespørsel om tillatelse eller et spørsmål, eller godkjenner en plan
sidebar-group-busy = Jobber
sidebar-group-busy-tip = Worktreer med en økt der Claude jobber
sidebar-group-idle = Ledig
sidebar-group-idle-tip = Worktreer der Claude er klar for ny prompt
sidebar-group-offline-tip = Worktreer med økter på en arbeidsserver som ikke er tilkoblet
sidebar-group-none = Ingen økter
sidebar-group-none-tip = Worktreer uten økter (de der øktene er avsluttet, og de som hører til repoer du har lagt til, også på en arbeidsserver som ikke er tilkoblet)
sidebar-group-other = Andre
sidebar-group-outside = Utenfor repoer
sidebar-group-outside-tip = { $machine } · Mapper utenfor repoer
sidebar-group-folder-unknown = Ukjent mappe
sidebar-group-waiting-count = { $count } venter

## Starting a session from a heading

sidebar-launch-in = Start en ny økt i { $group }
sidebar-launch-with-agent = Start med en agent
sidebar-launch-with-account = Start med en agent og en konto
sidebar-launch-failed = Kunne ikke starte økten.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Gjenopptar
sidebar-state-waiting = Venter
sidebar-state-failed = Feil
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = { $count } til

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Skriv inn et navn.
sidebar-name-too-long = Navn kan ha opptil { $count } tegn.
sidebar-name-control = Navn kan ikke inneholde linjeskift eller kontrolltegn.
sidebar-delete-outside = Mapper utenfor et Git-repo kan ikke slettes fra Gasho.
sidebar-delete-main = Hovedworktreet til et repo (selve mappen til repoet) kan ikke slettes.
sidebar-delete-outdated = gasho-daemon på { $machine } er for gammel til å slette worktreer. Oppdater gasho-daemon.
sidebar-remove-outdated = gasho-daemon på { $machine } er for gammel til å fjerne repoer. Oppdater gasho-daemon.
sidebar-remove-not-added = Dette repoet er ikke lagt til på { $machine }.
