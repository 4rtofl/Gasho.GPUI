# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automatiseringer
reactions-automations-list = Alle automatiseringer
reactions-automations-none = Det finnes ingen automatiseringer. Du lager en ved å be om den i en økt, for eksempel «Når en PR får en gjennomgang, kjør /auto-review-triage».
reactions-with-chrome = Med Chrome
reactions-with-chrome-tip = Øktene den starter, har Claude in Chrome
reactions-draft = Utkast (hva den gjør og når, er ikke bestemt ennå)
reactions-conditions = Betingelser: { $conditions }
reactions-folder-undecided = Ikke bestemt ennå
reactions-prompt = Prompt
reactions-working-server = Arbeidsserver
reactions-last-run = Sist kjørt
reactions-never-ran = Aldri

## The list of the Reactions

reactions-new = Ny Reaction
reactions-group-draft = Utkast
reactions-group-enabled = Aktive
reactions-group-paused = På pause
reactions-enabled = Aktiv
reactions-paused = På pause
reactions-none-yet = Ingen Reactions ennå
reactions-none-yet-how = Velg en emoji og et navn for å opprette en, og bestem så i samtalen hva den gjør og når.
reactions-older-daemon = gasho-daemon er utdatert på { $names }, så automatiseringene der vises ikke her. Oppdater den for å se dem som Reactions.

## A Reaction and its conversation

reactions-not-found = Fant ikke denne Reaction-en. Den er slettet, eller arbeidsserveren er frakoblet.
reactions-chat-preparing = Klargjør samtalen …
reactions-chat-failed = Kunne ikke klargjøre samtalen.
reactions-offline = { $server } er frakoblet. Du kan fortsette samtalen der du slapp når serveren er tilbake.
reactions-intro-draft = Bestem i denne samtalen hva den gjør og når. Skriv for eksempel «Når en gjennomgang ber om endringer i en PR i 4rtofl/Gasho.Epic, kjør /auto-review-triage i worktreet til PR-en».
reactions-intro = I denne samtalen kan du endre hendelsen, betingelsene og prompten, eller sette den på pause. Det den gjorde, legges ut her hver gang den kjører.
reactions-pause = Sett på pause
reactions-resume = Gjenoppta
reactions-resume-undecided = Du kan slå den på når det er bestemt hva den gjør og når
reactions-run-now = Kjør nå
reactions-run-undecided = Du kan kjøre den når det er bestemt hva den gjør og når
reactions-run-needs-pr = Denne Reaction-en kjører i worktreet for grenen til en PR, så den kan ikke kjøre nå uten en PR
reactions-run-needs-session = Denne Reaction-en kjører i mappen til en økt som har stoppet, så den kan ikke kjøre nå uten en slik økt
reactions-edit = Endre navn og emoji
reactions-delete-note = Sletter også samtalen.

## Its dialog

reactions-new-note = Velg emojien og navnet som vises i sidepanelet og på listen. Når den er opprettet, bestemmer du i samtalen hva den gjør og når.
reactions-edit-note = Endre emojien og navnet som vises i sidepanelet og på listen.
reactions-emoji = Emoji som ikon
reactions-no-emoji = Ingen emoji (forbokstavene i navnet)
reactions-create = Opprett
reactions-creating = Oppretter …
reactions-name-empty = Skriv inn et navn.
reactions-name-long = Navn kan ha opptil { $max } tegn.
reactions-name-taken = Denne arbeidsserveren har allerede en Reaction med det navnet.
reactions-not-created = Kunne ikke opprette den.
reactions-not-run = Kunne ikke kjøre den.

## What starts it (src/automation.rs)

