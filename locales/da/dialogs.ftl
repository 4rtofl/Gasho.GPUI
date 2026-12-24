# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Opdater gasho-daemon på { $name } til 0.9.0 eller nyere for at bruge dette.
dialogs-working-server = Arbejdsserver
dialogs-sessions = { $count ->
    [one] { $count } session
   *[other] { $count } sessioner
}
dialogs-rename-run = Omdøb
dialogs-renaming = Omdøber…
dialogs-not-renamed = Kunne ikke omdøbe
dialogs-not-deleted = Kunne ikke slette
dialogs-not-removed = “{ $name }”: { $error }
dialogs-session-gone = Kunne ikke finde sessionen

## Registering repositories

dialogs-repos-title = Tilføj eller fjern repositories
dialogs-repos-note = Worktrees fra et repository, du tilføjer, vises i sidepanelet, også uden en samtale i Gasho. Hver arbejdsserver har sine egne repositories.
dialogs-repos-no-server = Der er ingen arbejdsservere.
dialogs-repos-old = gasho-daemon på denne arbejdsserver er for gammel til at tilføje repositories. Opdater gasho-daemon.
dialogs-repos-offline = De repositories, du har tilføjet, vises her, når der er forbindelse.
dialogs-repos-none = Ingen repositories er tilføjet.
dialogs-repos-worktrees = { $count ->
    [one] { $count } worktree
   *[other] { $count } worktrees
}
dialogs-repos-unregister = Fjern
dialogs-repos-unregistering = Fjerner…
dialogs-repos-not-unregistered = Kunne ikke fjerne det.
dialogs-repos-offered = Repositories, du kan tilføje
dialogs-repos-search = Filtrer efter repositorynavn eller sti
dialogs-repos-no-match = Ingen matchende repositories.
dialogs-repos-offers-old = gasho-daemon på denne arbejdsserver er for gammel til at foreslå repositories. Opdater gasho-daemon for at se forslag.
dialogs-repos-none-trusted = Der er ingen Git-repositories i de mapper, Claude Code stoler på.
dialogs-repos-all-registered = Alle repositories i de mapper, Claude Code stoler på, er tilføjet.
dialogs-repos-other-folder = Tilføj en mappe, der ikke er på listen (for et worktree eller en mappe med worktrees tilføjes deres repository)
dialogs-repos-register = Tilføj
dialogs-repos-not-absolute = Angiv den absolutte sti til mappen.
dialogs-repos-registered = { $path } er tilføjet
dialogs-repos-not-registered = Kunne ikke tilføje det.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Vil du fjerne dette repository?
dialogs-repo-unregister-does = Fjerner { $name } fra de repositories, der er tilføjet på { $server }. Mapper og filer slettes ikke.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree med sessioner ({ $sessions }) bliver på listen bagefter.
   *[other] { $count } worktrees med sessioner ({ $sessions }) bliver på listen bagefter.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree uden sessioner forsvinder fra listen.
   *[other] { $count } worktrees uden sessioner forsvinder fra listen.
}
dialogs-repo-unregister-run = Fjern
dialogs-repo-unregister-running = Fjerner…
dialogs-repo-unregister-failed = Kunne ikke fjerne repositoryet.

## Naming a worktree, and several at once

dialogs-worktree-name-note = Sidepanelet viser dette navn i stedet for branchen på alle enheder. Ryd navnet for at vise branchen igen.
dialogs-worktree-name-clear = Ryd navn
dialogs-worktree-names-title = { $count ->
    [one] Omdøb { $count } worktree
   *[other] Omdøb { $count } worktrees
}
dialogs-worktree-names-note = Erstatter den tekst, du søger efter, overalt i de nuværende navne (eller i branchnavnet, hvis der ikke er et navn).
dialogs-worktree-names-search = Søg efter
dialogs-worktree-names-replace = Erstat med
dialogs-worktree-names-cleared = { $branch } (navn ryddet)
dialogs-worktree-names-unchanged = Ingen ændring
dialogs-worktree-names-run = Omdøb { $count }

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Vil du slette dette worktree?
dialogs-worktree-remove-does = Sletter filerne på disken (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Afslutter { $count } tilhørende session og sletter filerne på disken (git worktree remove).
   *[other] Afslutter { $count } tilhørende sessioner og sletter filerne på disken (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Afslutter Claude Code i { $count } tilhørende session og sletter filerne på disken (git worktree remove).
   *[other] Afslutter Claude Code i { $count } tilhørende sessioner og sletter filerne på disken (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }Sessioner, der stadig arbejder, stopper midt i arbejdet.
dialogs-worktree-remove-kept = Samtalerne bliver på { $server }.
dialogs-worktree-remove-branch = Slet også den lokale branch { $branch }
dialogs-worktree-remove-forced = Kassér ændringer og slet
dialogs-worktree-no-branch = (ingen)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } ucommittet ændring
   *[other] { $count } ucommittede ændringer
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } upushet commit
   *[other] { $count } upushede commits
}
dialogs-worktree-kept = Det blev ikke slettet, fordi det har { $changes }. De går tabt, hvis du sletter det.
dialogs-worktree-removing = Det er ved at blive slettet.
dialogs-worktree-server-gone = Dets arbejdsserver er ikke længere på listen.
dialogs-bulk-remove-title = { $count ->
    [one] Vil du slette { $count } worktree?
   *[other] Vil du slette { $count } worktrees?
}
dialogs-bulk-remove-kept = Samtalerne bliver på deres arbejdsservere.
dialogs-bulk-remove-left-out = Worktrees, der ikke slettes
dialogs-bulk-remove-branches = Slet også deres lokale branches
dialogs-bulk-remove-has = Det har { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree blev ikke slettet, fordi det har ucommittede ændringer eller upushede commits. De går tabt, hvis du sletter det.
   *[other] { $count } worktrees blev ikke slettet, fordi de har ucommittede ændringer eller upushede commits. Ændringerne går tabt, hvis du sletter dem.
}
dialogs-bulk-remove-done = Slettet
dialogs-bulk-remove-run = { $count ->
    [one] Slet { $count } worktree
   *[other] Slet { $count } worktrees
}
dialogs-bulk-remove-running = Sletter… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Vil du flytte samtalerne i dette worktree til Gasho?
dialogs-end-outside-note = Afslutter Claude Code i disse samtaler, som er åbne uden for Gasho (i Orca eller en terminal).
dialogs-end-outside-working = Afslutter Claude Code i disse samtaler, som er åbne uden for Gasho (i Orca eller en terminal). Samtaler, der stadig arbejder, stopper midt i arbejdet.
dialogs-end-outside-kept = Samtalerne bliver på { $server }. Du kan genåbne dem, du vil fortsætte i Gasho, fra de tidligere samtaler til venstre for fanerne.
dialogs-end-outside-run = Afslut Claude Code
dialogs-end-outside-running = Afslutter…
dialogs-end-outside-failed = Kunne ikke afslutte Claude Code
dialogs-end-outside-changed = Samtalerne eller deres arbejdsstatus har ændret sig. Tjek listen, og tryk på “Afslut Claude Code” igen.
dialogs-end-outside-none-left = Der er ikke flere sessioner uden for Gasho at afslutte.
dialogs-end-outside-no-server = Kunne ikke finde arbejdsserveren.
dialogs-end-outside-offline = Arbejdsserveren er offline.
dialogs-end-outside-old = Denne arbejdsserver kan ikke afslutte sessioner uden for Gasho.

