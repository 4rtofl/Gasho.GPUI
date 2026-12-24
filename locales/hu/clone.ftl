# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Új munkamenet indítása
clone-launch-note = Munkamenetet indít egy munkaszerveren. A Gashóból írhat neki.
clone-launch-note-claude = Ezt indítja el egy munkaszerveren: { $command }. A Gashóból írhat neki, és a hivatalos alkalmazásból is kezelheti.
clone-launch-no-server = Egyik munkaszerver sem tud munkamenetet indítani. Olyan csatlakozott munkaszerver kell, amely terminált tud nyitni a munkameneteknek (lásd a terminálokról szóló sort a gasho-daemon doctor kimenetében).
clone-launch-server = Munkaszerver
clone-launch-name = Név (opcionális)
clone-launch-name-claude = Opcionális név (a hivatalos alkalmazásban is)
clone-launch-name-by-codex = Ha üres, a Codex nevezi el
clone-launch-name-by-message = Ha üres, az első üzenet lesz a név
clone-launch-name-example = Például: Bobert-kutatás
clone-launch-agent = Ügynök
clone-launch-account-default = { $name } (alapértelmezett)
clone-launch-other-folder = Másik mappa megadása…
clone-launch-folder-example = /home/rg/repos/… (abszolút útvonal)
clone-launch-folders-note = A listán azok a mappák szerepelnek, amelyekben a Claude Code megbízik, valamint ezek szülőmappái. Ha egy mappában a Claude Code még nem bízik meg, a munkamenet indítása előtt meg kell erősíteni, hogy megbízható-e.
clone-launch-folders-note-old = A listán azok a mappák szerepelnek, amelyekben a Claude Code már megbízik. Másik mappa használatához indítsa el ott egyszer a claude parancsot egy terminálban, és jelölje a mappát megbízhatónak.
clone-launch-start = Indítás
clone-launch-starting = Indítás… (legfeljebb 30 másodperc)
clone-launch-started = A munkamenet elindult.
clone-launch-open = Munkamenet megnyitása

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Mappák létrehozásához és adattárak klónozásához frissítse a gasho-daemont legalább a 0.10.0-s verzióra itt: { $server }.
clone-launch-new-folder = Új mappa
clone-launch-from-github = Klónozás a GitHubról
clone-launch-new-folder-name = A kiválasztott mappában létrehozandó mappa neve
clone-launch-make = Létrehozás
clone-launch-making = Létrehozás…
clone-launch-made = A mappa létrejött, és ki van választva
clone-launch-not-made = Nem sikerült létrehozni a mappát.
clone-launch-repo = Adattár (owner/name vagy GitHub-URL)
clone-launch-repo-example = Például: owner/repo
clone-launch-clone-name = Mappanév (opcionális; ha üres, az adattár neve)
clone-launch-clone-name-empty = Adja meg a klón mappájának nevét.
clone-launch-clone-note = A GitHub CLI { $command } parancsát futtatja itt: { $server }. Ehhez be kell jelentkezni a gh-ba. Nagy adattáraknál ez néhány percig tart.
clone-launch-clone = Klónozás
clone-launch-cloning = Klónozás…
clone-launch-cloned = Klónozva: { $repo }
clone-launch-pick-made = Mappa használata

## Claude Code's question whether to trust the folder

clone-trust-title = A Claude Code még nem bízik meg ebben a mappában
clone-trust-note = Ha megbízhatónak jelöli, a Claude Code olvashatja és írhatja a mappa fájljait, és parancsokat futtathat. A mappában lévő beállítások is érvénybe lépnek (például a .claude/settings.json engedélyei és hookjai). Csak olyan mappát jelöljön megbízhatónak, amelyet Ön készített, vagy amelynek az adattárát jól ismeri. A Claude Code megjegyzi a választását, és többé nem kérdez rá.
clone-trust-warnings = A Claude Code figyelmeztetései
clone-trust-mcp = Ha a mappa .mcp.json fájljában MCP-szerverek vannak, a Gasho nem kapcsolja be őket (a munkamenet nélkülük indul).
clone-trust-start = Megjelölés megbízhatóként és indítás

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Adjon meg egy mappanevet.
clone-folder-name-spaces = A mappa neve nem kezdődhet és nem végződhet szóközzel.
clone-folder-name-reserved = Ez a név nem használható.
clone-folder-name-slash = A mappa nevében nem lehet / jel.
clone-folder-name-control = A mappa nevében nem lehet sortörés vagy vezérlőkarakter.
clone-folder-name-dash = A név nem kezdődhet „-” jellel.
clone-folder-name-long = A mappa neve túl hosszú.
clone-repo-empty = Adja meg a klónozandó adattárat.
clone-repo-long = Az adattár neve vagy URL-címe túl hosszú.
clone-repo-form = Az adattárat „owner/name” alakban vagy a GitHub-URL-jével adja meg.
clone-parent-empty = Adja meg a klónozás célmappáját.
clone-parent-not-absolute = Adja meg a célmappa abszolút útvonalát.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Klónozandó adattár (owner/name vagy URL)
clone-search-place = Keresés, vagy / jellel kezdődő útvonal
clone-search-name = Mappanév
clone-step-repo = Adattár
clone-step-place = Hely
clone-step-name = Név
clone-step-clone = Klónozás
clone-status-cloning = Klónozás
clone-status-registering = Hozzáadás az oldalsávhoz
clone-status-done = Kész
clone-status-not-registered = Nem sikerült hozzáadni

## Its list where no working server can clone

clone-no-server = Egyik munkaszerver sem tud klónozni
clone-no-server-note = Csatlakozott munkaszerver kell, legalább 0.10.0-s verziójú gasho-daemonnal.
clone-servers = Munkaszerverek
clone-server-old = A gasho-daemon régebbi a 0.10.0-s verziónál

