# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automatiseringar
reactions-automations-list = Alla automatiseringar
reactions-automations-none = Det finns inga automatiseringar. Skapa en genom att be om den i en session, till exempel: ”När en PR granskas, kör /auto-review-triage.”
reactions-with-chrome = Med Chrome
reactions-with-chrome-tip = Sessionerna den startar har Claude in Chrome
reactions-draft = Utkast (vad som ska göras och när är inte bestämt än)
reactions-conditions = Villkor: { $conditions }
reactions-folder-undecided = Inte bestämt än
reactions-prompt = Prompt
reactions-working-server = Arbetsserver
reactions-last-run = Senast körd
reactions-never-ran = Aldrig

## The list of the Reactions

reactions-new = Ny Reaction
reactions-group-draft = Utkast
reactions-group-enabled = Aktiva
reactions-group-paused = Pausade
reactions-enabled = Aktiv
reactions-paused = Pausad
reactions-none-yet = Inga Reactions än
reactions-none-yet-how = Välj en emoji och ett namn för att skapa en. Bestäm sedan i dess konversation vad den ska göra och när.
reactions-older-daemon = gasho-daemon är för gammal på { $names }, så automatiseringarna där visas inte här. Uppdatera gasho-daemon för att se dem som Reactions.

## A Reaction and its conversation

reactions-not-found = Denna Reaction hittades inte. Den har raderats, eller så är dess arbetsserver offline.
reactions-chat-preparing = Förbereder konversationen…
reactions-chat-failed = Kunde inte förbereda konversationen.
reactions-offline = { $server } är offline. Du kan fortsätta konversationen där du slutade när den är ansluten igen.
reactions-intro-draft = Bestäm i den här konversationen vad som ska göras och när. Skriv till exempel ”När en granskning begär ändringar i en PR i 4rtofl/Gasho.Epic, kör /auto-review-triage i dess worktree.”
reactions-intro = I den här konversationen kan du ändra händelse, villkor och prompt, eller pausa. Resultatet av varje körning publiceras här.
reactions-pause = Pausa
reactions-resume = Återuppta
reactions-resume-undecided = Du kan slå på den när det är bestämt vad den ska göra och när
reactions-run-now = Kör nu
reactions-run-undecided = Du kan köra den när det är bestämt vad den ska göra och när
reactions-run-needs-pr = Denna Reaction körs i PR-branchens worktree, så den kan inte köras nu utan en PR
reactions-run-needs-session = Denna Reaction körs i mappen för en session som har stannat, så den kan inte köras nu utan en sådan session
reactions-edit = Ändra namn och emoji
reactions-delete-note = Konversationen raderas också.

## Its dialog

reactions-new-note = Välj emoji och namn som ska visas i sidofältet och listan. När den har skapats bestämmer du i dess konversation vad den ska göra och när.
reactions-edit-note = Ändra emoji och namn som visas i sidofältet och listan.
reactions-emoji = Emoji för ikonen
reactions-no-emoji = Ingen emoji (namnets initial)
reactions-create = Skapa
reactions-creating = Skapar…
reactions-name-empty = Ange ett namn.
reactions-name-long = Namnet får vara högst { $max } tecken långt.
reactions-name-taken = Den här arbetsservern har redan en Reaction med det namnet.
reactions-not-created = Kunde inte skapa den.
reactions-not-run = Kunde inte köra den.

## What starts it (src/automation.rs)

reactions-when-review = När en PR i { $repo } granskas
reactions-when-checks = När CI blir klar för en PR i { $repo }
reactions-when-comment-issue = När ett ärende i { $repo } får en kommentar
reactions-when-comment-pr = När en PR i { $repo } får en kommentar
reactions-when-comment = När ett ärende eller en PR i { $repo } får en kommentar
reactions-when-review-request = När en granskning begärs för en PR i { $repo }
reactions-when-days = Varje { $days } kl. { $time }
reactions-when-every-day = Varje dag kl. { $time }
reactions-when-stopped-question = När en session stannar med en fråga
reactions-when-stopped-ended = När en session avslutar sin omgång
reactions-when-stopped-either = När en session stannar med en fråga eller avslutar sin omgång
reactions-when-stopped = När en session stannar
reactions-when-unknown = En utlösare som den här versionen av Gasho inte kan läsa
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = PR-branchens worktree
reactions-folder-of-stopped = Mappen för sessionen som stannade

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = granskad av { $author }
reactions-if-approved = godkänd
reactions-if-changes-requested = ändringar begärda
reactions-if-commented = kommenterad
reactions-if-verdict = omdömet är { $state }
reactions-if-body = texten innehåller ”{ $body }”
reactions-if-success = kontrollerna lyckades
reactions-if-failure = kontrollerna misslyckades
reactions-if-result = resultatet är { $state }
reactions-if-comment-by = kommentar av { $author }
reactions-requested-of = begärd från { $reviewer }
reactions-requested-of-me = begärd från dig
reactions-pr-of = PR av { $author }
reactions-if-session-in = session i { $folder }
reactions-if-question = frågan innehåller ”{ $body }”
reactions-if-last-reply = det sista svaret innehåller ”{ $body }”
reactions-if-question-or-reply = frågan eller det sista svaret innehåller ”{ $body }”

## The event that ran it

reactions-event-review = Granskning
reactions-event-checks = CI klar
reactions-event-comment = Kommentar
reactions-event-review-request = Granskningsbegäran
reactions-event-question = Fråga från en session
reactions-event-turn-ended = Omgång klar
reactions-event-stopped = Sessionen stannade
reactions-event-schedule = Schema: { $time }
reactions-event-manual = Kördes manuellt
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = godkänd
reactions-verdict-changes-requested = ändringar begärda
reactions-verdict-commented = kommenterad
reactions-result-success = lyckades
reactions-result-failure = misslyckades

## What came of a run

reactions-skipped-no-worktree = Hoppades över eftersom det inte finns någon worktree
reactions-skipped-daily-limit = Hoppades över eftersom dagsgränsen har nåtts
reactions-not-started = Kunde inte starta
reactions-running = Körs
reactions-no-reply = Ingen svarstext
reactions-open-session = Öppna sessionen
reactions-session-ended = Avslutad session

## The records of the runs

reactions-history = Historik
reactions-history-note = Vad Reactions har gjort vid varje körning
reactions-filter-automations = Filtrera på namn eller händelse
reactions-filter = Filtrera på namn eller händelse
reactions-runs = { $count ->
    [one] { $count } körning
   *[other] { $count } körningar
}
reactions-no-runs = Inga körningar än.
reactions-runs-shown = Visar { $shown } av { $total }
reactions-runs-more = Visa { $count } till
reactions-column-time = Tid
reactions-column-automation = Automatisering
reactions-column-event = Händelse
reactions-column-result = Resultat
reactions-sort-none = Sortering: standardordning
reactions-sort-time = Sortering: tid
reactions-sort-automation = Sortering: automatisering
reactions-sort-reaction = Sortering: Reaction
reactions-name-deleted = { $name } (raderad)
reactions-history-not-loaded = Kunde inte ladda historiken.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Händelse:{ " " }
reactions-post-skipped = Hoppades över
reactions-post-done = Klar
reactions-post-working = Arbetar…
reactions-post-no-reply = Det finns ingen svarstext.
