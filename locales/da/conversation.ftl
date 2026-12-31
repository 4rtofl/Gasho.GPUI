# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count } værktøjskald
conversation-tool-input = Input
conversation-tool-result = Resultat ({ $count } tegn)
conversation-tool-error = Fejl ({ $count } tegn)
conversation-tool-result-label = Resultat
conversation-tool-no-result = (Intet endnu)
conversation-tool-no-output = (Intet output)
conversation-tool-failed = Fejl
conversation-tools-failed = { $count } fejl
conversation-subagent = Subagent
conversation-copy = Kopiér
conversation-copied = Kopieret

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Arbejdsserveren “{ $server }” er offline. Resten indlæses, når den er forbundet.
conversation-not-loaded = Kunne ikke indlæse samtalen: { $error }
conversation-empty = Ingen beskeder endnu
conversation-loading-older = Indlæser tidligere beskeder…

## Lines of the conversation

conversation-unreadable = Kan ikke vise denne linje
conversation-interrupted = Afbrudt
conversation-summarized = Samtalen er opsummeret
conversation-link-disabled = Link slået fra af sikkerhedshensyn

## What the person sent

conversation-sent = Beskeder, du har sendt
conversation-image = Billede
conversation-pending-command = Venter på at køre (når arbejdet er færdigt)
conversation-pending-running = Kører…
conversation-pending-message = Venter på at blive sendt (når arbejdet er færdigt)
conversation-pending-step = Venter på at blive sendt (efter det nuværende trin)

## Files and images

conversation-press-to-show = { $name } (klik for at se)
conversation-press-to-save = { $name } (klik for at gemme)
conversation-press-to-enlarge = { $name } (klik for at forstørre)
conversation-files-offline = Arbejdsserveren er offline, så filer kan ikke gemmes.
conversation-media-offline = Arbejdsserveren er offline, så billeder og videoer kan ikke vises.
conversation-media-files-offline = Arbejdsserveren er offline, så billeder og videoer kan ikke vises, og filer kan ikke gemmes.
conversation-files-not-sent = Kunne ikke sende: { $error }
conversation-no-reason = (ingen årsag er registreret)
conversation-image-named = Billede: { $name }
conversation-image-unsupported = { $name }: Formatet kan ikke vises ({ $type })
conversation-image-missing = { $name }: Kan ikke vises (filen er måske slettet eller flyttet)
conversation-type-unknown = ukendt type

## An image over the whole window

conversation-viewer-previous = Forrige (←)
conversation-viewer-next = Næste (→)
conversation-viewer-unsupported = Formatet kan ikke vises ({ $type })
conversation-viewer-missing = Kan ikke vises (filen er måske slettet eller flyttet)
conversation-viewer-unreadable = Kunne ikke læse billedet. Filen er måske væk, eller arbejdsserveren er måske ikke forbundet.
conversation-viewer-scale = Zoom
conversation-viewer-fit = Tilpas
conversation-viewer-fit-tip = Tilpas, så hele billedet kan ses
conversation-subtasks = Uddelegeret arbejde
conversation-subtask-open = Åbn
conversation-subtask-stop = Stop
conversation-subtask-stopping = Stopper…
conversation-subtask-stop-tip = Afbryder dette arbejde. Samtalen bliver, og du kan åbne den senere
conversation-subtask-not-stopped = Kunne ikke stoppe det
conversation-subtask-full = Åbn i fuld skærm
conversation-subtasks-given = Uddelegerede opgaver: { $count }
conversation-subtask-working = Arbejder
conversation-subtask-done = Færdig
conversation-subtask-stopped = Stoppet
conversation-subtask-unfinished = Ikke fuldført
conversation-subtask-not-started = Kunne ikke starte: { $error }
conversation-subtasks-used = Agenter, der fik opgaver
conversation-subtasks-more = { $count } mere
