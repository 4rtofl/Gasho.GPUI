# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count ->
    [one] { $count } apel de instrument
    [few] { $count } apeluri de instrumente
   *[other] { $count } de apeluri de instrumente
}
conversation-tool-input = Intrare
conversation-tool-result = { $count ->
    [one] Rezultat ({ $count } caracter)
    [few] Rezultat ({ $count } caractere)
   *[other] Rezultat ({ $count } de caractere)
}
conversation-tool-error = { $count ->
    [one] Eroare ({ $count } caracter)
    [few] Eroare ({ $count } caractere)
   *[other] Eroare ({ $count } de caractere)
}
conversation-tool-result-label = Rezultat
conversation-tool-no-result = (Încă nimic)
conversation-tool-no-output = (Fără date de ieșire)
conversation-tool-failed = Eroare
conversation-tools-failed = { $count ->
    [one] { $count } eroare
    [few] { $count } erori
   *[other] { $count } de erori
}
conversation-subagent = Subagent
conversation-copy = Copiază
conversation-copied = Copiat

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Serverul de lucru „{ $server }” este offline. Restul se va încărca după ce serverul se conectează.
conversation-not-loaded = Nu s-a putut încărca conversația: { $error }
conversation-empty = Niciun mesaj deocamdată
conversation-loading-older = Se încarcă mesajele mai vechi…

## Lines of the conversation

conversation-unreadable = Această linie nu poate fi afișată
conversation-interrupted = Întrerupt
conversation-summarized = Conversația a fost rezumată
conversation-link-disabled = Link dezactivat din motive de siguranță

## What the person sent

conversation-sent = Mesaje trimise
conversation-image = Imagine
conversation-pending-command = Așteaptă execuția (după ce se termină lucrul)
conversation-pending-running = Se execută…
conversation-pending-message = Așteaptă trimiterea (după ce se termină lucrul)
conversation-pending-step = Așteaptă trimiterea (după pasul curent)

## Files and images

conversation-press-to-show = { $name } (clic pentru afișare)
conversation-press-to-save = { $name } (clic pentru salvare)
conversation-press-to-enlarge = { $name } (clic pentru mărire)
conversation-files-offline = Serverul de lucru este offline, așa că fișierele nu pot fi salvate.
conversation-media-offline = Serverul de lucru este offline, așa că imaginile și videoclipurile nu pot fi afișate.
conversation-media-files-offline = Serverul de lucru este offline, așa că imaginile și videoclipurile nu pot fi afișate, iar fișierele nu pot fi salvate.
conversation-files-not-sent = Nu s-a putut trimite: { $error }
conversation-no-reason = (niciun motiv înregistrat)
conversation-image-named = Imagine: { $name }
conversation-image-unsupported = { $name }: acest format nu poate fi afișat ({ $type })
conversation-image-missing = { $name }: nu se poate afișa (este posibil ca fișierul să fi fost șters sau mutat)
conversation-type-unknown = tip necunoscut

## An image over the whole window

conversation-viewer-previous = Imaginea anterioară (←)
conversation-viewer-next = Imaginea următoare (→)
conversation-viewer-unsupported = Acest format nu poate fi afișat ({ $type })
conversation-viewer-missing = Nu se poate afișa (este posibil ca fișierul să fi fost șters sau mutat)
conversation-viewer-unreadable = Nu s-a putut citi imaginea. Este posibil ca fișierul să nu mai existe sau ca serverul de lucru să nu fie conectat.
conversation-viewer-scale = Zoom
conversation-viewer-fit = Încadrează
conversation-viewer-fit-tip = Încadrează întreaga imagine în fereastră
conversation-subtasks = Sarcini încredințate
conversation-subtask-open = Deschide
conversation-subtask-stop = Oprește
conversation-subtask-stopping = Se oprește…
conversation-subtask-stop-tip = Întrerupe această lucrare. Conversația rămâne și o puteți deschide mai târziu
conversation-subtask-not-stopped = Nu s-a putut opri
conversation-subtask-full = Deschide pe tot ecranul
conversation-subtasks-given = Sarcini delegate: { $count }
conversation-subtask-working = Lucrează
conversation-subtask-done = Finalizat
conversation-subtask-stopped = Oprit
conversation-subtask-unfinished = Nefinalizat
conversation-subtask-not-started = Nu s-a putut porni: { $error }
conversation-subtasks-used = Agenți cu sarcini delegate
conversation-subtasks-more = Încă { $count }