## Forking a session

dialogs-fork-title = Fork
dialogs-fork-note = Starter en ny session i samme mappe med samtalen indtil nu. Du kan stadig bruge den oprindelige session.
dialogs-fork-name = Navn på den nye session (vises også i den officielle app)
dialogs-fork-name-codex = Navn på den nye session (vises også i Codex)
dialogs-fork-name-of = { $name } (fork)
dialogs-fork-name-empty = Angiv et navn.
dialogs-fork-name-long = Navnet må højst være på 60 tegn.
dialogs-fork-name-control = Navnet må ikke indeholde linjeskift eller kontroltegn.
dialogs-fork-account-own = { $name } (samme som den oprindelige session)
dialogs-fork-run = Fork
dialogs-fork-running = Starter…
dialogs-fork-failed = Kunne ikke forke sessionen.
dialogs-fork-opened = Din fork er åbnet.

## Renaming a session

dialogs-session-rename-claude = Ændrer navnet i Gasho og den officielle app. Claude Code får besked med /rename (hvis den arbejder, først når den er færdig).
dialogs-session-rename-codex = Ændrer navnet i Gasho og Codex.
dialogs-session-rename-antigravity = Ændrer navnet i Gasho. Samtalens titel i Antigravity forbliver uændret.
dialogs-session-rename-qwen = Ændrer navnet i Gasho. Samtalens titel i Qwen Code forbliver uændret.
dialogs-session-renamed = Navnet er ændret.
dialogs-session-not-renamed = Kunne ikke ændre navnet.

## Deleting a session

dialogs-session-remove-title = Vil du slette denne session?
dialogs-session-remove-does = Fjerner “{ $name }” fra Gashos liste.
dialogs-session-remove-does-claude = Afslutter Claude Code i “{ $name }” og fjerner sessionen fra Gashos liste.
dialogs-session-remove-stops = { " " }Den stopper midt i arbejdet.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } besked, der venter på at blive sendt, bliver ikke sendt.
   *[other] { " " }{ $count } beskeder, der venter på at blive sendt, bliver ikke sendt.
}
dialogs-session-remove-kept = Samtalen bliver på { $server }. Du kan genåbne den fra de tidligere samtaler til venstre for fanerne.
dialogs-session-remove-kept-terminal = Samtalen bliver på { $server }. Du kan genåbne den med { $command } i en terminal.
dialogs-session-remove-kept-codex = Samtalen bliver i Codex. Du kan åbne den med codex resume på { $server }.
dialogs-session-remove-kept-agent = Samtalen bliver i { $agent } på { $server }. Du kan genåbne den fra de tidligere samtaler til venstre for fanerne (uden de billeder, du har sendt).

## The menus a right click opens

dialogs-menu-rename = Omdøb…
dialogs-menu-delete = Slet…
dialogs-menu-unregister = Fjern…
dialogs-menu-unregister-named = Fjern { $name }…
dialogs-menu-worktrees = { $count ->
    [one] { $count } worktree valgt
   *[other] { $count } worktrees valgt
}
dialogs-menu-worktrees-kept = Ingen af de valgte worktrees kan slettes.
dialogs-menu-fork = Fork…
dialogs-menu-pin = Fastgør fane
dialogs-menu-unpin = Frigør fane
dialogs-menu-account-add = Tilføj til { $server }
dialogs-menu-account-add-old = Opdater gasho-daemon for at bruge dette
dialogs-menu-account-default = Gør til standard for { $provider }
dialogs-menu-account-cvp = CVP slået til
dialogs-menu-account-cvp-note = Vis “CVP” ved modelnavnet i sessioner med Opus, Sonnet og Mythos
dialogs-menu-account-remove = Fjern…
dialogs-menu-account-logout = Log ud…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Bekræft
dialogs-plugin-button-yes = Fortsæt
