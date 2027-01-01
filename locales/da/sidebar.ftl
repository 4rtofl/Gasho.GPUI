# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Hjem
sidebar-devices = Enheder
sidebar-devices-update = Opdater
sidebar-plugins = Plugins
sidebar-automations = Automatiseringer
sidebar-more = Flere værktøjer
sidebar-more-plugin = Plugin: { $name }
sidebar-more-settings = Tilpas sidepanelet
sidebar-settings = Indstillinger
sidebar-accounts = Konti
sidebar-accounts-login = Log ind
sidebar-mark-updates = { $count ->
    [one] { $count } tilgængelig opdatering
   *[other] { $count } tilgængelige opdateringer
}
sidebar-mark-notices = { $count ->
    [one] { $count } notifikation
   *[other] { $count } notifikationer
}
sidebar-mark-update = Opdatering tilgængelig
sidebar-reconnecting = Genopretter forbindelse…

## The Reactions

sidebar-reactions-none = Ingen Reactions endnu
sidebar-reactions-unfold = Fold ud
sidebar-reactions-fold = Fold sammen
sidebar-reactions-by-run = Senest kørte først
sidebar-reactions-not-run = Har ikke kørt endnu

## The list of worktrees

sidebar-worktrees = Worktrees
sidebar-worktrees-of = Worktrees · { $repos }
sidebar-clone = Klon et repository
sidebar-order-reset = Gendan sortering efter senest brugt
sidebar-list-not-started = Ikke startet endnu
sidebar-list-not-shown = Viser worktrees, fordi listen fra { $plugin } ikke kan vises (se hvorfor på pluginets side).
sidebar-list-trouble = Sessionslisten i sidepanelet: { $why }
sidebar-worktree-deleting = Sletter
sidebar-worktree-waiting = Venter
sidebar-worktree-unfold = Fold ud
sidebar-worktree-fold = Fold sammen
sidebar-worktree-branch = Branch { $branch }
sidebar-worktree-folder = Mappe { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Filtrer efter repository
sidebar-filter-grouping = Gruppér efter
sidebar-filter-flat = Ingen
sidebar-filter-by-repo = Repository
sidebar-filter-by-status = Arbejder eller inaktiv
sidebar-filter-by-hand = Dine egne statusser
sidebar-filter-view = Visning
sidebar-filter-nest = Indlejr worktrees
sidebar-filter-manage = Tilføj eller fjern repositories…
sidebar-filter-button = Filtrer og gruppér
sidebar-filter-button-on = Filtrer og gruppér ({ $states })
sidebar-filter-on-repos = filter: { $repos }
sidebar-filter-on-grouping = gruppering: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Venter på dig
sidebar-group-waiting-tip = Worktrees med en session, der venter på, at du besvarer en anmodning om tilladelse eller et spørgsmål eller godkender en plan
sidebar-group-busy = Arbejder
sidebar-group-busy-tip = Worktrees med en session, hvor Claude arbejder
sidebar-group-idle = Inaktive
sidebar-group-idle-tip = Worktrees, hvor Claude er klar til din næste prompt
sidebar-group-offline-tip = Worktrees med sessioner på en arbejdsserver, der ikke er forbundet
sidebar-group-none = Ingen sessioner
sidebar-group-none-tip = Worktrees uden sessioner (dem, hvis sessioner er afsluttet, og dem fra tilføjede repositories, også på en arbejdsserver, der ikke er forbundet)
sidebar-group-other = Andre
sidebar-group-outside = Uden for repositories
sidebar-group-outside-tip = { $machine } · Mapper uden for repositories
sidebar-group-folder-unknown = Ukendt mappe
sidebar-group-waiting-count = { $count } venter

## Starting a session from a heading

sidebar-launch-in = Start en ny session i { $group }
sidebar-launch-with-agent = Start med en agent
sidebar-launch-with-account = Start med en agent og en konto
sidebar-launch-failed = Kunne ikke starte sessionen.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Genoptager
sidebar-state-waiting = Venter
sidebar-state-failed = Fejl
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = { $count } mere

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Angiv et navn.
sidebar-name-too-long = Navnet må højst være på { $count } tegn.
sidebar-name-control = Navnet må ikke indeholde linjeskift eller kontroltegn.
sidebar-delete-outside = Mapper uden for et Git-repository kan ikke slettes fra Gasho.
sidebar-delete-main = Et repositorys primære worktree (selve repositoryets mappe) kan ikke slettes.
sidebar-delete-outdated = gasho-daemon på { $machine } er for gammel til at slette worktrees. Opdater gasho-daemon.
sidebar-remove-outdated = gasho-daemon på { $machine } er for gammel til at fjerne repositories. Opdater gasho-daemon.
sidebar-remove-not-added = Dette repository er ikke tilføjet på { $machine }.
