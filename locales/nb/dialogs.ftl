# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Oppdater gasho-daemon på { $name } til 0.9.0 eller nyere for å bruke dette.
dialogs-working-server = Arbeidsserver
dialogs-sessions = { $count ->
    [one] { $count } økt
   *[other] { $count } økter
}
dialogs-rename-run = Endre navn
dialogs-renaming = Endrer navn …
dialogs-not-renamed = Kunne ikke endre navnet
dialogs-not-deleted = Kunne ikke slette
dialogs-not-removed = «{ $name }»: { $error }
dialogs-session-gone = Fant ikke økten

## Registering repositories

dialogs-repos-title = Legg til eller fjern repoer
dialogs-repos-note = Worktreene til et repo du legger til, vises i sidepanelet selv uten en samtale i Gasho. Hver arbeidsserver har sine egne repoer.
dialogs-repos-no-server = Det finnes ingen arbeidsservere.
dialogs-repos-old = gasho-daemon på denne arbeidsserveren er for gammel til å legge til repoer. Oppdater gasho-daemon.
dialogs-repos-offline = Repoene du har lagt til, vises her når serveren er tilkoblet.
dialogs-repos-none = Ingen repoer er lagt til.
dialogs-repos-worktrees = { $count ->
    [one] { $count } worktree
   *[other] { $count } worktreer
}
dialogs-repos-unregister = Fjern
dialogs-repos-unregistering = Fjerner …
dialogs-repos-not-unregistered = Kunne ikke fjerne det.
dialogs-repos-offered = Repoer du kan legge til
dialogs-repos-search = Filtrer på navn eller bane til repo
dialogs-repos-no-match = Ingen repoer samsvarer.
dialogs-repos-offers-old = gasho-daemon på denne arbeidsserveren er for gammel til å foreslå repoer. Oppdater gasho-daemon for å se forslag.
dialogs-repos-none-trusted = Det finnes ingen Git-repoer i mappene Claude Code stoler på.
dialogs-repos-all-registered = Alle repoene i mappene Claude Code stoler på, er lagt til.
dialogs-repos-other-folder = Legg til en mappe som ikke står på listen (for et worktree, eller en mappe med worktreer, legges det tilhørende repoet til)
dialogs-repos-register = Legg til
dialogs-repos-not-absolute = Skriv inn den absolutte banen til mappen.
dialogs-repos-registered = La til { $path }
dialogs-repos-not-registered = Kunne ikke legge det til.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Vil du fjerne dette repoet?
dialogs-repo-unregister-does = Fjerner { $name } fra repoene som er lagt til på { $server }. Mappene og filene slettes ikke.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree med økter ({ $sessions }) blir værende på listen etter dette.
   *[other] { $count } worktreer med økter ({ $sessions }) blir værende på listen etter dette.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree uten økter forsvinner fra listen.
   *[other] { $count } worktreer uten økter forsvinner fra listen.
}
dialogs-repo-unregister-run = Fjern
dialogs-repo-unregister-running = Fjerner …
dialogs-repo-unregister-failed = Kunne ikke fjerne repoet.

## Naming a worktree, and several at once

dialogs-worktree-name-note = Sidepanelet viser dette navnet i stedet for grenen, på alle enheter. Fjern navnet for å gå tilbake til grenen.
dialogs-worktree-name-clear = Fjern navnet
dialogs-worktree-names-title = { $count ->
    [one] Endre navn på { $count } worktree
   *[other] Endre navn på { $count } worktreer
}
dialogs-worktree-names-note = Erstatter teksten du søker etter, overalt i de nåværende navnene (eller i grennavnet, der det ikke finnes noe navn).
dialogs-worktree-names-search = Søk etter
dialogs-worktree-names-replace = Erstatt med
dialogs-worktree-names-cleared = { $branch } (navnet fjernes)
dialogs-worktree-names-unchanged = Ingen endring
dialogs-worktree-names-run = Endre navn på { $count }

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Vil du slette dette worktreet?
dialogs-worktree-remove-does = Sletter filene på disken (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Avslutter { $count } tilhørende økt og sletter filene på disken (git worktree remove).
   *[other] Avslutter { $count } tilhørende økter og sletter filene på disken (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Avslutter Claude Code i { $count } tilhørende økt og sletter filene på disken (git worktree remove).
   *[other] Avslutter Claude Code i { $count } tilhørende økter og sletter filene på disken (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }Økter som fortsatt jobber, stopper midt i arbeidet.
dialogs-worktree-remove-kept = Samtalene blir værende på { $server }.
dialogs-worktree-remove-branch = Slett også den lokale grenen { $branch }
dialogs-worktree-remove-forced = Forkast endringer og slett
dialogs-worktree-no-branch = (ingen)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } ucommittet endring
   *[other] { $count } ucommittede endringer
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } upushet commit
   *[other] { $count } upushede commits
}
dialogs-worktree-kept = Det ble ikke slettet fordi det har { $changes }. Hvis du sletter det, går dette tapt.
dialogs-worktree-removing = Det slettes nå.
dialogs-worktree-server-gone = Arbeidsserveren er ikke lenger på listen.
dialogs-bulk-remove-title = { $count ->
    [one] Vil du slette { $count } worktree?
   *[other] Vil du slette { $count } worktreer?
}
dialogs-bulk-remove-kept = Samtalene blir værende på arbeidsserverne de hører til.
dialogs-bulk-remove-left-out = Worktreer som ikke slettes
dialogs-bulk-remove-branches = Slett også de lokale grenene deres
dialogs-bulk-remove-has = Det har { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree ble ikke slettet fordi det har ucommittede endringer eller upushede commits. Hvis du sletter det, går de tapt.
   *[other] { $count } worktreer ble ikke slettet fordi de har ucommittede endringer eller upushede commits. Hvis du sletter dem, går endringene tapt.
}
dialogs-bulk-remove-done = Slettet
dialogs-bulk-remove-run = { $count ->
    [one] Slett { $count } worktree
   *[other] Slett { $count } worktreer
}
dialogs-bulk-remove-running = Sletter … ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Vil du flytte samtalene i dette worktreet til Gasho?
dialogs-end-outside-note = Avslutter Claude Code i disse samtalene, som er åpne utenfor Gasho (i Orca eller en terminal).
dialogs-end-outside-working = Avslutter Claude Code i disse samtalene, som er åpne utenfor Gasho (i Orca eller en terminal). Samtaler der Claude fortsatt jobber, stopper midt i arbeidet.
dialogs-end-outside-kept = Samtalene blir værende på { $server }. De du vil fortsette med, kan du åpne på nytt i Gasho fra de tidligere samtalene til venstre for fanene.
dialogs-end-outside-run = Avslutt Claude Code
dialogs-end-outside-running = Avslutter …
dialogs-end-outside-failed = Kunne ikke avslutte Claude Code
dialogs-end-outside-changed = Samtalene eller statusen deres har endret seg. Sjekk listen, og trykk på «Avslutt Claude Code» igjen.
dialogs-end-outside-none-left = Det er ingen flere økter utenfor Gasho å avslutte.
dialogs-end-outside-no-server = Fant ikke arbeidsserveren.
dialogs-end-outside-offline = Arbeidsserveren er frakoblet.
dialogs-end-outside-old = Denne arbeidsserveren kan ikke avslutte økter utenfor Gasho.

