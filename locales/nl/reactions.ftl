# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automatiseringen
reactions-automations-list = Alle automatiseringen
reactions-automations-none = Er zijn geen automatiseringen. Vraag er in een sessie om, bijvoorbeeld met “Voer /auto-review-triage uit als een PR een review krijgt.”
reactions-with-chrome = Met Chrome
reactions-with-chrome-tip = Gestarte sessies hebben Claude in Chrome
reactions-draft = Concept (wat er gebeurt en wanneer staat nog niet vast)
reactions-conditions = Voorwaarden: { $conditions }
reactions-folder-undecided = Staat nog niet vast
reactions-prompt = Prompt
reactions-working-server = Werkserver
reactions-last-run = Laatste run
reactions-never-ran = Nog nooit

## The list of the Reactions

reactions-new = Nieuwe Reaction
reactions-group-draft = Concepten
reactions-group-enabled = Actief
reactions-group-paused = Gepauzeerd
reactions-enabled = Actief
reactions-paused = Gepauzeerd
reactions-none-yet = Nog geen Reactions
reactions-none-yet-how = Kies een emoji en een naam om er een te maken. Daarna bepaal je in het gesprek ervan wat de Reaction doet en wanneer.
reactions-older-daemon = gasho-daemon is verouderd op { $names }, dus de automatiseringen daar worden hier niet getoond. Werk gasho-daemon bij om ze als Reactions te zien.

## A Reaction and its conversation

reactions-not-found = Deze Reaction is niet te vinden. De Reaction is verwijderd of de werkserver ervan is offline.
reactions-chat-preparing = Het gesprek wordt voorbereid…
reactions-chat-failed = Kon het gesprek niet voorbereiden.
reactions-offline = { $server } is offline. Zodra de verbinding er weer is, kun je het gesprek voortzetten.
reactions-intro-draft = Bepaal in dit gesprek wat de Reaction doet en wanneer. Schrijf bijvoorbeeld “Als een review wijzigingen vraagt in een PR in 4rtofl/Gasho.Epic, voer dan /auto-review-triage uit in de worktree ervan.”
reactions-intro = In dit gesprek kun je de gebeurtenis, de voorwaarden en de prompt wijzigen of de Reaction pauzeren. Elke keer dat de Reaction wordt uitgevoerd, verschijnt het resultaat hier.
reactions-pause = Pauzeren
reactions-resume = Hervatten
reactions-resume-undecided = Je kunt dit inschakelen zodra vaststaat wat er gebeurt en wanneer
reactions-run-now = Nu uitvoeren
reactions-run-undecided = Je kunt dit uitvoeren zodra vaststaat wat er gebeurt en wanneer
reactions-run-needs-pr = Deze Reaction draait in de worktree van de branch van een PR en kan nu niet zonder PR worden uitgevoerd
reactions-run-needs-session = Deze Reaction draait in de map van een gestopte sessie en kan nu niet zonder zo’n sessie worden uitgevoerd
reactions-edit = Naam en emoji wijzigen
reactions-delete-note = Verwijdert ook het gesprek.

## Its dialog

reactions-new-note = Kies de emoji en naam voor de zijbalk en de lijst. Als de Reaction is gemaakt, bepaal je in het gesprek ervan wat er gebeurt en wanneer.
reactions-edit-note = Wijzig de emoji en naam die in de zijbalk en de lijst staan.
reactions-emoji = Emoji als pictogram
reactions-no-emoji = Geen emoji (de initialen van de naam)
reactions-create = Maken
reactions-creating = Maken…
reactions-name-empty = Voer een naam in.
reactions-name-long = Namen mogen maximaal { $max } tekens lang zijn.
reactions-name-taken = Deze werkserver heeft al een Reaction met die naam.
reactions-not-created = Maken is niet gelukt.
reactions-not-run = Uitvoeren is niet gelukt.

## What starts it (src/automation.rs)

