# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automatiseringer
reactions-automations-list = Alle automatiseringer
reactions-automations-none = Der er ingen automatiseringer. Bed om en i en session for at oprette den, f.eks. “Når en PR får et review, så kør /auto-review-triage.”
reactions-with-chrome = Med Chrome
reactions-with-chrome-tip = De sessioner, den starter, har Claude in Chrome
reactions-draft = Kladde (hvad den gør og hvornår, er ikke bestemt endnu)
reactions-conditions = Betingelser: { $conditions }
reactions-folder-undecided = Ikke bestemt endnu
reactions-prompt = Prompt
reactions-working-server = Arbejdsserver
reactions-last-run = Sidst kørt
reactions-never-ran = Aldrig

## The list of the Reactions

reactions-new = Ny Reaction
reactions-group-draft = Kladder
reactions-group-enabled = Aktive
reactions-group-paused = På pause
reactions-enabled = Aktiv
reactions-paused = På pause
reactions-none-yet = Ingen Reactions endnu
reactions-none-yet-how = Vælg en emoji og et navn for at oprette en, og bestem så i dens samtale, hvad den gør og hvornår.
reactions-older-daemon = gasho-daemon er forældet på { $names }, så automatiseringerne der vises ikke her. Opdater den for at se dem som Reactions.

## A Reaction and its conversation

reactions-not-found = Denne Reaction blev ikke fundet. Enten er den slettet, eller også er dens arbejdsserver offline.
reactions-chat-preparing = Gør samtalen klar…
reactions-chat-failed = Kunne ikke gøre samtalen klar.
reactions-offline = { $server } er offline. Du kan fortsætte samtalen, når der er forbindelse igen.
reactions-intro-draft = Bestem i denne samtale, hvad den gør og hvornår. Skriv f.eks. “Når et review beder om ændringer i en PR i 4rtofl/Gasho.Epic, så kør /auto-review-triage i dens worktree.”
reactions-intro = I denne samtale kan du ændre dens hændelse, betingelser og prompt eller sætte den på pause. Det, den gjorde, bliver slået op her, hver gang den har kørt.
reactions-pause = Sæt på pause
reactions-resume = Genoptag
reactions-resume-undecided = Du kan slå den til, når det er bestemt, hvad den gør og hvornår
reactions-run-now = Kør nu
reactions-run-undecided = Du kan køre den, når det er bestemt, hvad den gør og hvornår
reactions-run-needs-pr = Denne Reaction kører i det worktree, der hører til en PR’s branch, så den kan ikke køre nu uden en PR
reactions-run-needs-session = Denne Reaction kører i mappen for en session, der er stoppet, så den kan ikke køre nu uden sådan en session
reactions-edit = Skift navn og emoji
reactions-delete-note = Sletter også dens samtale.

## Its dialog

reactions-new-note = Vælg den emoji og det navn, der vises i sidepanelet og på listen. Når den er oprettet, bestemmer du i dens samtale, hvad den gør og hvornår.
reactions-edit-note = Skift den emoji og det navn, der vises i sidepanelet og på listen.
reactions-emoji = Ikonets emoji
reactions-no-emoji = Ingen emoji (navnets initialer)
reactions-create = Opret
reactions-creating = Opretter…
reactions-name-empty = Angiv et navn.
reactions-name-long = Navnet må højst være på { $max } tegn.
reactions-name-taken = Denne arbejdsserver har allerede en Reaction med det navn.
reactions-not-created = Kunne ikke oprette den.
reactions-not-run = Kunne ikke køre den.

## What starts it (src/automation.rs)

reactions-when-review = Når en PR i { $repo } får et review
reactions-when-checks = Når CI er færdig på en PR i { $repo }
reactions-when-comment-issue = Når et issue i { $repo } får en kommentar
reactions-when-comment-pr = Når en PR i { $repo } får en kommentar
reactions-when-comment = Når et issue eller en PR i { $repo } får en kommentar
reactions-when-review-request = Når der bliver bedt om et review af en PR i { $repo }
reactions-when-days = Hver { $days } kl. { $time }
reactions-when-every-day = Hver dag kl. { $time }
reactions-when-stopped-question = Når en session stopper med et spørgsmål
reactions-when-stopped-ended = Når en session afslutter sin runde
reactions-when-stopped-either = Når en session stopper med et spørgsmål eller afslutter sin runde
reactions-when-stopped = Når en session stopper
reactions-when-unknown = En udløser, som denne version af Gasho ikke kan læse
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = PR-branchens worktree
reactions-folder-of-stopped = Mappen for den session, der stoppede

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = review fra { $author }
reactions-if-approved = godkendt
reactions-if-changes-requested = ændringer ønsket
reactions-if-commented = kommenteret
reactions-if-verdict = afgørelsen er { $state }
reactions-if-body = teksten indeholder “{ $body }”
reactions-if-success = tjek bestået
reactions-if-failure = tjek ikke bestået
reactions-if-result = resultatet er { $state }
reactions-if-comment-by = kommentar fra { $author }
reactions-requested-of = anmodning til { $reviewer }
reactions-requested-of-me = anmodning til dig
reactions-pr-of = PR fra { $author }
reactions-if-session-in = session i { $folder }
reactions-if-question = spørgsmålet indeholder “{ $body }”
reactions-if-last-reply = det sidste svar indeholder “{ $body }”
reactions-if-question-or-reply = spørgsmålet eller det sidste svar indeholder “{ $body }”

## The event that ran it

reactions-event-review = Review
reactions-event-checks = CI færdig
reactions-event-comment = Kommentar
reactions-event-review-request = Anmodning om review
reactions-event-question = Spørgsmål fra en session
reactions-event-turn-ended = Runde færdig
reactions-event-stopped = Session stoppet
reactions-event-schedule = Tidsplan: { $time }
reactions-event-manual = Kørt manuelt
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = godkendt
reactions-verdict-changes-requested = ændringer ønsket
reactions-verdict-commented = kommenteret
reactions-result-success = bestået
reactions-result-failure = ikke bestået

## What came of a run

reactions-skipped-no-worktree = Sprunget over, fordi der ikke er noget worktree
reactions-skipped-daily-limit = Sprunget over, fordi dagens grænse er nået
reactions-not-started = Kunne ikke starte
reactions-running = Kører
reactions-no-reply = Ingen svartekst
reactions-open-session = Åbn session
reactions-session-ended = Afsluttet session

## The records of the runs

reactions-history = Historik
reactions-history-note = Hvad Reactions gjorde, hver gang de kørte
reactions-filter-automations = Filtrer efter navn eller hændelse
reactions-filter = Filtrer efter navn eller hændelse
reactions-runs = { $count ->
    [one] { $count } kørsel
   *[other] { $count } kørsler
}
reactions-no-runs = Ingen kørsler endnu.
reactions-runs-shown = Viser { $shown } af { $total }
reactions-runs-more = Vis { $count } til
reactions-column-time = Tidspunkt
reactions-column-automation = Automatisering
reactions-column-event = Hændelse
reactions-column-result = Resultat
reactions-sort-none = Sortering: Standard
reactions-sort-time = Sortering: Tidspunkt
reactions-sort-automation = Sortering: Automatisering
reactions-sort-reaction = Sortering: Reaction
reactions-name-deleted = { $name } (slettet)
reactions-history-not-loaded = Kunne ikke indlæse historikken.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Hændelse:{ " " }
reactions-post-skipped = Sprunget over
reactions-post-done = Færdig
reactions-post-working = Arbejder…
reactions-post-no-reply = Der er ingen svartekst.