reactions-when-review = Når en PR i { $repo } får en gjennomgang
reactions-when-checks = Når CI er ferdig for en PR i { $repo }
reactions-when-comment-issue = Når en issue i { $repo } får en kommentar
reactions-when-comment-pr = Når en PR i { $repo } får en kommentar
reactions-when-comment = Når en issue eller PR i { $repo } får en kommentar
reactions-when-review-request = Når noen ber om gjennomgang av en PR i { $repo }
reactions-when-days = Hver { $days } kl. { $time }
reactions-when-every-day = Hver dag kl. { $time }
reactions-when-stopped-question = Når en økt stopper med et spørsmål
reactions-when-stopped-ended = Når en økt er ferdig med runden sin
reactions-when-stopped-either = Når en økt stopper med et spørsmål eller er ferdig med runden sin
reactions-when-stopped = Når en økt stopper
reactions-when-unknown = En utløser denne versjonen av Gasho ikke kan lese
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = Worktreet for grenen til PR-en
reactions-folder-of-stopped = Mappen til økten som stoppet

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = gjennomgått av { $author }
reactions-if-approved = godkjent
reactions-if-changes-requested = ber om endringer
reactions-if-commented = kommentert
reactions-if-verdict = vurderingen er { $state }
reactions-if-body = teksten inneholder «{ $body }»
reactions-if-success = sjekkene er bestått
reactions-if-failure = sjekkene mislyktes
reactions-if-result = resultatet er { $state }
reactions-if-comment-by = kommentar av { $author }
reactions-requested-of = forespurt: { $reviewer }
reactions-requested-of-me = forespurt: deg
reactions-pr-of = PR av { $author }
reactions-if-session-in = økt i { $folder }
reactions-if-question = spørsmålet inneholder «{ $body }»
reactions-if-last-reply = det siste svaret inneholder «{ $body }»
reactions-if-question-or-reply = spørsmålet eller det siste svaret inneholder «{ $body }»

## The event that ran it

reactions-event-review = Gjennomgang
reactions-event-checks = CI ferdig
reactions-event-comment = Kommentar
reactions-event-review-request = Forespørsel om gjennomgang
reactions-event-question = Spørsmål fra en økt
reactions-event-turn-ended = Runde ferdig
reactions-event-stopped = Økten stoppet
reactions-event-schedule = Tidsplan: { $time }
reactions-event-manual = Kjørt manuelt
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = godkjent
reactions-verdict-changes-requested = ber om endringer
reactions-verdict-commented = kommentert
reactions-result-success = bestått
reactions-result-failure = mislyktes

## What came of a run

reactions-skipped-no-worktree = Hoppet over fordi det ikke finnes noe worktree
reactions-skipped-daily-limit = Hoppet over fordi dagsgrensen er nådd
reactions-not-started = Kunne ikke starte
reactions-running = Kjører
reactions-no-reply = Ingen svartekst
reactions-open-session = Åpne økten
reactions-session-ended = Økten er avsluttet

## The records of the runs

reactions-history = Historikk
reactions-history-note = Hva Reactions gjorde hver gang de kjørte
reactions-filter-automations = Filtrer på navn eller hendelse
reactions-filter = Filtrer på navn eller hendelse
reactions-runs = { $count ->
    [one] { $count } kjøring
   *[other] { $count } kjøringer
}
reactions-no-runs = Ingen kjøringer ennå.
reactions-runs-shown = Viser { $shown } av { $total }
reactions-runs-more = Vis { $count } til
reactions-column-time = Tid
reactions-column-automation = Automatisering
reactions-column-event = Hendelse
reactions-column-result = Resultat
reactions-sort-none = Sorter: Standardrekkefølge
reactions-sort-time = Sorter: Tid
reactions-sort-automation = Sorter: Automatisering
reactions-sort-reaction = Sorter: Reaction
reactions-name-deleted = { $name } (slettet)
reactions-history-not-loaded = Kunne ikke laste inn historikken.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Hendelse:{ " " }
reactions-post-skipped = Hoppet over
reactions-post-done = Ferdig
reactions-post-working = Jobber …
reactions-post-no-reply = Det finnes ingen svartekst.
