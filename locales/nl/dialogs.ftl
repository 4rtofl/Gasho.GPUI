# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-lost = De verbinding is verbroken, dus het resultaat is niet bekend. Verstuur het opnieuw als het niet is aangekomen.
dialogs-daemon-too-old = Werk gasho-daemon op { $name } bij naar 0.9.0 of later om dit te gebruiken.
dialogs-working-server = Werkserver
dialogs-sessions = { $count ->
    [one] { $count } sessie
   *[other] { $count } sessies
}
dialogs-rename-run = Naam wijzigen
dialogs-renaming = Naam wijzigen…
dialogs-not-renamed = Kon de naam niet wijzigen
dialogs-not-deleted = Verwijderen is niet gelukt
dialogs-not-removed = “{ $name }”: { $error }
dialogs-session-gone = Kon de sessie niet vinden

## Registering repositories

dialogs-repos-title = Repository’s beheren
dialogs-repos-note = De worktrees van een repository die je toevoegt, staan in de zijbalk, ook zonder gesprek in Gasho. Elke werkserver heeft zijn eigen repository’s.
dialogs-repos-no-server = Er zijn geen werkservers.
dialogs-repos-old = gasho-daemon op deze werkserver is te oud om repository’s toe te voegen. Werk gasho-daemon bij.
dialogs-repos-offline = De repository’s die je hebt toegevoegd, verschijnen hier zodra er verbinding is.
dialogs-repos-none = Er zijn geen repository’s toegevoegd.
dialogs-repos-worktrees = { $count ->
    [one] { $count } worktree
   *[other] { $count } worktrees
}
dialogs-repos-unregister = Weghalen
dialogs-repos-unregistering = Weghalen…
dialogs-repos-not-unregistered = Weghalen is niet gelukt.
dialogs-repos-offered = Repository’s om toe te voegen
dialogs-repos-search = Filteren op naam of pad van repository
dialogs-repos-no-match = Geen repository’s gevonden.
dialogs-repos-offers-old = gasho-daemon op deze werkserver is te oud om repository’s voor te stellen. Werk gasho-daemon bij om suggesties te zien.
dialogs-repos-none-trusted = Er zijn geen Git-repository’s in de mappen die Claude Code vertrouwt.
dialogs-repos-all-registered = Alle repository’s in de mappen die Claude Code vertrouwt, zijn al toegevoegd.
dialogs-repos-other-folder = Een map toevoegen die niet in de lijst staat (bij een worktree, of een map met worktrees, wordt de bijbehorende repository toegevoegd)
dialogs-repos-register = Toevoegen
dialogs-repos-not-absolute = Voer het absolute pad van de map in.
dialogs-repos-registered = Toegevoegd: { $path }
dialogs-repos-not-registered = Toevoegen is niet gelukt.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Deze repository weghalen?
dialogs-repo-unregister-does = Haalt { $name } uit de repository’s die op { $server } zijn toegevoegd. De mappen en bestanden worden niet verwijderd.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree met sessies ({ $sessions }) blijft daarna in de lijst staan.
   *[other] { $count } worktrees met sessies ({ $sessions }) blijven daarna in de lijst staan.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree zonder sessies verdwijnt uit de lijst.
   *[other] { $count } worktrees zonder sessies verdwijnen uit de lijst.
}
dialogs-repo-unregister-run = Weghalen
dialogs-repo-unregister-running = Weghalen…
dialogs-repo-unregister-failed = Kon de repository niet weghalen.

## Naming a worktree, and several at once

