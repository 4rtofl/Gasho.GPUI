# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Start en ny økt
clone-launch-note = Starter en økt på en arbeidsserver. Du kan skrive til den fra Gasho.
clone-launch-note-claude = Starter { $command } på en arbeidsserver. Du kan skrive til den fra Gasho, og også bruke den fra den offisielle appen.
clone-launch-no-server = Ingen arbeidsserver kan starte en økt. Du trenger en som er tilkoblet og kan åpne terminaler for økter (se linjen om terminaler i gasho-daemon doctor).
clone-launch-server = Arbeidsserver
clone-launch-name = Navn (valgfritt)
clone-launch-name-claude = Navn (valgfritt, vises i den offisielle appen)
clone-launch-name-by-codex = Hvis tomt, velger Codex navnet
clone-launch-name-by-message = Hvis tomt, brukes første melding
clone-launch-name-example = Eksempel: Bobert-analyse
clone-launch-agent = Agent
clone-launch-account-default = { $name } (standard)
clone-launch-other-folder = Skriv inn en annen mappe …
clone-launch-folder-example = /home/rg/repos/… (absolutt bane)
clone-launch-folders-note = Listen viser mappene Claude Code stoler på, og mappene de ligger i. Hvis Claude Code ikke stoler på en mappe ennå, blir du spurt om du vil stole på den før økten starter der.
clone-launch-folders-note-old = Listen viser mappene Claude Code allerede stoler på. Hvis du vil bruke en annen mappe, starter du claude der én gang i en terminal og velger å stole på den.
clone-launch-start = Start
clone-launch-starting = Starter … (opptil 30 sekunder)
clone-launch-started = Økten er startet.
clone-launch-open = Åpne økten

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Oppdater gasho-daemon på { $server } til 0.10.0 eller nyere for å opprette mapper og klone repoer.
clone-launch-new-folder = Ny mappe
clone-launch-from-github = Klon fra GitHub
clone-launch-new-folder-name = Navn på mappen som skal opprettes i den valgte mappen
clone-launch-make = Opprett
clone-launch-making = Oppretter …
clone-launch-made = Mappen er opprettet og valgt
clone-launch-not-made = Kunne ikke opprette mappen.
clone-launch-repo = Repo (owner/name eller en GitHub-URL)
clone-launch-repo-example = Eksempel: owner/repo
clone-launch-clone-name = Mappenavn (valgfritt; hvis tomt brukes navnet på repoet)
clone-launch-clone-name-empty = Skriv inn et navn på mappen det skal klones til.
clone-launch-clone-note = Kjører { $command } med GitHub CLI på { $server }. gh må være logget inn. Store repoer tar noen minutter.
clone-launch-clone = Klon
clone-launch-cloning = Kloner …
clone-launch-cloned = Klonet { $repo }
clone-launch-pick-made = Bruk denne mappen

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code stoler ikke på denne mappen ennå
clone-trust-note = Hvis du velger å stole på den, kan Claude Code lese og skrive filene i denne mappen og kjøre kommandoer. Innstillingene i mappen brukes også (for eksempel tillatelser og hooks i .claude/settings.json). Stol bare på det du har laget selv, og repoer du kjenner godt. Claude Code husker valget ditt, og du blir ikke spurt igjen.
clone-trust-warnings = Advarsler fra Claude Code
clone-trust-mcp = Selv om .mcp.json i mappen har MCP-servere, aktiverer ikke Gasho dem (økten starter med dem slått av).
clone-trust-start = Stol på mappen og start

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Skriv inn et mappenavn.
clone-folder-name-spaces = Mappenavnet kan ikke begynne eller slutte med et mellomrom.
clone-folder-name-reserved = Dette navnet kan ikke brukes.
clone-folder-name-slash = Mappenavnet kan ikke inneholde /.
clone-folder-name-control = Mappenavnet kan ikke inneholde linjeskift eller kontrolltegn.
clone-folder-name-dash = Navnet kan ikke begynne med «-».
clone-folder-name-long = Mappenavnet er for langt.
clone-repo-empty = Skriv inn et repo å klone.
clone-repo-long = Reponavnet eller URL-en er for lang.
clone-repo-form = Skriv inn repoet som «owner/name» eller med GitHub-URL-en.
clone-parent-empty = Skriv inn en mappe å klone til.
clone-parent-not-absolute = Skriv inn den absolutte banen til mappen du vil klone til.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Repo å klone (owner/name eller URL)
clone-search-place = Finn en mappe, eller skriv en bane fra /
clone-search-name = Mappenavn
clone-step-repo = Repo
clone-step-place = Plassering
clone-step-name = Navn
clone-step-clone = Kloning
clone-status-cloning = Kloner
clone-status-registering = Legger til i sidepanelet
clone-status-done = Ferdig
clone-status-not-registered = Kunne ikke legge det til

## Its list where no working server can clone

clone-no-server = Ingen arbeidsserver kan klone
clone-no-server-note = Du trenger en tilkoblet arbeidsserver med gasho-daemon 0.10.0 eller nyere.
clone-servers = Arbeidsservere
clone-server-old = gasho-daemon er eldre enn 0.10.0

## Its list of the repositories

