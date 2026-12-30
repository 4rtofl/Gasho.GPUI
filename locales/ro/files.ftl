# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Fișiere
files-new = Fișier nou
files-new-tip = Creează un fișier nou în acest folder
files-edit = Editează
files-edit-tip = Editează acest fișier
files-edit-read-only = Nu se poate scrie în acest fișier (doar în citire)
files-stop-editing = Anulează
files-save-tip = Salvează (Ctrl+S, ⌘S)

## A new file

files-new-name = Numele fișierului nou (se creează în acest folder)
files-create = Creează
files-creating = Se creează…
files-not-created = Nu s-a putut crea fișierul.
files-name-missing = Introduceți un nume pentru fișier.
files-name-spaces = Numele fișierului nu poate începe sau se termina cu un spațiu.
files-name-not-allowed = Acest nume nu poate fi folosit.
files-name-slash = Numele nu poate conține /. Pentru a crea fișierul în alt folder, deschideți mai întâi folderul respectiv.
files-name-control = Numele fișierului nu poate conține sfârșituri de linie sau caractere de control.
files-name-long = Numele fișierului este prea lung.

## The files of a folder

files-empty-folder = Acest folder este gol.
files-truncated = Se afișează primele { $count }, în ordinea numelor.
files-read-at = Încărcat la { $time }
files-outside = În afara folderului
files-outside-tip = Linkurile spre locuri din afara folderului sesiunii nu pot fi deschise.
files-broken-link = Link întrerupt
files-cannot-open = Nu se deschide
files-unsaved = Nesalvat

## A file

files-changed = Actualizat { $time }
files-lines = { $count ->
    [one] { $count } linie
    [few] { $count } linii
   *[other] { $count } de linii
}
files-crlf = Sfârșiturile de linie din acest fișier sunt CRLF. Rămân CRLF și la salvare.
files-read-only = Doar în citire
files-unsaved-changes = Modificări nesalvate
files-saved = Salvat ({ $time })
files-view = Previzualizare
files-source = Text
files-wrap = Încadrare text
files-wrap-tip = Încadrează liniile lungi
files-too-large = Acest fișier este prea mare pentru a fi afișat ({ $size }). Textele pot avea cel mult 1 MB, iar imaginile cel mult 5 MB.
files-not-text = Acesta nu este un fișier text (este binar sau codificarea lui nu este UTF-8), așa că nu este afișat.
files-empty-file = Acest fișier este gol.
files-encoding-auto = Automat
files-view-only = Doar vizualizare
files-view-only-tip = Pot fi editate și salvate doar fișierele care se citesc corect ca UTF-8
files-crlf-view-only = Acest fișier are sfârșituri de linie CRLF.
files-loading = Se încarcă…
files-line-too-long = O linie este prea lungă, așa că textul nu este afișat. Dacă codificarea este greșită, alegeți alta în câmpul de mai sus.
files-not-text-in-encoding = Fișierul nu poate fi citit ca text, așa că nu este afișat. Încercați să alegeți altă codificare în câmpul de mai sus.

## Saving a file

files-not-saved = Nu s-a putut salva fișierul.
files-conflict = Acest fișier s-a schimbat de când ați început editarea (poate l-a modificat Claude). Dacă îl suprascrieți, acele modificări se pierd.
files-conflict-refused = Fișierul nu a fost salvat. S-a schimbat de când ați început editarea (poate l-a modificat Claude). Dacă îl suprascrieți, acele modificări se pierd.
files-overwrite = Suprascrie
files-discard-and-reload = Renunță la modificări și reîncarcă
files-discard-and-reload-question = Renunțați la modificările făcute și încărcați fișierul așa cum este acum?
files-discard-question = Renunțați la modificările nesalvate și încheiați editarea?
files-leave-title = Părăsiți site-ul?
files-leave-detail = Este posibil ca modificările făcute să nu fie salvate.
files-leave = Părăsește
files-view-not-kept = Nu s-a putut salva modul de afișare a fișierelor. { $error }

## A picture

files-image-loading = Se încarcă imaginea…
files-image-format = Imaginile în acest format nu pot fi afișate ({ $type }).
files-image-unreadable = Nu s-au putut citi datele imaginii.
files-image-not-decoded = Nu s-a putut decoda imaginea. { $error }
files-image-not-read = Fișierul nu a putut fi citit ca imagine, așa că nu este afișat.
files-image-too-large = Această imagine este prea mare pentru a fi afișată ({ $size }). Imaginile pot avea cel mult 5 MB.
files-image-previous = Imaginea anterioară (←)
files-image-next = Imaginea următoare (→)
files-image-scale = Zoom
files-image-fit = Încadrează
files-image-fit-tip = Revine la dimensiunea la care încape întreaga imagine

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Înapoi la sesiune
files-panel-width-not-kept = Nu s-a putut salva lățimea panoului. { $error }
files-session-not-found = Această sesiune nu a fost găsită. S-a încheiat sau gasho-daemon de pe { $name } nu este conectat.
files-session-not-found-unnamed = Această sesiune nu a fost găsită. S-a încheiat sau gasho-daemon de pe acest server de lucru nu este conectat.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = Oprește shellul
files-terminal-opening = Se deschide…
files-terminal-reopen = Redeschide
files-terminal-reconnecting = Se reconectează la serverul Gasho…
files-terminal-exited = Shellul s-a oprit.
files-terminal-exited-code = Shellul s-a oprit (cod de ieșire { $code }).
files-terminal-exited-error = Terminalul s-a oprit: { $error }
files-terminal-not-opened = Nu s-a putut deschide terminalul.
files-terminal-hub-old = Acest gasho-hub nu acceptă terminale. Actualizați gasho-hub.
files-terminal-not-permitted = { $plugin } nu are permisiunea de a deschide un terminal (permissions din gasho-plugin.json).
files-terminal-server-unknown = Acest server de lucru nu este cunoscut.
files-terminal-daemon-old = gasho-daemon de pe acest server de lucru este prea vechi pentru a deschide un terminal. Actualizați gasho-daemon.
files-terminal-no-session = Această sesiune nu este pe serverul de lucru.