reactions-when-review = Als een PR in { $repo } een review krijgt
reactions-when-checks = Als CI klaar is voor een PR in { $repo }
reactions-when-comment-issue = Als een issue in { $repo } een opmerking krijgt
reactions-when-comment-pr = Als een PR in { $repo } een opmerking krijgt
reactions-when-comment = Als een issue of PR in { $repo } een opmerking krijgt
reactions-when-review-request = Als een review wordt gevraagd voor een PR in { $repo }
reactions-when-days = Elke { $days } om { $time }
reactions-when-every-day = Elke dag om { $time }
reactions-when-stopped-question = Als een sessie stopt met een vraag
reactions-when-stopped-ended = Als een sessie een beurt voltooit
reactions-when-stopped-either = Als een sessie stopt met een vraag of een beurt voltooit
reactions-when-stopped = Als een sessie stopt
reactions-when-unknown = Een trigger die deze versie van Gasho niet kan lezen
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = De worktree van de branch van de PR
reactions-folder-of-stopped = De map van de gestopte sessie

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = review door { $author }
reactions-if-approved = goedgekeurd
reactions-if-changes-requested = wijzigingen gevraagd
reactions-if-commented = opmerking geplaatst
reactions-if-verdict = oordeel is { $state }
reactions-if-body = tekst bevat “{ $body }”
reactions-if-success = checks geslaagd
reactions-if-failure = checks mislukt
reactions-if-result = resultaat is { $state }
reactions-if-comment-by = opmerking van { $author }
reactions-requested-of = gevraagd aan { $reviewer }
reactions-requested-of-me = gevraagd aan jou
reactions-pr-of = PR van { $author }
reactions-if-session-in = sessie in { $folder }
reactions-if-question = vraag bevat “{ $body }”
reactions-if-last-reply = laatste antwoord bevat “{ $body }”
reactions-if-question-or-reply = vraag of laatste antwoord bevat “{ $body }”

## The event that ran it

reactions-event-review = Review
reactions-event-checks = CI klaar
reactions-event-comment = Opmerking
reactions-event-review-request = Reviewverzoek
reactions-event-question = Vraag van een sessie
reactions-event-turn-ended = Beurt voltooid
reactions-event-stopped = Sessie gestopt
reactions-event-schedule = Schema: { $time }
reactions-event-manual = Handmatig uitgevoerd
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = goedgekeurd
reactions-verdict-changes-requested = wijzigingen gevraagd
reactions-verdict-commented = opmerking geplaatst
reactions-result-success = geslaagd
reactions-result-failure = mislukt

## What came of a run

reactions-skipped-no-worktree = Overgeslagen, want er is geen worktree
reactions-skipped-daily-limit = Overgeslagen, want de daglimiet is bereikt
reactions-not-started = Starten is niet gelukt
reactions-running = Bezig
reactions-no-reply = Geen antwoordtekst
reactions-open-session = Sessie openen
reactions-session-ended = Sessie beëindigd

## The records of the runs

reactions-history = Geschiedenis
reactions-history-note = Wat Reactions elke keer hebben gedaan
reactions-filter-automations = Filteren op naam of gebeurtenis
reactions-filter = Filteren op naam of gebeurtenis
reactions-runs = { $count ->
    [one] { $count } run
   *[other] { $count } runs
}
reactions-no-runs = Nog geen runs.
reactions-runs-shown = { $shown } van { $total } getoond
reactions-runs-more = Nog { $count } tonen
reactions-column-time = Tijd
reactions-column-automation = Automatisering
reactions-column-event = Gebeurtenis
reactions-column-result = Resultaat
reactions-sort-none = Sorteren: standaardvolgorde
reactions-sort-time = Sorteren: tijd
reactions-sort-automation = Sorteren: automatisering
reactions-sort-reaction = Sorteren: Reaction
reactions-name-deleted = { $name } (verwijderd)
reactions-history-not-loaded = Kon de geschiedenis niet laden.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Gebeurtenis:{ " " }
reactions-post-skipped = Overgeslagen
reactions-post-done = Voltooid
reactions-post-working = Bezig…
reactions-post-no-reply = Er is geen antwoordtekst.
