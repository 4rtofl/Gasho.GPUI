# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count } verktygsanrop
conversation-tool-input = Indata
conversation-tool-result = Resultat ({ $count } tecken)
conversation-tool-error = Fel ({ $count } tecken)
conversation-tool-result-label = Resultat
conversation-tool-no-result = (Inget än)
conversation-tool-no-output = (Inga utdata)
conversation-tool-failed = Fel
conversation-tools-failed = { $count } fel
conversation-subagent = Subagent
conversation-copy = Kopiera
conversation-copied = Kopierat

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Arbetsservern ”{ $server }” är offline. Resten laddas när den är ansluten.
conversation-not-loaded = Kunde inte ladda konversationen: { $error }
conversation-empty = Inga meddelanden än
conversation-loading-older = Laddar tidigare meddelanden…

## Lines of the conversation

conversation-unreadable = Kan inte visa den här raden
conversation-interrupted = Avbrutet
conversation-summarized = Konversationen har sammanfattats
conversation-link-disabled = Länken har inaktiverats av säkerhetsskäl

## What the person sent

conversation-sent = Meddelanden du har skickat
conversation-image = Bild
conversation-pending-command = Väntar på att köras (när arbetet är klart)
conversation-pending-running = Körs…
conversation-pending-message = Väntar på att skickas (när arbetet är klart)
conversation-pending-step = Väntar på att skickas (efter det aktuella steget)

## Files and images

conversation-press-to-show = { $name } (klicka för att visa)
conversation-press-to-save = { $name } (klicka för att spara)
conversation-press-to-enlarge = { $name } (klicka för att förstora)
conversation-files-offline = Arbetsservern är offline, så filer kan inte sparas.
conversation-media-offline = Arbetsservern är offline, så bilder och videor kan inte visas.
conversation-media-files-offline = Arbetsservern är offline, så bilder och videor kan inte visas och filer kan inte sparas.
conversation-files-not-sent = Kunde inte skicka: { $error }
conversation-no-reason = (ingen orsak registrerades)
conversation-image-named = Bild: { $name }
conversation-image-unsupported = { $name }: Formatet kan inte visas ({ $type })
conversation-image-missing = { $name }: Kan inte visas (filen kan ha raderats eller flyttats)
conversation-type-unknown = okänd typ

## An image over the whole window

conversation-viewer-previous = Föregående (←)
conversation-viewer-next = Nästa (→)
conversation-viewer-unsupported = Formatet kan inte visas ({ $type })
conversation-viewer-missing = Kan inte visas (filen kan ha raderats eller flyttats)
conversation-viewer-unreadable = Kunde inte läsa bilden. Filen kan vara borta, eller så är arbetsservern kanske inte ansluten.
conversation-viewer-scale = Zoom
conversation-viewer-fit = Anpassa
conversation-viewer-fit-tip = Anpassa så att hela bilden syns
conversation-subtasks = Delegerat arbete
conversation-subtask-open = Öppna
conversation-subtask-stop = Stoppa
conversation-subtask-stopping = Stoppar…
conversation-subtask-stop-tip = Avbryter det här arbetet. Konversationen finns kvar och kan öppnas senare
conversation-subtask-not-stopped = Kunde inte stoppa det
conversation-subtask-full = Öppna i helskärm
conversation-subtasks-given = Delegerade uppgifter: { $count }
conversation-subtask-working = Arbetar
conversation-subtask-done = Klar
conversation-subtask-stopped = Stoppat
conversation-subtask-unfinished = Inte slutfört
conversation-subtask-not-started = Kunde inte starta: { $error }
conversation-subtasks-used = Agenter som fick uppgifter
conversation-subtasks-more = { $count } till