## Forking a session

dialogs-fork-title = Fork
dialogs-fork-note = Starter en ny økt i samme mappe med samtalen så langt. Du kan fortsette å bruke den opprinnelige økten.
dialogs-fork-name = Navn på den nye økten (vises også i den offisielle appen)
dialogs-fork-name-codex = Navn på den nye økten (vises også i Codex)
dialogs-fork-name-of = { $name } (fork)
dialogs-fork-name-empty = Skriv inn et navn.
dialogs-fork-name-long = Navnet kan ha opptil 60 tegn.
dialogs-fork-name-control = Navnet kan ikke inneholde linjeskift eller kontrolltegn.
dialogs-fork-account-own = { $name } (samme som den opprinnelige økten)
dialogs-fork-run = Fork
dialogs-fork-running = Starter …
dialogs-fork-failed = Kunne ikke forke økten.
dialogs-fork-opened = Forken er åpnet.

## Renaming a session

dialogs-session-rename-claude = Endrer navnet i Gasho og den offisielle appen. Claude Code får beskjed med /rename (hvis den jobber, når den er ferdig).
dialogs-session-rename-codex = Endrer navnet i Gasho og Codex.
dialogs-session-rename-antigravity = Endrer navnet i Gasho. Tittelen på samtalen i Antigravity forblir som den er.
dialogs-session-rename-qwen = Endrer navnet i Gasho. Tittelen på samtalen i Qwen Code forblir som den er.
dialogs-session-renamed = Navnet er endret.
dialogs-session-not-renamed = Kunne ikke endre navnet.

## Deleting a session

dialogs-session-remove-title = Vil du slette denne økten?
dialogs-session-remove-does = Fjerner «{ $name }» fra listen i Gasho.
dialogs-session-remove-does-claude = Avslutter Claude Code i «{ $name }» og fjerner økten fra listen i Gasho.
dialogs-session-remove-stops = { " " }Den stopper midt i arbeidet.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } melding som venter på å bli sendt, blir ikke sendt.
   *[other] { " " }{ $count } meldinger som venter på å bli sendt, blir ikke sendt.
}
dialogs-session-remove-kept = Samtalen blir værende på { $server }. Du kan åpne den på nytt fra de tidligere samtalene til venstre for fanene.
dialogs-session-remove-kept-terminal = Samtalen blir værende på { $server }. Du kan åpne den på nytt med { $command } i en terminal.
dialogs-session-remove-kept-codex = Samtalen blir værende i Codex. Du kan åpne den med codex resume på { $server }.
dialogs-session-remove-kept-agent = Samtalen blir værende i { $agent } på { $server }. Du kan åpne den på nytt fra de tidligere samtalene til venstre for fanene (uten bildene du sendte).

## The menus a right click opens

dialogs-menu-rename = Endre navn …
dialogs-menu-delete = Slett …
dialogs-menu-unregister = Fjern …
dialogs-menu-unregister-named = Fjern { $name } …
dialogs-menu-worktrees = { $count ->
    [one] { $count } worktree valgt
   *[other] { $count } worktreer valgt
}
dialogs-menu-worktrees-kept = Ingen av de valgte worktreene kan slettes.
dialogs-menu-fork = Fork …
dialogs-menu-pin = Fest fane
dialogs-menu-unpin = Løsne fane
dialogs-menu-account-add = Legg til på { $server }
dialogs-menu-account-add-old = Oppdater gasho-daemon for å bruke dette
dialogs-menu-account-default = Gjør til standard for { $provider }
dialogs-menu-account-cvp = CVP aktivert
dialogs-menu-account-cvp-note = Vis «CVP» ved modellnavnet i økter med Opus, Sonnet og Mythos
dialogs-menu-account-remove = Fjern …
dialogs-menu-account-logout = Logg ut …

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Bekreft
dialogs-plugin-button-yes = Fortsett