## Its list of the repositories

clone-repos-mine = Az Ön GitHub-adattárai
clone-repos-loading = Betöltés
clone-repos-matching = Egyező adattárak
clone-repos-no-match = Nincs egyező adattár. Az owner/name vagy az URL beírásával közvetlenül is klónozhat.
clone-repos-failed = Nem sikerült lekérni az adattárakat
clone-repos-failed-hint = Az owner/name vagy az URL beírásával közvetlenül is klónozhat.
clone-repo-typed = Pontosan azt klónozza, amit beírt

## Its list of the folders to clone into

clone-place-typed = Beírt mappa
clone-place-repos = { $count } hozzáadott adattár van benne
clone-place-holder = { $count } megbízható mappa van benne
clone-place-trusted = A Claude Code megbízik benne
clone-place-no-match = Nincs egyező mappa. Ha / jellel kezdődő útvonalat ír be, abba a mappába klónozhat.
clone-place-server-offline = Offline, ezért most nem tud klónozni
clone-place-server-old = Most nem tud klónozni: a gasho-daemon régebbi a 0.10.0-s verziónál

## Its folder's name

clone-name-at = Klónozás helye
clone-name-does = { $repo } klónozása ide: { $server }
clone-name-taken = Ez a mappa már létezik. Válasszon másik nevet.
clone-name-server-offline = Most nem lehet ide klónozni: { $server } (offline). Válasszon másik helyet.
clone-name-server-old = Most nem lehet ide klónozni: { $server } (a gasho-daemon régebbi a 0.10.0-s verziónál). Válasszon másik helyet.

## The clone as it goes, and how it ended

clone-stage-register = Hozzáadás az oldalsávhoz
clone-stage-wait = Nagy adattáraknál ez akár 10 percig is tarthat. A befejezésig ez a képernyő nem zárható be.
clone-done-start = Munkamenet indítása itt
clone-failed = Nem sikerült klónozni
clone-failed-unknown = Nem sikerült klónozni.
clone-failed-again = Másik adattár választása
clone-not-registered = A klónozás sikerült, de a hozzáadás nem
clone-not-registered-unknown = Az ok ismeretlen.
clone-not-registered-again = Hozzáadás újra

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Nem tudni, sikerült-e a klónozás
clone-lost-cloning-hub = Klónozás közben megszakadt a kapcsolat a Gasho-szerverrel. A klónozás a munkaszerveren még folyhat.
clone-lost-cloning-server = Klónozás közben megszakadt a kapcsolat a munkaszerver és a Gasho-szerver között. A klónozás a munkaszerveren még folyhat.
clone-lost-cloning-hint = Ez a mappa a klónozás végeztével jön létre. { $register }
clone-lost-cloning-server-hint = Ez a mappa a klónozás végeztével jön létre. Várja meg, amíg a munkaszerver újra csatlakozik. { $register }
clone-lost-registering = A klónozás sikerült, de nem tudni, hogy a hozzáadás is-e
clone-lost-registering-hub = Hozzáadás közben megszakadt a kapcsolat a Gasho-szerverrel.
clone-lost-registering-server = Hozzáadás közben megszakadt a kapcsolat a munkaszerver és a Gasho-szerver között.
clone-lost-registering-hint = Nincs az oldalsáv listáján? { $register }
clone-lost-registering-server-hint = A munkaszerver újracsatlakozása után sincs az oldalsáv listáján? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Mappa létrehozva: { $path }
clone-left-folder-not-made = Nem sikerült létrehozni a mappát: { $why }
clone-left-cloned = Klónozva ide: { $path }
clone-left-not-cloned = Nem sikerült klónozni: { $why }
clone-left-needs-trust = A Claude Code azt kérdezi, hogy megbízik-e a mappában. A válaszadáshoz indítsa el újra a munkamenetet.

## The panel that adds a repository, beside the worktrees' title

clone-add = Adattár hozzáadása
clone-add-search = Keresés, vagy / jellel kezdődő útvonal
clone-add-from-github = Klónozás a GitHubról…
clone-add-offered = Hozzáadható adattárak
clone-add-typed = Beírt mappa
clone-add-unreadable = Nem olvasható adattárak
clone-add-unregister = Eltávolítás
clone-add-done = Hozzáadva
clone-add-start = Munkamenet indítása
clone-add-registered = Már hozzáadva
clone-add-failed = Nem sikerült hozzáadni.
clone-add-refused = Hozzáadás ({ $name }): { $why }

## What the panel says in place of repositories

clone-add-no-server = Nincs munkaszerver.
clone-add-none-connected = Egyik munkaszerver sincs csatlakozva.
clone-add-server-offline = { $server } offline. Adattárakat akkor adhat hozzá, ha csatlakozik.
clone-add-server-old = { $server }: a gasho-daemon túl régi az adattárak hozzáadásához. Frissítse a gasho-daemont.
clone-add-offers-old = { $server }: a gasho-daemon túl régi ahhoz, hogy adattárakat ajánljon. A javaslatokhoz frissítse a gasho-daemont.
clone-add-no-match =
    Nincs egyező adattár.
    A listán nem szereplő mappát / jellel kezdődő útvonallal adhat hozzá.
clone-add-none-trusted =
    A Claude Code által megbízhatónak tartott mappákban nincs Git-adattár.
    Másik mappát / jellel kezdődő útvonallal adhat hozzá.
clone-add-all-registered =
    Minden megtalált adattár hozzá van adva.
    Másik mappát / jellel kezdődő útvonallal adhat hozzá.

## The sidebar's list while it is empty

clone-add-none-yet = Még nincs adattár.
clone-add-none-shown = Nincs megjeleníthető adattár.
