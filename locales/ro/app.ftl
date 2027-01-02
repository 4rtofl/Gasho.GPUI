# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } a terminat
app-notification-error = { $session } s-a oprit din cauza unei erori
app-notification-question = { $session } are o întrebare
app-notification-plan = { $session } așteaptă aprobarea planului
app-notification-permission = { $session } așteaptă o permisiune
app-notification-idle = { $session } este gata de un nou prompt
app-notice-done = Răspuns finalizat
app-notice-permission = Vă așteaptă
app-notice-idle = Gata de un nou prompt
app-notice-error = S-a oprit din cauza unei erori
app-notification-open = Deschide

## Before the connection (src/ui/auth.rs)

app-connecting = Se conectează la serverul Gasho…
app-connect-failed = Nu se poate realiza conexiunea la serverul Gasho
app-connect-failed-note = Gasho reîncearcă automat. Dacă ați schimbat URL-ul, apăsați „Reconectează”.
app-server-url = URL-ul serverului
app-reconnect = Reconectează
app-register-again = Înregistrează din nou
app-register-title = Înregistrează acest dispozitiv
app-register-note = Pentru a folosi Gasho, înregistrați acest dispozitiv cu un cod de înregistrare.
app-registration-code = Cod de înregistrare
app-device-name = Numele acestui dispozitiv
app-code-how = Obțineți un cod de înregistrare într-unul dintre aceste moduri. Codul este valabil 10 minute și poate fi folosit o singură dată.
app-code-by-command = Rulați { $command } pe serverul Gasho
app-code-by-device = Pe un dispozitiv înregistrat, deschideți ecranul Dispozitive din Gasho
app-connects-to = Server: { $url }
app-change-server = Modifică

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Serverul Gasho (gasho-hub) are o versiune mai veche decât această aplicație, așa că unele funcții nu vor funcționa corect. Actualizați serverul Gasho din ecranul Dispozitive.
app-outdated = Aplicația GPUI (gasho-gpui) are o versiune mai veche decât serverul Gasho, așa că unele funcții nu vor funcționa corect. Actualizați aplicația GPUI.
app-open-devices = Deschide Dispozitive
app-open-releases = Deschide versiunile aplicației GPUI
app-list-unread-newer = Nu s-a putut citi noua listă primită de la serverul Gasho (gasho-hub). Este afișată lista anterioară, așa că unele informații nu sunt la zi.
app-list-unread-first = Nu s-a putut citi lista primită de la serverul Gasho (gasho-hub), așa că serverele de lucru și sesiunile nu pot fi afișate.
app-list-unread-update = { $told } Actualizați aplicația GPUI și serverul Gasho la cea mai recentă versiune.
app-list-unread = Nu s-a putut citi lista.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = A apărut { $version }. Actualizați aplicația în același mod în care ați instalat-o.
app-update-by-package = A apărut { $version }. Actualizați aplicația cu această comandă.
app-update-move-app = A apărut { $version }. Pentru a actualiza de aici, mutați { $app }.app în folderul Aplicații și redeschideți aplicația.
app-update-downloading = Se descarcă { $version } ({ $percent }%)
app-update-checking = Se verifică { $version }…
app-update-ready = { $version } este pregătită. Dacă redeschideți aplicația, textul netrimis se pierde.
app-update-ready-unsaved = { $version } este pregătită. Dacă redeschideți aplicația, se pierd textul netrimis și modificările nesalvate din fișiere.
app-update-leave = Redeschide
app-update-leaving = Se redeschide cu { $version }…
app-update-failed = Nu s-a putut actualiza la { $version }. { $why }.
app-update-again = Încearcă din nou
app-update-open-release = Deschide pagina versiunii
app-update-did-not-start = { $version } nu a pornit, așa că s-a revenit la { $this }.
app-update-not-put = Nu s-a putut trece la { $version }, așa că aplicația s-a redeschis cu { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Acasă
app-worktree-not-listed = Acest worktree nu este în bara laterală.
app-worktree-empty = Acest worktree nu are sesiuni. Porniți una cu „+” din dreapta filelor sau redeschideți o conversație anterioară din istoricul din stânga.
app-worktree-empty-without-tabs = Acest worktree nu are sesiuni. Porniți una sau redeschideți o conversație anterioară din istoricul aflat în stânga, pe rândul de sus.
app-worktree-of-registered = Este un worktree al unui depozit adăugat, așa că rămâne în bara laterală cât timp apare în lista Git.
app-worktree-of-registered-named = Este un worktree al unui depozit adăugat ({ $repo }), așa că rămâne în bara laterală cât timp apare în lista Git.
app-worktree-forget = Elimină din bara laterală
app-session-starting = Sesiunea pornește. Va apărea în scurt timp.
app-session-not-gasho = Această sesiune nu este afișată, pentru că nu a fost pornită din Gasho.
app-session-missing = Această sesiune nu a fost găsită. S-a încheiat sau gasho-daemon de pe acest server de lucru nu este conectat.
app-session-missing-on = Această sesiune nu a fost găsită. S-a încheiat sau gasho-daemon de pe { $server } nu este conectat.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Caută worktree-uri, sesiuni și acțiuni
app-palette-none = Niciun rezultat pentru „{ $query }”
app-palette-move = Navighează
app-palette-run = Execută
app-palette-toggle = Deschide sau închide
app-palette-actions = Acțiuni
app-palette-pages = Pagini
app-palette-worktrees = Worktree-uri
app-palette-sessions = Sesiuni
app-palette-open-sidebar = Deschide bara laterală
app-palette-fold-sidebar = Restrânge bara laterală
app-palette-next = Mergi la worktree-ul următor
app-palette-no-next = Acesta este ultimul worktree din bara laterală.
app-palette-previous = Mergi la worktree-ul anterior
app-palette-no-previous = Acesta este primul worktree din bara laterală.
app-palette-next-session = Mergi la sesiunea următoare
app-palette-no-next-session = Aceasta este ultima sesiune din bara laterală.
app-palette-previous-session = Mergi la sesiunea anterioară
app-palette-no-previous-session = Aceasta este prima sesiune din bara laterală.
app-palette-delete-session = Șterge sesiunea deschisă…
app-palette-no-session = Disponibil când este deschisă o sesiune.
app-palette-new-session = Sesiune nouă…
app-palette-repos = Adaugă sau elimină depozite…
app-palette-clone = Clonează un depozit…
app-palette-settings = Setări
app-palette-accounts = Conturi
app-palette-branch = Ramura { $branch }
app-palette-folder = Folderul { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = Numele noii secțiuni
app-heading-name = Numele secțiunii
app-filter-conversations = Filtrează după prompt sau prima linie
app-search-settings = Caută în setări
app-login-code = Cod
app-api-name = Exemplu: Server de inferență al firmei
app-reaction-name = Exemplu: epic-review
app-folder-name = Exemplu: my-workspace
app-clone-repo = owner/name sau un URL GitHub
app-clone-folder = Dacă e gol, numele depozitului
app-other-answer = Altceva (răspundeți cu propriile cuvinte)
app-plan-feedback = Spuneți ce trebuie schimbat, iar Claude va reface planul
app-screen-feedback = Spuneți-i agentului { $agent } motivul sau ce să facă în schimb (opțional)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Pentru a-l folosi, setați un model și o cheie API în ~/.qwen/ pe { $server }.
app-agent-needs-login = Pentru a-l folosi, rulați { $command } pe { $server }.
app-agent-not-checked = Nu se poate verifica { $agent } pe { $server }.
app-launch-tip = { $action }: { $agent } (clic dreapta sau apăsare lungă pentru a alege un agent)
app-folder-missing = Introduceți un folder.
app-launched = Sesiune pornită
app-launched-warning = Sesiune pornită ({ $warning })
app-not-launched = Nu s-a putut porni.
app-not-launched-in = Sesiune nouă în „{ $worktree }”: { $why }
app-unknown-reason = motiv necunoscut
app-register-folder-in-panel = Puteți adăuga acest folder cu „Adaugă un depozit”, din bara laterală.
app-register-folder-in-menu = Puteți adăuga acest folder cu „Adaugă sau elimină depozite…”, din meniul de filtrare.

## The open session (src/ui/mod.rs)

app-send-failed = Nu s-a putut trimite
app-not-sent = Nu s-a putut trimite.
app-task-not-stopped = Nu s-a putut opri.
app-not-answered = Nu s-a putut trimite răspunsul.
app-cancel-failed = Nu s-a putut anula.
app-background-not-kept = Nu s-a putut salva dacă lista activităților din fundal este deschisă. { $error }
app-skills-outdated = gasho-daemon de pe acest server de lucru este prea vechi pentru a sugera abilități. Actualizați gasho-daemon.
app-skills-failed = Nu s-au putut încărca abilitățile: { $error }
app-skills-not-loaded = motiv necunoscut
app-skills-loading = Se încarcă abilitățile…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = În această sesiune nu se pot atașa fișiere.
app-attach-remove = În această sesiune nu se pot atașa fișiere. Eliminați atașamentele.
app-attach-pick = Alegeți fișierele de atașat
app-attach-pick-failed = Nu s-a putut deschide selectorul de fișiere: { $error }
app-save-where-failed = Nu s-a putut deschide dialogul de salvare: { $error }
app-file-saved = Salvat: { $path }
app-file-not-saved = Nu s-a putut salva: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Nu s-au putut încărca conversațiile anterioare.
app-history-not-reopened = Nu s-a putut redeschide conversația.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Nu s-a putut ieși din cont: { $error }
app-worktree-not-moved = Nu s-a putut muta: { $worktrees } ({ $reason }).
app-worktree-not-moved-first = „{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, „{ $worktree }”
app-sidebar-not-kept = Nu s-a putut salva starea barei laterale. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Disponibil
app-agent-logged-out = Neautentificat
app-agent-unknown = Nu s-a putut verifica
app-agy-missing = agy nu a fost găsit (puneți-l în PATH sau indicați-l prin GASHO_AGY_BIN)
app-agy-hub-outdated = Pentru a-l folosi, actualizați serverul Gasho la { $version } sau la o versiune ulterioară

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Deschis
app-ref-draft = Ciornă
app-ref-done = Finalizat
app-ref-not-planned = Neplanificat
app-ref-merged = Îmbinat
app-ref-closed = Închis
app-ref-issue-opened = a deschis acest issue pe { $date }
app-ref-pr-opened = a deschis acest PR pe { $date }
app-ref-pr-merged = · închis pe { $date }
app-ref-files = { $count ->
    [one] { $count } fișier
    [few] { $count } fișiere
   *[other] { $count } de fișiere
}
app-ref-no-changes = Fără modificări
app-ref-sub-issues = Sub-issue-uri { $done }/{ $total }
app-ref-no-sub-issues = Fără sub-issue-uri
app-ref-comments = { $count ->
    [one] { $count } comentariu
    [few] { $count } comentarii
   *[other] { $count } de comentarii
}
app-ref-closed-on = Închis pe { $date }
app-ref-missing = #{ $number } nu a fost găsit
app-ref-failed = Nu s-a putut încărca de pe GitHub
app-ref-gh-logged-out = gh nu este autentificat pe acest server de lucru. Pentru a vedea conținutul, rulați acolo gh auth login, într-un terminal.
app-ref-rate-limit = S-a atins limita API-ului. Încercați din nou peste un timp.
app-ref-gh-missing = gh nu este instalat pe acest server de lucru.

## Small parts

app-resize-tip = Trageți pentru a modifica lățimea (dublu clic pentru lățimea inițială)
app-undo = Anulează acțiunea
app-badge = { $count ->
    [one] { $count } sesiune vă așteaptă
    [few] { $count } sesiuni vă așteaptă
   *[other] { $count } de sesiuni vă așteaptă
}
app-desktop-comment = Aplicația nativă { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Nu se poate stabili locul fișierului de setări (setați { $variable })
app-config-failed = Fișierul de setări nu poate fi citit sau scris: { $error }
app-settings-not-kept = Nu s-au putut salva setările. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Acest dispozitiv nu este înregistrat.
app-hub-shuts-out = Serverul Gasho nu permite conexiuni din rețeaua acestui dispozitiv. Verificați setările serverului (GASHO_ALLOW_NETS) sau folosiți un URL https://.
app-hub-too-old = Acest gasho-hub este prea vechi. Protocolul lui este { $protocol }, iar această aplicație funcționează cu { $from }–{ $to }.
app-hub-too-new = Această aplicație GPUI este prea veche. Protocolul gasho-hub este { $protocol }, iar această aplicație funcționează cu { $from }–{ $to }.
app-hub-url = URL-ul trebuie să înceapă cu http:// sau https://: { $url }
app-hub-not-there = { $url } nu răspunde ca server Gasho ({ $why }). { $then }
app-hub-not-where-told = { $hub }, adresa indicată de { $url }, nu răspunde ca server Gasho ({ $why })
app-hub-unreachable = Nu se poate realiza conexiunea la serverul Gasho.
app-hub-status = { $path } a returnat { $status }
app-hub-status-alone = Serverul Gasho a returnat { $status }
app-hub-status-why = Serverul Gasho a returnat { $status }: { $why }
app-hub-odd-answer = Răspunsul de la { $path } nu are forma unui răspuns de la un server Gasho
app-hub-not-ok = { $path } a returnat ok: false
app-hub-not-json = Răspunsul de la { $path } nu este JSON cu { "{" }"hub"{ "}" }
app-hub-not-url = Valoarea hub din { $path } nu este un URL: { $value }
app-hub-redirect-not-followed = Această aplicație nu trece automat la adresa către care redirecționează { $path }. Dacă ați mutat serverul, înregistrați din nou dispozitivul cu noul URL.
app-hub-not-followed = Această aplicație nu trece automat la { $hub }, adresa indicată de { $path }. Dacă ați mutat serverul, înregistrați din nou dispozitivul cu noul URL.
app-hub-no-cookie = Răspunsul serverului Gasho nu conține cookie-ul gasho_device
app-hub-refused-too-often = Prea multe încercări. Așteptați câteva minute, apoi introduceți din nou codul.
app-hub-refused-code = Codul este greșit, a fost deja folosit sau a expirat.
app-hub-refused = Eroare ({ $status }): { $why }
app-hub-answer-unread = Nu se poate citi răspunsul: { $error }
app-hub-file-unread = Nu s-a putut citi fișierul ({ $status })
app-hub-file-unread-why = Nu s-a putut citi fișierul ({ $status }): { $why }
app-hub-file-cut = Nu s-a putut citi tot fișierul: { $error }
app-hub-file-cut-or-changed = Conexiunea s-a întrerupt sau fișierul s-a schimbat în timpul citirii
app-hub-file-size-unknown = Nu s-a putut afla dimensiunea fișierului
app-hub-file-refused = Serverul de lucru nu a putut citi acest fișier (403)
app-hub-file-gone = Fișierul nu există (a fost șters sau mutat)
app-hub-file-offline = Nu s-a putut citi fișierul, pentru că serverul de lucru este offline (503)
app-hub-file-no-answer = Serverul de lucru nu a răspuns (504)
app-hub-file-too-large = Fișierul este prea mare (limită: { $limit } MiB)
app-hub-image-failed = Nu s-a putut citi imaginea: { $error }
app-hub-image-unread = Nu s-a putut citi imaginea ({ $status })
app-hub-download-failed = Nu s-a putut descărca fișierul ({ $status })
app-hub-download-failed-why = Nu s-a putut descărca fișierul ({ $status }): { $why }
app-hub-save-cut = Nu s-a putut salva tot fișierul: { $error }
app-hub-save-not-placed = Nu s-a putut pune fișierul în locul ales pentru salvare: { $error }
app-hub-no-temporary = Nu s-a putut crea un fișier temporar
app-hub-no-temporary-why = Nu s-a putut crea un fișier temporar: { $error }
app-hub-no-connection = Nu se poate realiza conexiunea la gasho-hub: { $error }
app-hub-component-refused = Nu s-a putut descărca componenta ({ $status })
app-hub-component-refused-why = Nu s-a putut descărca componenta ({ $status }): { $why }
app-hub-component-failed = Nu s-a putut descărca componenta: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = O altă actualizare este în curs. Așteptați să se termine.
app-update-unreachable = Nu se poate realiza conexiunea la site-ul de descărcare: { $error }
app-update-status = Site-ul de descărcare a returnat { $status }
app-update-answer-unread = Nu se poate citi răspunsul site-ului de descărcare: { $error }
app-update-cut = Descărcarea s-a întrerupt: { $error }
app-update-no-folder = Nu se poate crea un folder pentru actualizare: { $error }
app-update-no-lock = Nu se poate obține lock-ul pentru actualizare: { $error }
app-update-not-written = Nu se poate salva fișierul descărcat: { $error }
app-update-wrong-size = { $file } are { $came } B, dar site-ul de descărcare indică { $told } B
app-update-wrong-sha256 = Valoarea SHA-256 a fișierului { $file } nu corespunde cu cea indicată de site-ul de descărcare
app-update-not-unpacked = Nu se poate dezarhiva { $file }: { $error }
app-update-bad-path = Arhiva conține o cale care duce în afara ei sau un link: { $path }
app-update-without-app = { $file } nu conține această aplicație
app-update-no-program = Arhiva nu conține niciun program executabil
app-update-not-run = Nu se poate rula versiunea nouă: { $error }
app-update-run-failed = Nu se poate rula versiunea nouă ({ $status })
app-update-says-nothing = Versiunea nouă nu indică ce aplicație este
app-update-says-unread = Nu se poate citi răspunsul versiunii noi
app-update-other-app = Arhiva conține { $found }, nu { $told }
app-update-not-started = Nu se poate porni procesul de actualizare: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Nu se poate realiza conexiunea la { $url }: { $error }
app-ws-cookie = Tokenul salvat nu poate fi pus într-un cookie
app-ws-no-wait = Nu se poate pregăti așteptarea pentru WebSocket: { $error }
app-ws-no-thread = Nu se poate porni firul de execuție pentru WebSocket: { $error }
app-ws-handshake = Handshake-ul a expirat
app-ws-ping = gasho-hub nu răspunde la ping
app-ws-closed = gasho-hub a închis conexiunea
app-ws-closed-code = gasho-hub a închis conexiunea ({ $code })
app-ws-closed-why = gasho-hub a închis conexiunea ({ $code }: { $reason })
app-ws-cut = Conexiunea la gasho-hub s-a pierdut
app-ws-kind = Nu se poate aștepta pe acest tip de conexiune
app-ws-address = Nu s-a găsit nicio adresă pentru { $host }
app-ws-full = Nu s-a putut trimite, pentru că gasho-hub nu acceptă mesaje
app-ws-too-large = Mesajul nu a putut fi trimis, pentru că este prea mare

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = Pagina nu are gashoHost
app-page-version = Versiunile gashoHost nu corespund (pagina: { $page }, această aplicație: { $app })
app-page-stopped = Aplicația s-a oprit: { $error }
app-page-no-reason = Pagina nu a indicat niciun motiv
app-page-no-answer = Pagina nu a răspuns
app-direct-registers-both = Se înregistrează și gasho-daemon de pe acest calculator, iar secțiunile și setările se păstrează.
app-direct-back = Folosește fără înregistrare
app-direct-moved = gasho-daemon de pe acest calculator a fost înregistrat la un server Gasho. Înregistrați și acest dispozitiv pentru a continua de unde ați rămas.
app-direct-not-registered = Nu s-a putut înregistra gasho-daemon de pe acest calculator: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Aplicația Android nu a furnizat un host
