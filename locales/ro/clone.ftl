# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Pornește o sesiune nouă
clone-launch-note = Pornește o sesiune pe un server de lucru. Puteți scrie în ea din Gasho.
clone-launch-note-claude = Pornește { $command } pe un server de lucru. Puteți scrie în sesiune din Gasho și o puteți folosi și din aplicația oficială.
clone-launch-no-server = Niciun server de lucru nu poate porni o sesiune. Este nevoie de unul conectat, care să poată deschide terminale pentru sesiuni (vedeți linia despre terminale din gasho-daemon doctor).
clone-launch-server = Server de lucru
clone-launch-name = Nume (opțional)
clone-launch-name-claude = Nume (opțional, apare în aplicația oficială)
clone-launch-name-by-codex = Dacă e gol, îl alege Codex
clone-launch-name-by-message = Dacă e gol, din primul mesaj
clone-launch-name-example = Exemplu: Cercetare Bobert
clone-launch-agent = Agent
clone-launch-account-default = { $name } (implicit)
clone-launch-other-folder = Introdu alt folder…
clone-launch-folder-example = /home/rg/repos/… (cale absolută)
clone-launch-folders-note = Lista cuprinde folderele în care Claude Code are încredere și folderele lor părinte. Dacă Claude Code nu are încă încredere într-un folder, vi se cere acordul înainte ca sesiunea să pornească acolo.
clone-launch-folders-note-old = Lista cuprinde folderele în care Claude Code are deja încredere. Pentru a folosi alt folder, porniți o dată claude acolo, într-un terminal, și acordați-i încredere.
clone-launch-start = Pornește
clone-launch-starting = Se pornește… (până la 30 de secunde)
clone-launch-started = Sesiunea a pornit.
clone-launch-open = Deschide sesiunea

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Pentru a crea foldere și a clona depozite, actualizați gasho-daemon de pe { $server } la 0.10.0 sau la o versiune ulterioară.
clone-launch-new-folder = Folder nou
clone-launch-from-github = Clonează de pe GitHub
clone-launch-new-folder-name = Numele folderului de creat în cel selectat
clone-launch-make = Creează
clone-launch-making = Se creează…
clone-launch-made = Folderul a fost creat și selectat
clone-launch-not-made = Nu s-a putut crea folderul.
clone-launch-repo = Depozit (owner/name sau un URL GitHub)
clone-launch-repo-example = Exemplu: owner/repo
clone-launch-clone-name = Numele folderului (opțional; dacă e gol, numele depozitului)
clone-launch-clone-name-empty = Introduceți un nume pentru folderul în care se clonează.
clone-launch-clone-note = Rulează { $command } cu GitHub CLI pe { $server }. gh trebuie să fie autentificat. Pentru depozitele mari durează câteva minute.
clone-launch-clone = Clonează
clone-launch-cloning = Se clonează…
clone-launch-cloned = S-a clonat { $repo }
clone-launch-pick-made = Folosește acest folder

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code nu are încă încredere în acest folder
clone-trust-note = Dacă îi acordați încredere, Claude Code poate citi și scrie fișierele din acest folder și poate rula comenzi. Se folosesc și setările din folder (de exemplu, permisiunile și hookurile din .claude/settings.json). Acordați încredere doar folderelor pe care le-ați creat și depozitelor pe care le cunoașteți bine. Claude Code reține alegerea și nu vă mai întreabă.
clone-trust-warnings = Avertismente de la Claude Code
clone-trust-mcp = Chiar dacă fișierul .mcp.json din folder conține servere MCP, Gasho nu le activează (sesiunea pornește cu ele dezactivate).
clone-trust-start = Acordă încredere și pornește

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Introduceți un nume de folder.
clone-folder-name-spaces = Numele folderului nu poate începe sau se termina cu un spațiu.
clone-folder-name-reserved = Acest nume nu poate fi folosit.
clone-folder-name-slash = Numele folderului nu poate conține /.
clone-folder-name-control = Numele folderului nu poate conține sfârșituri de linie sau caractere de control.
clone-folder-name-dash = Numele nu poate începe cu „-”.
clone-folder-name-long = Numele folderului este prea lung.
clone-repo-empty = Introduceți un depozit de clonat.
clone-repo-long = Numele sau URL-ul depozitului este prea lung.
clone-repo-form = Introduceți depozitul ca „owner/name” sau prin URL-ul său de pe GitHub.
clone-parent-empty = Introduceți un folder în care să se cloneze.
clone-parent-not-absolute = Introduceți calea absolută a folderului în care să se cloneze.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Depozit de clonat (owner/name sau URL)
clone-search-place = Caută sau scrie o cale care începe cu /
clone-search-name = Numele folderului
clone-step-repo = Depozit
clone-step-place = Locație
clone-step-name = Nume
clone-step-clone = Clonare
clone-status-cloning = Se clonează
clone-status-registering = Se adaugă în bara laterală
clone-status-done = Finalizat
clone-status-not-registered = Nu s-a putut adăuga

## Its list where no working server can clone

clone-no-server = Niciun server de lucru nu poate clona
clone-no-server-note = Este nevoie de un server de lucru conectat, cu gasho-daemon 0.10.0 sau o versiune ulterioară.
clone-servers = Servere de lucru
clone-server-old = gasho-daemon este mai vechi decât 0.10.0

## Its list of the repositories

