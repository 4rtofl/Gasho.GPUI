# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Hem
sidebar-devices = Enheter
sidebar-devices-update = Uppdatera
sidebar-plugins = Tillägg
sidebar-automations = Automatiseringar
sidebar-more = Fler verktyg
sidebar-more-plugin = Tillägget { $name }
sidebar-more-settings = Anpassa sidofältet
sidebar-settings = Inställningar
sidebar-accounts = Konton
sidebar-accounts-login = Logga in
sidebar-mark-updates = { $count ->
    [one] { $count } uppdatering tillgänglig
   *[other] { $count } uppdateringar tillgängliga
}
sidebar-mark-notices = { $count ->
    [one] { $count } notis
   *[other] { $count } notiser
}
sidebar-mark-update = Uppdatering tillgänglig
sidebar-reconnecting = Återansluter…

## The Reactions

sidebar-reactions-none = Inga Reactions än
sidebar-reactions-unfold = Fäll ut
sidebar-reactions-fold = Fäll ihop
sidebar-reactions-by-run = Senast körda först
sidebar-reactions-not-run = Har inte körts än

## The list of worktrees

sidebar-worktrees = Worktrees
sidebar-worktrees-of = Worktrees · { $repos }
sidebar-clone = Klona ett repo
sidebar-order-reset = Återställ ordningen (senast använda först)
sidebar-list-not-started = Har inte startat än
sidebar-list-not-shown = Visar worktrees eftersom listan från { $plugin } inte kan visas (orsaken står på tilläggets sida).
sidebar-list-trouble = Sessionslistan i sidofältet: { $why }
sidebar-worktree-deleting = Raderas
sidebar-worktree-waiting = Väntar
sidebar-worktree-unfold = Fäll ut
sidebar-worktree-fold = Fäll ihop
sidebar-worktree-branch = Branch { $branch }
sidebar-worktree-folder = Mapp { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Filtrera på repo
sidebar-filter-grouping = Gruppera efter
sidebar-filter-flat = Ingen gruppering
sidebar-filter-by-repo = Repo
sidebar-filter-by-status = Arbetar eller inaktiv
sidebar-filter-by-hand = Egna statusar
sidebar-filter-view = Visning
sidebar-filter-nest = Nästla worktrees
sidebar-filter-manage = Lägg till eller ta bort repon…
sidebar-filter-button = Filtrera och gruppera
sidebar-filter-button-on = Filtrera och gruppera ({ $states })
sidebar-filter-on-repos = filter: { $repos }
sidebar-filter-on-grouping = gruppering: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Väntar på dig
sidebar-group-waiting-tip = Worktrees med en session som väntar på att du ska svara på en behörighetsbegäran eller en fråga, eller godkänna en plan
sidebar-group-busy = Arbetar
sidebar-group-busy-tip = Worktrees med en session där Claude arbetar
sidebar-group-idle = Inaktiva
sidebar-group-idle-tip = Worktrees där Claude är redo för din nästa prompt
sidebar-group-offline-tip = Worktrees med sessioner på en arbetsserver som inte är ansluten
sidebar-group-none = Inga sessioner
sidebar-group-none-tip = Worktrees utan sessioner (de vars sessioner har avslutats och de i tillagda repon, även på en arbetsserver som inte är ansluten)
sidebar-group-other = Övriga
sidebar-group-outside = Utanför repon
sidebar-group-outside-tip = { $machine } · Mappar utanför repon
sidebar-group-folder-unknown = Okänd mapp
sidebar-group-waiting-count = { $count } väntar

## Starting a session from a heading

sidebar-launch-in = Starta en ny session i { $group }
sidebar-launch-with-agent = Välj agent att starta med
sidebar-launch-with-account = Välj agent och konto att starta med
sidebar-launch-failed = Kunde inte starta sessionen.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Återupptas
sidebar-state-waiting = Väntar
sidebar-state-failed = Fel
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = { $count } till

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Ange ett namn.
sidebar-name-too-long = Namnet får vara högst { $count } tecken långt.
sidebar-name-control = Namnet får inte innehålla radbrytningar eller styrtecken.
sidebar-delete-outside = Mappar utanför ett Git-repo kan inte raderas från Gasho.
sidebar-delete-main = Ett repos main-worktree (själva repomappen) kan inte raderas.
sidebar-delete-outdated = gasho-daemon på { $machine } är för gammal för att radera worktrees. Uppdatera gasho-daemon.
sidebar-remove-outdated = gasho-daemon på { $machine } är för gammal för att ta bort repon. Uppdatera gasho-daemon.
sidebar-remove-not-added = Det här repot har inte lagts till på { $machine }.
