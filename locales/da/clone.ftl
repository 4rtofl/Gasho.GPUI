# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Start en ny session
clone-launch-note = Starter en session på en arbejdsserver. Du kan skrive til den fra Gasho.
clone-launch-note-claude = Starter { $command } på en arbejdsserver. Du kan skrive til den fra Gasho og også bruge den fra den officielle app.
clone-launch-no-server = Ingen arbejdsserver kan starte en session. Der skal være en, som er forbundet og kan åbne terminaler til sessioner (se linjen om terminaler i gasho-daemon doctor).
clone-launch-server = Arbejdsserver
clone-launch-name = Navn (valgfrit)
clone-launch-name-claude = Navn (valgfrit, vises i den officielle app)
clone-launch-name-by-codex = Hvis tomt, navngiver Codex den
clone-launch-name-by-message = Hvis tomt, bruges første besked
clone-launch-name-example = Eksempel: Undersøg Bobert
clone-launch-agent = Agent
clone-launch-account-default = { $name } (standard)
clone-launch-other-folder = Angiv en anden mappe…
clone-launch-folder-example = /home/rg/repos/… (absolut sti)
clone-launch-folders-note = Listen viser de mapper, Claude Code stoler på, og deres overordnede mapper. Hvis Claude Code ikke stoler på en mappe endnu, bliver du spurgt, om du stoler på den, før sessionen starter der.
clone-launch-folders-note-old = Listen viser de mapper, Claude Code allerede stoler på. Hvis du vil bruge en anden mappe, skal du først starte claude i den én gang i en terminal og svare, at du stoler på den.
clone-launch-start = Start
clone-launch-starting = Starter… (op til 30 sekunder)
clone-launch-started = Sessionen er startet.
clone-launch-open = Åbn session

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Opdater gasho-daemon på { $server } til 0.10.0 eller nyere for at oprette mapper og klone repositories.
clone-launch-new-folder = Ny mappe
clone-launch-from-github = Klon fra GitHub
clone-launch-new-folder-name = Navn på den mappe, der skal oprettes i den valgte
clone-launch-make = Opret
clone-launch-making = Opretter…
clone-launch-made = Mappen er oprettet og valgt
clone-launch-not-made = Kunne ikke oprette mappen.
clone-launch-repo = Repository (owner/name eller en GitHub-URL)
clone-launch-repo-example = Eksempel: owner/repo
clone-launch-clone-name = Mappenavn (valgfrit; hvis tomt, bruges repositoryets navn)
clone-launch-clone-name-empty = Angiv et navn til den mappe, der skal klones til.
clone-launch-clone-note = Kører { $command } med GitHub CLI på { $server }. gh skal være logget ind. Store repositories tager nogle minutter.
clone-launch-clone = Klon
clone-launch-cloning = Kloner…
clone-launch-cloned = { $repo } er klonet
clone-launch-pick-made = Brug denne mappe

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code stoler ikke på denne mappe endnu
clone-trust-note = Hvis du stoler på mappen, kan Claude Code læse og skrive filerne i den og køre kommandoer. Mappens indstillinger bruges også (f.eks. tilladelser og hooks i .claude/settings.json). Stol kun på det, du selv har lavet, og repositories, du kender godt. Claude Code husker dit valg, og du bliver ikke spurgt igen.
clone-trust-warnings = Advarsler fra Claude Code
clone-trust-mcp = Hvis mappens .mcp.json har MCP-servere, aktiverer Gasho dem ikke (sessionen starter med dem slået fra).
clone-trust-start = Stol på mappen og start

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Angiv et mappenavn.
clone-folder-name-spaces = Mappenavnet må ikke starte eller slutte med et mellemrum.
clone-folder-name-reserved = Navnet kan ikke bruges.
clone-folder-name-slash = Et mappenavn må ikke indeholde /.
clone-folder-name-control = Et mappenavn må ikke indeholde linjeskift eller kontroltegn.
clone-folder-name-dash = Navnet må ikke starte med “-”.
clone-folder-name-long = Mappenavnet er for langt.
clone-repo-empty = Angiv et repository, der skal klones.
clone-repo-long = Repositoryets navn eller URL er for lang.
clone-repo-form = Angiv repositoryet som “owner/name” eller med dets GitHub-URL.
clone-parent-empty = Angiv en mappe, der skal klones til.
clone-parent-not-absolute = Angiv den absolutte sti til den mappe, der skal klones til.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Repository, der skal klones (owner/name eller URL)
clone-search-place = Find en mappe, eller skriv en sti fra /
clone-search-name = Mappenavn
clone-step-repo = Repository
clone-step-place = Placering
clone-step-name = Navn
clone-step-clone = Klon
clone-status-cloning = Kloner
clone-status-registering = Tilføjer til sidepanelet
clone-status-done = Færdig
clone-status-not-registered = Kunne ikke tilføje det

## Its list where no working server can clone

clone-no-server = Ingen arbejdsserver kan klone
clone-no-server-note = Der skal være en forbundet arbejdsserver med gasho-daemon 0.10.0 eller nyere.
clone-servers = Arbejdsservere
clone-server-old = gasho-daemon er ældre end 0.10.0

## Its list of the repositories