dialogs-worktree-name-note = De zijbalk toont deze naam in plaats van de branch, op elk apparaat. Wis de naam om de branch weer te tonen.
dialogs-worktree-name-clear = Naam wissen
dialogs-worktree-names-title = { $count ->
    [one] Naam van { $count } worktree wijzigen
   *[other] Namen van { $count } worktrees wijzigen
}
dialogs-worktree-names-note = Vervangt de gezochte tekst overal in de huidige namen (of in de branch, als er geen naam is).
dialogs-worktree-names-search = Zoeken naar
dialogs-worktree-names-replace = Vervangen door
dialogs-worktree-names-cleared = { $branch } (naam gewist)
dialogs-worktree-names-unchanged = Geen wijziging
dialogs-worktree-names-run = { $count ->
    [one] { $count } naam wijzigen
   *[other] { $count } namen wijzigen
}

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Deze worktree verwijderen?
dialogs-worktree-remove-does = Verwijdert de bestanden van de schijf (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Beëindigt de { $count } sessie erin en verwijdert de bestanden van de schijf (git worktree remove).
   *[other] Beëindigt de { $count } sessies erin en verwijdert de bestanden van de schijf (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Sluit Claude Code af in de { $count } sessie erin en verwijdert de bestanden van de schijf (git worktree remove).
   *[other] Sluit Claude Code af in de { $count } sessies erin en verwijdert de bestanden van de schijf (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }Sessies die nog bezig zijn, stoppen midden in hun werk.
dialogs-worktree-remove-kept = De gesprekken blijven bewaard op { $server }.
dialogs-worktree-remove-branch = Ook de lokale branch { $branch } verwijderen
dialogs-worktree-remove-forced = Wijzigingen weggooien en verwijderen
dialogs-worktree-no-branch = (geen)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } niet-gecommitte wijziging
   *[other] { $count } niet-gecommitte wijzigingen
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } niet-gepushte commit
   *[other] { $count } niet-gepushte commits
}
dialogs-worktree-kept = De worktree is niet verwijderd, want die bevat { $changes }. Bij verwijderen gaat dat verloren.
dialogs-worktree-removing = Wordt verwijderd.
dialogs-worktree-server-gone = De werkserver ervan staat niet meer in de lijst.
dialogs-worktree-remove-not-sent = De verbinding is verbroken voordat het verzoek om te verwijderen was verstuurd.
dialogs-bulk-remove-title = { $count ->
    [one] { $count } worktree verwijderen?
   *[other] { $count } worktrees verwijderen?
}
dialogs-bulk-remove-kept = De gesprekken blijven bewaard op hun werkservers.
dialogs-bulk-remove-left-out = Worktrees die niet worden verwijderd
dialogs-bulk-remove-branches = Ook hun lokale branches verwijderen
dialogs-bulk-remove-has = Bevat { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree is niet verwijderd, omdat die niet-gecommitte wijzigingen of niet-gepushte commits bevat. Bij verwijderen gaan die verloren.
   *[other] { $count } worktrees zijn niet verwijderd, omdat ze niet-gecommitte wijzigingen of niet-gepushte commits bevatten. Bij verwijderen gaan die verloren.
}
dialogs-bulk-remove-done = Verwijderd
dialogs-bulk-remove-run = { $count ->
    [one] { $count } worktree verwijderen
   *[other] { $count } worktrees verwijderen
}
dialogs-bulk-remove-running = Verwijderen… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = De gesprekken van deze worktree naar Gasho verplaatsen?
dialogs-end-outside-note = Sluit Claude Code af in deze gesprekken, die buiten Gasho zijn geopend (in Orca of een terminal).
dialogs-end-outside-working = Sluit Claude Code af in deze gesprekken, die buiten Gasho zijn geopend (in Orca of een terminal). Gesprekken die nog bezig zijn, stoppen midden in hun werk.
dialogs-end-outside-kept = De gesprekken blijven bewaard op { $server }. Wat je wilt voortzetten, kun je in Gasho heropenen via de eerdere gesprekken links van de tabbladen.
dialogs-end-outside-run = Claude Code afsluiten
dialogs-end-outside-running = Afsluiten…
dialogs-end-outside-failed = Kon Claude Code niet afsluiten
dialogs-end-outside-changed = De gesprekken, of hun status, zijn gewijzigd. Controleer de lijst en klik opnieuw op “Claude Code afsluiten”.
dialogs-end-outside-none-left = Er zijn geen sessies buiten Gasho meer om te beëindigen.
dialogs-end-outside-no-server = Kon de werkserver niet vinden.
dialogs-end-outside-offline = De werkserver is offline.
dialogs-end-outside-old = Deze werkserver kan geen sessies buiten Gasho beëindigen.

