# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Nieuwe sessie starten
clone-launch-note = Start een sessie op een werkserver. Je kunt er vanuit Gasho in typen.
clone-launch-note-claude = Start { $command } op een werkserver. Je kunt er vanuit Gasho in typen en de sessie ook vanuit de officiële app gebruiken.
clone-launch-no-server = Geen enkele werkserver kan een sessie starten. Je hebt een verbonden werkserver nodig die terminals voor sessies kan openen (zie de regel over terminals in gasho-daemon doctor).
clone-launch-server = Werkserver
clone-launch-name = Naam (optioneel)
clone-launch-name-claude = Naam (optioneel, zichtbaar in officiële app)
clone-launch-name-by-codex = Indien leeg kiest Codex de naam
clone-launch-name-by-message = Indien leeg: het eerste bericht
clone-launch-name-example = Voorbeeld: Onderzoek Bobert
clone-launch-agent = Agent
clone-launch-account-default = { $name } (standaard)
clone-launch-other-folder = Andere map invoeren…
clone-launch-folder-example = /home/rg/repos/… (absoluut pad)
clone-launch-folders-note = De lijst bevat de mappen die Claude Code vertrouwt en hun bovenliggende mappen. Vertrouwt Claude Code een map nog niet, dan wordt eerst gevraagd of je die wilt vertrouwen, voordat de sessie daar start.
clone-launch-folders-note-old = De lijst bevat de mappen die Claude Code al vertrouwt. Wil je een andere map gebruiken, start daar dan één keer claude in een terminal en vertrouw de map.
clone-launch-start = Starten
clone-launch-starting = Starten… (maximaal 30 seconden)
clone-launch-started = De sessie is gestart.
clone-launch-open = Sessie openen

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Werk gasho-daemon op { $server } bij naar 0.10.0 of later om mappen te maken en repository’s te klonen.
clone-launch-new-folder = Nieuwe map
clone-launch-from-github = Klonen vanaf GitHub
clone-launch-new-folder-name = Naam van de map die in de gekozen map wordt gemaakt
clone-launch-make = Maken
clone-launch-making = Maken…
clone-launch-made = De map is gemaakt en gekozen
clone-launch-not-made = Kon de map niet maken.
clone-launch-repo = Repository (owner/name of een GitHub-URL)
clone-launch-repo-example = Voorbeeld: owner/repo
clone-launch-clone-name = Mapnaam (optioneel; indien leeg de naam van de repository)
clone-launch-clone-name-empty = Voer een naam in voor de map waarin je kloont.
clone-launch-clone-note = Voert { $command } uit met de GitHub CLI op { $server }. gh moet ingelogd zijn. Bij grote repository’s duurt dit een paar minuten.
clone-launch-clone = Klonen
clone-launch-cloning = Klonen…
clone-launch-cloned = { $repo } is gekloond
clone-launch-pick-made = Deze map gebruiken

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code vertrouwt deze map nog niet
clone-trust-note = Als je de map vertrouwt, kan Claude Code de bestanden erin lezen en schrijven en opdrachten uitvoeren. Ook de instellingen in de map worden gebruikt (zoals de toestemmingen en hooks in .claude/settings.json). Vertrouw alleen wat je zelf hebt gemaakt en repository’s die je goed kent. Claude Code onthoudt je keuze en vraagt het niet opnieuw.
clone-trust-warnings = Waarschuwingen van Claude Code
clone-trust-mcp = Als er MCP-servers in de .mcp.json van de map staan, schakelt Gasho ze niet in (de sessie start met die servers uitgeschakeld).
clone-trust-start = Vertrouwen en starten

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Voer een mapnaam in.
clone-folder-name-spaces = De mapnaam mag niet met een spatie beginnen of eindigen.
clone-folder-name-reserved = Deze naam kan niet worden gebruikt.
clone-folder-name-slash = Een mapnaam mag geen / bevatten.
clone-folder-name-control = Een mapnaam mag geen regeleinden of besturingstekens bevatten.
clone-folder-name-dash = De naam mag niet met “-” beginnen.
clone-folder-name-long = De mapnaam is te lang.
clone-repo-empty = Voer een repository in om te klonen.
clone-repo-long = De naam of URL van de repository is te lang.
clone-repo-form = Voer de repository in als “owner/name” of als GitHub-URL.
clone-parent-empty = Voer een map in om in te klonen.
clone-parent-not-absolute = Voer het absolute pad in van de map om in te klonen.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Repository om te klonen (owner/name of URL)
clone-search-place = Zoek een map of typ een pad dat met / begint
clone-search-name = Mapnaam
clone-step-repo = Repository
clone-step-place = Locatie
clone-step-name = Naam
clone-step-clone = Klonen
clone-status-cloning = Bezig met klonen
clone-status-registering = Toevoegen aan de zijbalk
clone-status-done = Voltooid
clone-status-not-registered = Toevoegen is niet gelukt

## Its list where no working server can clone

clone-no-server = Geen enkele werkserver kan klonen
clone-no-server-note = Je hebt een verbonden werkserver nodig met gasho-daemon 0.10.0 of later.
clone-servers = Werkservers
clone-server-old = gasho-daemon is ouder dan 0.10.0

## Its list of the repositories

