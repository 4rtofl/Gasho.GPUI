# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count ->
    [one] { $count } toolaanroep
   *[other] { $count } toolaanroepen
}
conversation-tool-input = Invoer
conversation-tool-result = { $count ->
    [one] Resultaat ({ $count } teken)
   *[other] Resultaat ({ $count } tekens)
}
conversation-tool-error = { $count ->
    [one] Fout ({ $count } teken)
   *[other] Fout ({ $count } tekens)
}
conversation-tool-result-label = Resultaat
conversation-tool-no-result = (Nog geen)
conversation-tool-no-output = (Geen uitvoer)
conversation-tool-failed = Fout
conversation-tools-failed = { $count ->
    [one] { $count } fout
   *[other] { $count } fouten
}
conversation-subagent = Subagent
conversation-copy = Kopiëren
conversation-copied = Gekopieerd

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = De werkserver “{ $server }” is offline. De rest wordt geladen zodra de werkserver verbonden is.
conversation-not-loaded = Kon het gesprek niet laden: { $error }
conversation-empty = Nog geen berichten
conversation-loading-older = Eerdere berichten laden…

## Lines of the conversation

conversation-unreadable = Kan deze regel niet tonen
conversation-interrupted = Onderbroken
conversation-summarized = Gesprek samengevat
conversation-link-disabled = Link uitgeschakeld voor de veiligheid

## What the person sent

conversation-sent = Berichten die je hebt verstuurd
conversation-image = Afbeelding
conversation-pending-command = Wacht op uitvoering (zodra het werk voltooid is)
conversation-pending-running = Uitvoeren…
conversation-pending-message = Wacht op versturen (zodra het werk voltooid is)
conversation-pending-step = Wacht op versturen (na de huidige stap)

## Files and images

conversation-press-to-show = { $name } (klik om te bekijken)
conversation-press-to-save = { $name } (klik om op te slaan)
conversation-press-to-enlarge = { $name } (klik om te vergroten)
conversation-files-offline = De werkserver is offline, dus bestanden kunnen niet worden opgeslagen.
conversation-media-offline = De werkserver is offline, dus afbeeldingen en video’s kunnen niet worden getoond.
conversation-media-files-offline = De werkserver is offline, dus afbeeldingen en video’s kunnen niet worden getoond en bestanden niet worden opgeslagen.
conversation-files-not-sent = Versturen mislukt: { $error }
conversation-no-reason = (er is geen reden vastgelegd)
conversation-image-named = Afbeelding: { $name }
conversation-image-unsupported = { $name }: Deze indeling kan niet worden getoond ({ $type })
conversation-image-missing = { $name }: Kan niet worden getoond (het bestand is misschien verwijderd of verplaatst)
conversation-type-unknown = onbekend type

## An image over the whole window

conversation-viewer-previous = Vorige (←)
conversation-viewer-next = Volgende (→)
conversation-viewer-unsupported = Deze indeling kan niet worden getoond ({ $type })
conversation-viewer-missing = Kan niet worden getoond (het bestand is misschien verwijderd of verplaatst)
conversation-viewer-unreadable = Kon de afbeelding niet lezen. Het bestand is misschien verdwenen of de werkserver is niet verbonden.
conversation-viewer-scale = Zoom
conversation-viewer-fit = Passend
conversation-viewer-fit-tip = De hele afbeelding in beeld passen
conversation-subtasks = Gedelegeerd werk
conversation-subtask-open = Openen
conversation-subtask-stop = Stoppen
conversation-subtask-stopping = Stoppen…
conversation-subtask-stop-tip = Onderbreekt dit werk. Het gesprek blijft bewaard en je kunt het later openen
conversation-subtask-not-stopped = Kon het niet stoppen
conversation-subtask-full = Openen op volledig scherm
conversation-subtasks-given = Uitbestede taken: { $count }
conversation-subtask-working = Bezig
conversation-subtask-done = Voltooid
conversation-subtask-stopped = Gestopt
conversation-subtask-unfinished = Niet voltooid
conversation-subtask-not-started = Kon niet starten: { $error }
conversation-subtasks-used = Ingeschakelde agents
conversation-subtasks-more = Nog { $count }