clone-repos-mine = GitHub-repoene dine
clone-repos-loading = Laster inn
clone-repos-matching = Repoer som samsvarer
clone-repos-no-match = Ingen repoer samsvarer. Skriv owner/name eller en URL for å klone repoet direkte.
clone-repos-failed = Kunne ikke hente repoene dine
clone-repos-failed-hint = Skriv owner/name eller en URL for å klone repoet direkte.
clone-repo-typed = Kloner nøyaktig det du skrev

## Its list of the folders to clone into

clone-place-typed = Mappen du skrev
clone-place-repos = { $count ->
    [one] Har { $count } repo du har lagt til
   *[other] Har { $count } repoer du har lagt til
}
clone-place-holder = { $count ->
    [one] Har { $count } mappe Claude Code stoler på
   *[other] Har { $count } mapper Claude Code stoler på
}
clone-place-trusted = Claude Code stoler på denne
clone-place-no-match = Ingen mapper samsvarer. Skriv en bane som begynner med /, for å klone til den mappen.
clone-place-server-offline = Frakoblet, så den kan ikke klone nå
clone-place-server-old = Kan ikke klone nå: gasho-daemon er eldre enn 0.10.0

## Its folder's name

clone-name-at = Klon til
clone-name-does = Kloner { $repo } til { $server }
clone-name-taken = Denne mappen finnes allerede. Bruk et annet navn.
clone-name-server-offline = Kan ikke klone på { $server } nå fordi serveren er frakoblet. Velg en annen plassering.
clone-name-server-old = Kan ikke klone på { $server } nå fordi gasho-daemon der er eldre enn 0.10.0. Velg en annen plassering.

## The clone as it goes, and how it ended

clone-stage-register = Legg det til i sidepanelet
clone-stage-wait = Store repoer kan ta opptil 10 minutter. Du kan ikke lukke dette før det er ferdig.
clone-done-start = Start en økt her
clone-failed = Kunne ikke klone
clone-failed-unknown = Kunne ikke klone.
clone-failed-again = Velg et annet repo
clone-not-registered = Klonet repoet, men kunne ikke legge det til
clone-not-registered-unknown = Årsaken er ukjent.
clone-not-registered-again = Prøv å legge det til igjen

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Repoet ble kanskje ikke klonet
clone-lost-cloning-hub = Tilkoblingen til Gasho-serveren ble brutt under kloningen. Kloningen kan fortsatt pågå på arbeidsserveren.
clone-lost-cloning-server = Arbeidsserveren mistet tilkoblingen til Gasho-serveren under kloningen. Kloningen kan fortsatt pågå der.
clone-lost-cloning-hint = Denne mappen er på plass når kloningen er ferdig. { $register }
clone-lost-cloning-server-hint = Denne mappen er på plass når kloningen er ferdig. Vent til arbeidsserveren er tilkoblet igjen. { $register }
clone-lost-registering = Klonet repoet, men det ble kanskje ikke lagt til
clone-lost-registering-hub = Tilkoblingen til Gasho-serveren ble brutt mens repoet ble lagt til.
clone-lost-registering-server = Arbeidsserveren mistet tilkoblingen til Gasho-serveren mens repoet ble lagt til.
clone-lost-registering-hint = Ikke på listen i sidepanelet? { $register }
clone-lost-registering-server-hint = Fortsatt ikke på listen i sidepanelet etter at arbeidsserveren er tilkoblet igjen? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Mappen er opprettet: { $path }
clone-left-folder-not-made = Kunne ikke opprette mappen: { $why }
clone-left-cloned = Repoet er klonet til { $path }
clone-left-not-cloned = Kunne ikke klone: { $why }
clone-left-needs-trust = Claude Code spør om du stoler på mappen. Start økten på nytt for å svare.

## The panel that adds a repository, beside the worktrees' title

clone-add = Legg til repo
clone-add-search = Søk, eller skriv en bane som begynner med /
clone-add-from-github = Klon fra GitHub …
clone-add-offered = Repoer du kan legge til
clone-add-typed = Mappen du skrev
clone-add-unreadable = Repoer som ikke kan leses
clone-add-unregister = Fjern
clone-add-done = Lagt til
clone-add-start = Start økt
clone-add-registered = Allerede lagt til
clone-add-failed = Kunne ikke legge det til.
clone-add-refused = Legger til { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = Det finnes ingen arbeidsservere.
clone-add-none-connected = Ingen arbeidsserver er tilkoblet.
clone-add-server-offline = { $server } er frakoblet. Du kan legge til repoer når serveren er tilkoblet.
clone-add-server-old = gasho-daemon på { $server } er for gammel til å legge til repoer. Oppdater gasho-daemon.
clone-add-offers-old = gasho-daemon på { $server } er for gammel til å foreslå repoer. Oppdater gasho-daemon for å se forslag.
clone-add-no-match =
    Ingen repoer samsvarer.
    Skriv en bane som begynner med /, for å legge til en mappe som ikke står på listen.
clone-add-none-trusted =
    Det finnes ingen Git-repoer i mappene Claude Code stoler på.
    Skriv en bane som begynner med /, for å legge til en annen mappe.
clone-add-all-registered =
    Alle repoene som ble funnet, er lagt til.
    Skriv en bane som begynner med /, for å legge til en annen mappe.

## The sidebar's list while it is empty

clone-add-none-yet = Ingen repoer ennå.
clone-add-none-shown = Ingen repoer å vise.