clone-repos-mine = Je repository’s op GitHub
clone-repos-loading = Laden
clone-repos-matching = Gevonden repository’s
clone-repos-no-match = Geen repository’s gevonden. Typ owner/name of een URL om die rechtstreeks te klonen.
clone-repos-failed = Kon je repository’s niet ophalen
clone-repos-failed-hint = Typ owner/name of een URL om die rechtstreeks te klonen.
clone-repo-typed = Kloont precies wat je hebt getypt

## Its list of the folders to clone into

clone-place-typed = Getypte map
clone-place-repos = { $count ->
    [one] Bevat { $count } repository die je hebt toegevoegd
   *[other] Bevat { $count } repository’s die je hebt toegevoegd
}
clone-place-holder = { $count ->
    [one] Bevat { $count } vertrouwde map
   *[other] Bevat { $count } vertrouwde mappen
}
clone-place-trusted = Vertrouwd door Claude Code
clone-place-no-match = Geen mappen gevonden. Typ een pad dat met / begint om in die map te klonen.
clone-place-server-offline = Offline, dus klonen kan nu niet
clone-place-server-old = Klonen kan nu niet: gasho-daemon is ouder dan 0.10.0

## Its folder's name

clone-name-at = Klonen naar
clone-name-does = Kloont { $repo } naar { $server }
clone-name-taken = Deze map bestaat al. Gebruik een andere naam.
clone-name-server-offline = Op { $server } kan nu niet worden gekloond, omdat die offline is. Kies een andere locatie.
clone-name-server-old = Op { $server } kan nu niet worden gekloond, omdat de gasho-daemon daar ouder is dan 0.10.0. Kies een andere locatie.

## The clone as it goes, and how it ended

clone-stage-register = Toevoegen aan de zijbalk
clone-stage-wait = Bij grote repository’s kan dit tot 10 minuten duren. Je kunt dit pas sluiten als het voltooid is.
clone-done-start = Hier een sessie starten
clone-failed = Klonen is niet gelukt
clone-failed-unknown = Klonen is niet gelukt.
clone-failed-again = Andere repository kiezen
clone-not-registered = Gekloond, maar toevoegen is niet gelukt
clone-not-registered-unknown = De reden is niet bekend.
clone-not-registered-again = Opnieuw toevoegen

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Onduidelijk of het klonen is gelukt
clone-lost-cloning-hub = De verbinding met de Gasho-server is tijdens het klonen verbroken. Op de werkserver gaat het klonen misschien nog door.
clone-lost-cloning-server = De werkserver heeft tijdens het klonen de verbinding met de Gasho-server verloren. Het klonen gaat daar misschien nog door.
clone-lost-cloning-hint = Deze map is er zodra het klonen voltooid is. { $register }
clone-lost-cloning-server-hint = Deze map is er zodra het klonen voltooid is. Wacht tot de werkserver weer verbonden is. { $register }
clone-lost-registering = Gekloond, maar onduidelijk of het is toegevoegd
clone-lost-registering-hub = De verbinding met de Gasho-server is tijdens het toevoegen verbroken.
clone-lost-registering-server = De werkserver heeft tijdens het toevoegen de verbinding met de Gasho-server verloren.
clone-lost-registering-hint = Staat de map niet in de lijst in de zijbalk? { $register }
clone-lost-registering-server-hint = Staat de map nog steeds niet in de lijst in de zijbalk als de werkserver weer verbonden is? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Map gemaakt: { $path }
clone-left-folder-not-made = Kon de map niet maken: { $why }
clone-left-cloned = Gekloond naar { $path }
clone-left-not-cloned = Klonen mislukt: { $why }
clone-left-needs-trust = Claude Code vraagt of je de map vertrouwt. Start de sessie opnieuw om te antwoorden.

## The panel that adds a repository, beside the worktrees' title

clone-add = Repository toevoegen
clone-add-search = Zoek of typ een pad dat met / begint
clone-add-from-github = Klonen vanaf GitHub…
clone-add-offered = Repository’s om toe te voegen
clone-add-typed = Getypte map
clone-add-unreadable = Repository’s die niet leesbaar zijn
clone-add-unregister = Weghalen
clone-add-done = Toegevoegd
clone-add-start = Sessie starten
clone-add-registered = Al toegevoegd
clone-add-failed = Toevoegen is niet gelukt.
clone-add-refused = { $name } toevoegen: { $why }

## What the panel says in place of repositories

clone-add-no-server = Er zijn geen werkservers.
clone-add-none-connected = Er is geen werkserver verbonden.
clone-add-server-offline = { $server } is offline. Je kunt repository’s toevoegen zodra die verbonden is.
clone-add-server-old = gasho-daemon op { $server } is te oud om repository’s toe te voegen. Werk gasho-daemon bij.
clone-add-offers-old = gasho-daemon op { $server } is te oud om repository’s voor te stellen. Werk gasho-daemon bij om suggesties te zien.
clone-add-no-match =
    Geen repository’s gevonden.
    Typ een pad dat met / begint om een map toe te voegen die niet in de lijst staat.
clone-add-none-trusted =
    Er zijn geen Git-repository’s in de mappen die Claude Code vertrouwt.
    Typ een pad dat met / begint om een andere map toe te voegen.
clone-add-all-registered =
    Alle gevonden repository’s zijn al toegevoegd.
    Typ een pad dat met / begint om een andere map toe te voegen.

## The sidebar's list while it is empty

clone-add-none-yet = Nog geen repository’s.
clone-add-none-shown = Geen repository’s om te tonen.