clone-repos-mine = Dine GitHub-repositories
clone-repos-loading = Indlæser
clone-repos-matching = Matchende repositories
clone-repos-no-match = Ingen matchende repositories. Skriv owner/name eller en URL for at klone det direkte.
clone-repos-failed = Kunne ikke hente dine repositories
clone-repos-failed-hint = Skriv owner/name eller en URL for at klone det direkte.
clone-repo-typed = Kloner præcis det, du har skrevet

## Its list of the folders to clone into

clone-place-typed = Den indtastede mappe
clone-place-repos = { $count ->
    [one] Har { $count } repository, du har tilføjet
   *[other] Har { $count } repositories, du har tilføjet
}
clone-place-holder = { $count ->
    [one] Har { $count } betroet mappe
   *[other] Har { $count } betroede mapper
}
clone-place-trusted = Claude Code stoler på mappen
clone-place-no-match = Ingen matchende mapper. Skriv en sti, der starter med /, for at klone til den mappe.
clone-place-server-offline = Offline, så den kan ikke klone nu
clone-place-server-old = Kan ikke klone nu: gasho-daemon er ældre end 0.10.0

## Its folder's name

clone-name-at = Klones til
clone-name-does = Kloner { $repo } til { $server }
clone-name-taken = Mappen findes allerede. Brug et andet navn.
clone-name-server-offline = Kan ikke klone på { $server } nu, fordi den er offline. Vælg en anden placering.
clone-name-server-old = Kan ikke klone på { $server } nu, fordi dens gasho-daemon er ældre end 0.10.0. Vælg en anden placering.

## The clone as it goes, and how it ended

clone-stage-register = Tilføj til sidepanelet
clone-stage-wait = Store repositories kan tage op til 10 minutter. Du kan ikke lukke dialogboksen, før kloningen er færdig.
clone-done-start = Start en session her
clone-failed = Kunne ikke klone det
clone-failed-unknown = Kunne ikke klone det.
clone-failed-again = Vælg et andet repository
clone-not-registered = Klonet, men kunne ikke tilføjes
clone-not-registered-unknown = Årsagen er ukendt.
clone-not-registered-again = Prøv at tilføje det igen

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Det er måske ikke blevet klonet
clone-lost-cloning-hub = Forbindelsen til Gasho-serveren blev afbrudt under kloningen. Kloningen fortsætter måske på arbejdsserveren.
clone-lost-cloning-server = Arbejdsserveren mistede forbindelsen til Gasho-serveren under kloningen. Kloningen fortsætter måske på arbejdsserveren.
clone-lost-cloning-hint = Mappen er der, når kloningen er færdig. { $register }
clone-lost-cloning-server-hint = Mappen er der, når kloningen er færdig. Vent, til arbejdsserveren er forbundet igen. { $register }
clone-lost-registering = Klonet, men måske ikke tilføjet
clone-lost-registering-hub = Forbindelsen til Gasho-serveren blev afbrudt under tilføjelsen.
clone-lost-registering-server = Arbejdsserveren mistede forbindelsen til Gasho-serveren under tilføjelsen.
clone-lost-registering-hint = Ikke på sidepanelets liste? { $register }
clone-lost-registering-server-hint = Stadig ikke på sidepanelets liste, efter at arbejdsserveren er forbundet igen? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Mappen er oprettet: { $path }
clone-left-folder-not-made = Kunne ikke oprette mappen: { $why }
clone-left-cloned = Klonet til { $path }
clone-left-not-cloned = Kunne ikke klone det: { $why }
clone-left-needs-trust = Claude Code spørger, om du stoler på mappen. Start sessionen igen for at svare.

## The panel that adds a repository, beside the worktrees' title

clone-add = Tilføj repository
clone-add-search = Søg, eller skriv en sti, der starter med /
clone-add-from-github = Klon fra GitHub…
clone-add-offered = Repositories, du kan tilføje
clone-add-typed = Den indtastede mappe
clone-add-unreadable = Repositories, der ikke kan læses
clone-add-unregister = Fjern
clone-add-done = Tilføjet
clone-add-start = Start session
clone-add-registered = Allerede tilføjet
clone-add-failed = Kunne ikke tilføje det.
clone-add-refused = Tilføjelse af { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = Der er ingen arbejdsservere.
clone-add-none-connected = Ingen arbejdsserver er forbundet.
clone-add-server-offline = { $server } er offline. Du kan tilføje repositories, når den er forbundet.
clone-add-server-old = gasho-daemon på { $server } er for gammel til at tilføje repositories. Opdater gasho-daemon.
clone-add-offers-old = gasho-daemon på { $server } er for gammel til at foreslå repositories. Opdater gasho-daemon for at se forslag.
clone-add-no-match =
    Ingen matchende repositories.
    Skriv en sti, der starter med /, for at tilføje en mappe, der ikke er på listen.
clone-add-none-trusted =
    Der er ingen Git-repositories i de mapper, Claude Code stoler på.
    Skriv en sti, der starter med /, for at tilføje en anden mappe.
clone-add-all-registered =
    Alle fundne repositories er tilføjet.
    Skriv en sti, der starter med /, for at tilføje en anden mappe.

## The sidebar's list while it is empty

clone-add-none-yet = Ingen repositories endnu.
clone-add-none-shown = Ingen repositories at vise.
