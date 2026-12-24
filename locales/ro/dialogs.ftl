# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Pentru a folosi această funcție, actualizați gasho-daemon de pe { $name } la 0.9.0 sau la o versiune ulterioară.
dialogs-working-server = Server de lucru
dialogs-sessions = { $count ->
    [one] { $count } sesiune
    [few] { $count } sesiuni
   *[other] { $count } de sesiuni
}
dialogs-rename-run = Redenumește
dialogs-renaming = Se redenumește…
dialogs-not-renamed = Nu s-a putut redenumi
dialogs-not-deleted = Nu s-a putut șterge
dialogs-not-removed = „{ $name }”: { $error }
dialogs-session-gone = Sesiunea nu a fost găsită

## Registering repositories

dialogs-repos-title = Adaugă sau elimină depozite
dialogs-repos-note = Worktree-urile unui depozit adăugat apar în bara laterală chiar și fără o conversație în Gasho. Fiecare server de lucru are propriile depozite.
dialogs-repos-no-server = Nu există servere de lucru.
dialogs-repos-old = gasho-daemon de pe acest server de lucru este prea vechi pentru a adăuga depozite. Actualizați gasho-daemon.
dialogs-repos-offline = Depozitele adăugate apar aici după conectare.
dialogs-repos-none = Nu a fost adăugat niciun depozit.
dialogs-repos-worktrees = { $count ->
    [one] { $count } worktree
    [few] { $count } worktree-uri
   *[other] { $count } de worktree-uri
}
dialogs-repos-unregister = Elimină
dialogs-repos-unregistering = Se elimină…
dialogs-repos-not-unregistered = Nu s-a putut elimina.
dialogs-repos-offered = Depozite de adăugat
dialogs-repos-search = Filtrează după numele sau calea depozitului
dialogs-repos-no-match = Niciun depozit găsit.
dialogs-repos-offers-old = gasho-daemon de pe acest server de lucru este prea vechi pentru a sugera depozite. Actualizați gasho-daemon pentru a vedea sugestii.
dialogs-repos-none-trusted = Nu există depozite Git în folderele în care Claude Code are încredere.
dialogs-repos-all-registered = Toate depozitele din folderele în care Claude Code are încredere sunt deja adăugate.
dialogs-repos-other-folder = Adăugați un folder care nu este în listă (pentru un worktree sau un folder cu worktree-uri, se adaugă depozitul lor)
dialogs-repos-register = Adaugă
dialogs-repos-not-absolute = Introduceți calea absolută a folderului.
dialogs-repos-registered = S-a adăugat { $path }
dialogs-repos-not-registered = Nu s-a putut adăuga.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Eliminați acest depozit?
dialogs-repo-unregister-does = Elimină { $name } dintre depozitele adăugate pe { $server }. Folderele și fișierele lui nu se șterg.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree cu sesiuni ({ $sessions }) rămâne în listă și după eliminare.
    [few] { $count } worktree-uri cu sesiuni ({ $sessions }) rămân în listă și după eliminare.
   *[other] { $count } de worktree-uri cu sesiuni ({ $sessions }) rămân în listă și după eliminare.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree fără sesiuni dispare din listă.
    [few] { $count } worktree-uri fără sesiuni dispar din listă.
   *[other] { $count } de worktree-uri fără sesiuni dispar din listă.
}
dialogs-repo-unregister-run = Elimină
dialogs-repo-unregister-running = Se elimină…
dialogs-repo-unregister-failed = Nu s-a putut elimina depozitul.

## Naming a worktree, and several at once