## Forking a session

dialogs-fork-title = Forken
dialogs-fork-note = Start in dezelfde map een nieuwe sessie met het gesprek tot nu toe. Je kunt de oorspronkelijke sessie blijven gebruiken.
dialogs-fork-name = Naam van de nieuwe sessie (ook zichtbaar in de officiële app)
dialogs-fork-name-codex = Naam van de nieuwe sessie (ook zichtbaar in Codex)
dialogs-fork-name-of = { $name } (fork)
dialogs-fork-name-empty = Voer een naam in.
dialogs-fork-name-long = De naam mag maximaal 60 tekens lang zijn.
dialogs-fork-name-control = De naam mag geen regeleinden of besturingstekens bevatten.
dialogs-fork-account-own = { $name } (hetzelfde als bij de oorspronkelijke sessie)
dialogs-fork-run = Forken
dialogs-fork-running = Starten…
dialogs-fork-failed = Kon de sessie niet forken.
dialogs-fork-opened = De fork is geopend.

## Renaming a session

dialogs-session-rename-claude = Wijzigt de naam in Gasho en de officiële app. Claude Code krijgt de naam door met /rename (als Claude Code bezig is, pas als het werk voltooid is).
dialogs-session-rename-codex = Wijzigt de naam in Gasho en Codex.
dialogs-session-rename-antigravity = Wijzigt de naam in Gasho. De titel van het gesprek in Antigravity blijft hetzelfde.
dialogs-session-rename-qwen = Wijzigt de naam in Gasho. De titel van het gesprek in Qwen Code blijft hetzelfde.
dialogs-session-renamed = De naam is gewijzigd.
dialogs-session-not-renamed = Kon de naam niet wijzigen.

## Deleting a session

dialogs-session-remove-title = Deze sessie verwijderen?
dialogs-session-remove-does = Haalt “{ $name }” uit de lijst van Gasho.
dialogs-session-remove-does-claude = Sluit Claude Code af in “{ $name }” en haalt de sessie uit de lijst van Gasho.
dialogs-session-remove-stops = { " " }De sessie stopt midden in het werk.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } wachtend bericht wordt niet verstuurd.
   *[other] { " " }{ $count } wachtende berichten worden niet verstuurd.
}
dialogs-session-remove-kept = Het gesprek blijft bewaard op { $server }. Je kunt het heropenen via de eerdere gesprekken links van de tabbladen.
dialogs-session-remove-kept-terminal = Het gesprek blijft bewaard op { $server }. Je kunt het heropenen met { $command } in een terminal.
dialogs-session-remove-kept-codex = Het gesprek blijft bewaard in Codex. Je kunt het openen met codex resume op { $server }.
dialogs-session-remove-kept-agent = Het gesprek blijft bewaard in { $agent } op { $server }. Je kunt het heropenen via de eerdere gesprekken links van de tabbladen (zonder de afbeeldingen die je hebt verstuurd).

## The menus a right click opens

dialogs-menu-rename = Naam wijzigen…
dialogs-menu-delete = Verwijderen…
dialogs-menu-unregister = Weghalen…
dialogs-menu-unregister-named = { $name } weghalen…
dialogs-menu-worktrees = { $count ->
    [one] { $count } worktree geselecteerd
   *[other] { $count } worktrees geselecteerd
}
dialogs-menu-worktrees-kept = Geen van de geselecteerde worktrees kan worden verwijderd.
dialogs-menu-fork = Forken…
dialogs-menu-pin = Tabblad vastzetten
dialogs-menu-unpin = Tabblad losmaken
dialogs-menu-account-add = Toevoegen aan { $server }
dialogs-menu-account-add-old = Beschikbaar na update van gasho-daemon
dialogs-menu-account-default = Als standaard voor { $provider }
dialogs-menu-account-cvp = CVP ingeschakeld
dialogs-menu-account-remove = Verwijderen…
dialogs-menu-account-logout = Uitloggen…
