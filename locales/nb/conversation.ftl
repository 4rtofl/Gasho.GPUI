# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count } verktøykall
conversation-tool-input = Inndata
conversation-tool-result = Resultat ({ $count } tegn)
conversation-tool-error = Feil ({ $count } tegn)
conversation-tool-result-label = Resultat
conversation-tool-no-result = (Ikke noe ennå)
conversation-tool-no-output = (Ingen utdata)
conversation-tool-failed = Feil
conversation-tools-failed = { $count } feil
conversation-subagent = Subagent
conversation-copy = Kopier
conversation-copied = Kopiert

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Arbeidsserveren «{ $server }» er frakoblet. Resten lastes inn når den er tilkoblet.
conversation-not-loaded = Kunne ikke laste inn samtalen: { $error }
conversation-empty = Ingen meldinger ennå
conversation-loading-older = Laster inn tidligere meldinger …

## Lines of the conversation

conversation-unreadable = Kan ikke vise denne linjen
conversation-interrupted = Avbrutt
conversation-summarized = Samtalen er oppsummert
conversation-link-disabled = Lenken er deaktivert av sikkerhetsgrunner

## What the person sent

conversation-sent = Meldinger du har sendt
conversation-image = Bilde
conversation-pending-command = Venter på å bli kjørt (når arbeidet er ferdig)
conversation-pending-running = Kjører …
conversation-pending-message = Venter på å bli sendt (når arbeidet er ferdig)
conversation-pending-step = Venter på å bli sendt (etter trinnet som pågår)

## Files and images

conversation-press-to-show = { $name } (klikk for å vise)
conversation-press-to-save = { $name } (klikk for å lagre)
conversation-press-to-enlarge = { $name } (klikk for å forstørre)
conversation-files-offline = Arbeidsserveren er frakoblet, så filer kan ikke lagres.
conversation-media-offline = Arbeidsserveren er frakoblet, så bilder og videoer kan ikke vises.
conversation-media-files-offline = Arbeidsserveren er frakoblet, så bilder og videoer kan ikke vises, og filer kan ikke lagres.
conversation-files-not-sent = Kunne ikke sende: { $error }
conversation-no-reason = (ingen årsak ble registrert)
conversation-image-named = Bilde: { $name }
conversation-image-unsupported = { $name }: Dette formatet kan ikke vises ({ $type })
conversation-image-missing = { $name }: Kan ikke vises (filen kan være slettet eller flyttet)
conversation-type-unknown = ukjent type

## An image over the whole window

conversation-viewer-previous = Forrige (←)
conversation-viewer-next = Neste (→)
conversation-viewer-unsupported = Dette formatet kan ikke vises ({ $type })
conversation-viewer-missing = Kan ikke vises (filen kan være slettet eller flyttet)
conversation-viewer-unreadable = Kunne ikke lese bildet. Filen kan være borte, eller arbeidsserveren er kanskje ikke tilkoblet.
conversation-viewer-scale = Zoom
conversation-viewer-fit = Tilpass
conversation-viewer-fit-tip = Vis hele bildet
conversation-subtasks = Delegert arbeid
conversation-subtask-open = Åpne
conversation-subtask-stop = Stopp
conversation-subtask-stopping = Stopper …
conversation-subtask-stop-tip = Avbryter dette arbeidet. Samtalen blir værende, og du kan åpne den senere
conversation-subtask-not-stopped = Kunne ikke stoppe det
conversation-subtask-full = Åpne i fullskjerm
conversation-subtasks-given = Delegerte oppgaver: { $count }
conversation-subtask-working = Jobber
conversation-subtask-done = Ferdig
conversation-subtask-stopped = Stoppet
conversation-subtask-unfinished = Ikke fullført
conversation-subtask-not-started = Kunne ikke starte: { $error }
conversation-subtasks-used = Agenter som fikk oppgaver
conversation-subtasks-more = { $count } til