dialogs-worktree-name-note = Bara laterală afișează acest nume în locul ramurii, pe toate dispozitivele. Ștergeți numele pentru a reveni la ramură.
dialogs-worktree-name-clear = Șterge numele
dialogs-worktree-names-title = { $count ->
    [one] Redenumește { $count } worktree
    [few] Redenumește { $count } worktree-uri
   *[other] Redenumește { $count } de worktree-uri
}
dialogs-worktree-names-note = Înlocuiește textul căutat peste tot în numele curente (sau în ramură, unde nu există nume).
dialogs-worktree-names-search = Text căutat
dialogs-worktree-names-replace = Înlocuiește cu
dialogs-worktree-names-cleared = { $branch } (nume șters)
dialogs-worktree-names-unchanged = Nicio schimbare
dialogs-worktree-names-run = Redenumește { $count }

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Ștergeți acest worktree?
dialogs-worktree-remove-does = Șterge fișierele de pe disc (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Încheie { $count } sesiune din interior și șterge fișierele de pe disc (git worktree remove).
    [few] Încheie cele { $count } sesiuni din interior și șterge fișierele de pe disc (git worktree remove).
   *[other] Încheie cele { $count } de sesiuni din interior și șterge fișierele de pe disc (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Închide Claude Code în { $count } sesiune din interior și șterge fișierele de pe disc (git worktree remove).
    [few] Închide Claude Code în cele { $count } sesiuni din interior și șterge fișierele de pe disc (git worktree remove).
   *[other] Închide Claude Code în cele { $count } de sesiuni din interior și șterge fișierele de pe disc (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }Sesiunile care încă lucrează se opresc înainte de a termina.
dialogs-worktree-remove-kept = Conversațiile rămân pe { $server }.
dialogs-worktree-remove-branch = Șterge și ramura locală { $branch }
dialogs-worktree-remove-forced = Renunță la modificări și șterge
dialogs-worktree-no-branch = (niciuna)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } modificare fără commit
    [few] { $count } modificări fără commit
   *[other] { $count } de modificări fără commit
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } commit fără push
    [few] { $count } commituri fără push
   *[other] { $count } de commituri fără push
}
dialogs-worktree-kept = Nu a fost șters, pentru că are { $changes }. Dacă îl ștergeți, acestea se pierd.
dialogs-worktree-removing = Se șterge.
dialogs-worktree-server-gone = Serverul lui de lucru nu mai este în listă.
dialogs-bulk-remove-title = { $count ->
    [one] Ștergeți { $count } worktree?
    [few] Ștergeți { $count } worktree-uri?
   *[other] Ștergeți { $count } de worktree-uri?
}
dialogs-bulk-remove-kept = Conversațiile rămân pe serverele lor de lucru.
dialogs-bulk-remove-left-out = Worktree-uri care nu se șterg
dialogs-bulk-remove-branches = Șterge și ramurile lor locale
dialogs-bulk-remove-has = Are { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree nu a fost șters, pentru că are modificări fără commit sau commituri fără push. Dacă îl ștergeți, acestea se pierd.
    [few] { $count } worktree-uri nu au fost șterse, pentru că au modificări fără commit sau commituri fără push. Dacă le ștergeți, acestea se pierd.
   *[other] { $count } de worktree-uri nu au fost șterse, pentru că au modificări fără commit sau commituri fără push. Dacă le ștergeți, acestea se pierd.
}
dialogs-bulk-remove-done = Șters
dialogs-bulk-remove-run = { $count ->
    [one] Șterge { $count } worktree
    [few] Șterge { $count } worktree-uri
   *[other] Șterge { $count } de worktree-uri
}
dialogs-bulk-remove-running = Se șterge… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Mutați conversațiile acestui worktree în Gasho?
dialogs-end-outside-note = Închide Claude Code în aceste conversații, deschise în afara Gasho (în Orca sau într-un terminal).
dialogs-end-outside-working = Închide Claude Code în aceste conversații, deschise în afara Gasho (în Orca sau într-un terminal). Cele care încă lucrează se opresc înainte de a termina.
dialogs-end-outside-kept = Conversațiile rămân pe { $server }. Pe cele pe care doriți să le continuați le puteți redeschide în Gasho din conversațiile anterioare, în stânga filelor.
dialogs-end-outside-run = Închide Claude Code
dialogs-end-outside-running = Se închide…
dialogs-end-outside-failed = Nu s-a putut închide Claude Code
dialogs-end-outside-changed = Conversațiile sau starea lor de lucru s-au schimbat. Verificați lista, apoi apăsați din nou „Închide Claude Code”.
dialogs-end-outside-none-left = Nu mai există sesiuni de încheiat în afara Gasho.
dialogs-end-outside-no-server = Serverul de lucru nu a fost găsit.
dialogs-end-outside-offline = Serverul de lucru este offline.
dialogs-end-outside-old = Acest server de lucru nu poate încheia sesiuni din afara Gasho.