clone-repos-mine = Depozitele din contul GitHub
clone-repos-loading = Se încarcă
clone-repos-matching = Depozite găsite
clone-repos-no-match = Niciun depozit găsit. Scrieți owner/name sau un URL pentru a-l clona direct.
clone-repos-failed = Nu s-au putut obține depozitele
clone-repos-failed-hint = Scrieți owner/name sau un URL pentru a-l clona direct.
clone-repo-typed = Clonează exact ce ați scris

## Its list of the folders to clone into

clone-place-typed = Folderul introdus
clone-place-repos = { $count ->
    [one] Are { $count } depozit adăugat
    [few] Are { $count } depozite adăugate
   *[other] Are { $count } de depozite adăugate
}
clone-place-holder = { $count ->
    [one] Are { $count } folder de încredere
    [few] Are { $count } foldere de încredere
   *[other] Are { $count } de foldere de încredere
}
clone-place-trusted = Claude Code are încredere în el
clone-place-no-match = Niciun folder găsit. Scrieți o cale care începe cu / pentru a clona în folderul respectiv.
clone-place-server-offline = Offline, deci nu poate clona acum
clone-place-server-old = Nu poate clona acum: gasho-daemon este mai vechi decât 0.10.0

## Its folder's name

clone-name-at = Se clonează în
clone-name-does = Clonează { $repo } pe { $server }
clone-name-taken = Acest folder există deja. Folosiți alt nume.
clone-name-server-offline = Nu se poate clona acum pe { $server }, pentru că este offline. Alegeți altă locație.
clone-name-server-old = Nu se poate clona acum pe { $server }, pentru că are un gasho-daemon mai vechi decât 0.10.0. Alegeți altă locație.

## The clone as it goes, and how it ended

clone-stage-register = Adăugare în bara laterală
clone-stage-wait = Clonarea depozitelor mari poate dura până la 10 minute. Această fereastră nu poate fi închisă până la final.
clone-done-start = Pornește o sesiune aici
clone-failed = Nu s-a putut clona
clone-failed-unknown = Nu s-a putut clona.
clone-failed-again = Alege alt depozit
clone-not-registered = S-a clonat, dar nu s-a putut adăuga
clone-not-registered-unknown = Motivul nu este cunoscut.
clone-not-registered-again = Încearcă din nou adăugarea

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Este posibil să nu se fi clonat
clone-lost-cloning-hub = Conexiunea la serverul Gasho s-a pierdut în timpul clonării. Este posibil ca aceasta să continue pe serverul de lucru.
clone-lost-cloning-server = Serverul de lucru a pierdut conexiunea la serverul Gasho în timpul clonării. Este posibil ca aceasta să continue acolo.
clone-lost-cloning-hint = Acest folder va exista după ce se termină clonarea. { $register }
clone-lost-cloning-server-hint = Acest folder va exista după ce se termină clonarea. Așteptați ca serverul de lucru să fie din nou conectat. { $register }
clone-lost-registering = S-a clonat, dar este posibil să nu fi fost adăugat
clone-lost-registering-hub = Conexiunea la serverul Gasho s-a pierdut în timpul adăugării.
clone-lost-registering-server = Serverul de lucru a pierdut conexiunea la serverul Gasho în timpul adăugării.
clone-lost-registering-hint = Nu apare în lista din bara laterală? { $register }
clone-lost-registering-server-hint = Tot nu apare în lista din bara laterală după ce serverul de lucru este din nou conectat? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Folder creat: { $path }
clone-left-folder-not-made = Nu s-a putut crea folderul: { $why }
clone-left-cloned = Depozit clonat: { $path }
clone-left-not-cloned = Nu s-a putut clona: { $why }
clone-left-needs-trust = Claude Code întreabă dacă aveți încredere în folder. Porniți din nou sesiunea pentru a răspunde.

## The panel that adds a repository, beside the worktrees' title

clone-add = Adaugă un depozit
clone-add-search = Caută sau scrie o cale care începe cu /
clone-add-from-github = Clonează de pe GitHub…
clone-add-offered = Depozite de adăugat
clone-add-typed = Folderul introdus
clone-add-unreadable = Depozite care nu pot fi citite
clone-add-unregister = Elimină
clone-add-done = Adăugat
clone-add-start = Pornește o sesiune
clone-add-registered = Deja adăugat
clone-add-failed = Nu s-a putut adăuga.
clone-add-refused = Adăugarea depozitului { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = Nu există servere de lucru.
clone-add-none-connected = Niciun server de lucru nu este conectat.
clone-add-server-offline = { $server } este offline. Puteți adăuga depozite după ce se conectează.
clone-add-server-old = gasho-daemon de pe { $server } este prea vechi pentru a adăuga depozite. Actualizați gasho-daemon.
clone-add-offers-old = gasho-daemon de pe { $server } este prea vechi pentru a sugera depozite. Actualizați gasho-daemon pentru a vedea sugestii.
clone-add-no-match =
    Niciun depozit găsit.
    Scrieți o cale care începe cu / pentru a adăuga un folder care nu este în listă.
clone-add-none-trusted =
    Nu există depozite Git în folderele în care Claude Code are încredere.
    Scrieți o cale care începe cu / pentru a adăuga alt folder.
clone-add-all-registered =
    Toate depozitele găsite sunt deja adăugate.
    Scrieți o cale care începe cu / pentru a adăuga alt folder.

## The sidebar's list while it is empty

clone-add-none-yet = Niciun depozit deocamdată.
clone-add-none-shown = Niciun depozit de afișat.