## Forking a session

dialogs-fork-title = Fork
dialogs-fork-note = Pornește o sesiune nouă în același folder, cu conversația de până acum. Sesiunea inițială poate fi folosită în continuare.
dialogs-fork-name = Numele sesiunii noi (apare și în aplicația oficială)
dialogs-fork-name-codex = Numele sesiunii noi (apare și în Codex)
dialogs-fork-name-of = { $name } (fork)
dialogs-fork-name-empty = Introduceți un nume.
dialogs-fork-name-long = Numele poate avea cel mult 60 de caractere.
dialogs-fork-name-control = Numele nu poate conține sfârșituri de linie sau caractere de control.
dialogs-fork-account-own = { $name } (ca la sesiunea inițială)
dialogs-fork-run = Creează un fork
dialogs-fork-running = Se pornește…
dialogs-fork-failed = Nu s-a putut crea un fork al sesiunii.
dialogs-fork-opened = Forkul este deschis.

## Renaming a session

dialogs-session-rename-claude = Modifică numele în Gasho și în aplicația oficială. Claude Code este anunțat prin /rename (dacă lucrează, după ce termină).
dialogs-session-rename-codex = Modifică numele în Gasho și în Codex.
dialogs-session-rename-antigravity = Modifică numele în Gasho. Titlul conversației din Antigravity rămâne neschimbat.
dialogs-session-rename-qwen = Modifică numele în Gasho. Titlul conversației din Qwen Code rămâne neschimbat.
dialogs-session-renamed = Numele a fost modificat.
dialogs-session-not-renamed = Nu s-a putut modifica numele.

## Deleting a session

dialogs-session-remove-title = Ștergeți această sesiune?
dialogs-session-remove-does = Elimină „{ $name }” din lista Gasho.
dialogs-session-remove-does-claude = Închide Claude Code în „{ $name }” și o elimină din lista Gasho.
dialogs-session-remove-stops = { " " }Se oprește înainte de a termina lucrul.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } mesaj în așteptare nu va fi trimis.
    [few] { " " }{ $count } mesaje în așteptare nu vor fi trimise.
   *[other] { " " }{ $count } de mesaje în așteptare nu vor fi trimise.
}
dialogs-session-remove-kept = Conversația rămâne pe { $server }. O puteți redeschide din conversațiile anterioare, în stânga filelor.
dialogs-session-remove-kept-terminal = Conversația rămâne pe { $server }. O puteți redeschide cu { $command } într-un terminal.
dialogs-session-remove-kept-codex = Conversația rămâne în Codex. O puteți deschide cu codex resume pe { $server }.
dialogs-session-remove-kept-agent = Conversația rămâne în { $agent } pe { $server }. O puteți redeschide din conversațiile anterioare, în stânga filelor (fără imaginile trimise).

## The menus a right click opens

dialogs-menu-rename = Redenumește…
dialogs-menu-delete = Șterge…
dialogs-menu-unregister = Elimină…
dialogs-menu-unregister-named = Elimină { $name }…
dialogs-menu-worktrees = { $count ->
    [one] { $count } worktree selectat
    [few] { $count } worktree-uri selectate
   *[other] { $count } de worktree-uri selectate
}
dialogs-menu-worktrees-kept = Niciunul dintre worktree-urile selectate nu poate fi șters.
dialogs-menu-fork = Creează un fork…
dialogs-menu-pin = Fixează fila
dialogs-menu-unpin = Anulează fixarea filei
dialogs-menu-account-add = Adaugă pe { $server }
dialogs-menu-account-add-old = Necesită un gasho-daemon mai nou
dialogs-menu-account-default = Fă-l implicit pentru { $provider }
dialogs-menu-account-cvp = CVP activat
dialogs-menu-account-cvp-note = Afișează „CVP” lângă numele modelului în sesiunile Opus, Sonnet și Mythos
dialogs-menu-account-remove = Elimină…
dialogs-menu-account-logout = Ieși din cont…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Confirmare
dialogs-plugin-button-yes = Continuă
