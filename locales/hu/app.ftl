# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } végzett
app-notification-error = { $session } hiba miatt leállt
app-notification-question = { $session } kérdést tett fel
app-notification-plan = { $session } a terv jóváhagyására vár
app-notification-permission = { $session } engedélyre vár
app-notification-idle = { $session } utasításra kész
app-notification-open = Megnyitás

## Before the connection (src/ui/auth.rs)

app-connecting = Csatlakozás a gasho-hubhoz…
app-connect-failed = Nem lehet csatlakozni a gasho-hubhoz
app-connect-failed-note = Ellenőrizze a szerver URL-címét, majd csatlakozzon újra.
app-server-url = Szerver URL-címe
app-reconnect = Újracsatlakozás
app-register-again = Új regisztráció
app-register-title = Az eszköz regisztrálása
app-register-note = A Gasho használatához regisztrálja ezt az eszközt egy regisztrációs kóddal.
app-registration-code = Regisztrációs kód
app-device-name = Az eszköz neve
app-code-how = Regisztrációs kódot az alábbi két mód egyikén kérhet. A kód egyszer, 10 percen belül használható fel.
app-code-by-command = Futtassa a Gasho-szerveren: { $command }
app-code-by-device = Egy regisztrált eszközön nyissa meg a Gasho Eszközök képernyőjét
app-connects-to = Szerver: { $url }
app-change-server = Módosítás

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = A Gasho-szerver (gasho-hub) régebbi ennél az alkalmazásnál, ezért nem minden működik megfelelően. Frissítse a Gasho-szervert az Eszközök képernyőn.
app-outdated = A GPUI-alkalmazás (gasho-gpui) régebbi a Gasho-szervernél, ezért nem minden működik megfelelően. Frissítse a GPUI-alkalmazást.
app-open-devices = Eszközök megnyitása
app-open-releases = A GPUI-alkalmazás kiadásainak megnyitása

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Kezdőlap
app-worktree-not-listed = Ez a worktree nincs az oldalsávon.
app-worktree-empty = Ebben a worktree-ben nincs munkamenet. Indítson egyet a lapoktól jobbra lévő + gombbal, vagy nyisson meg újra egy korábbi beszélgetést a bal oldali előzményekből.
app-worktree-of-registered = Ez egy hozzáadott adattár worktree-je, ezért addig marad az oldalsávon, amíg a Git listázza.
app-worktree-of-registered-named = Ez egy hozzáadott adattár ({ $repo }) worktree-je, ezért addig marad az oldalsávon, amíg a Git listázza.
app-worktree-forget = Eltávolítás az oldalsávról
app-session-starting = A munkamenet indul. Hamarosan megjelenik.
app-session-not-gasho = Ez a munkamenet nem jelenik meg, mert nem a Gashóból indult.
app-session-missing = Ez a munkamenet nem található. Véget ért, vagy ezen a munkaszerveren nincs csatlakozva a gasho-daemon.
app-session-missing-on = Ez a munkamenet nem található. Véget ért, vagy nincs csatlakozva a gasho-daemon itt: { $server }.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Worktree-k, munkamenetek és műveletek keresése
app-palette-none = Nincs találat erre: „{ $query }”
app-palette-move = Mozgás
app-palette-run = Futtatás
app-palette-toggle = Megnyitás vagy bezárás
app-palette-actions = Műveletek
app-palette-pages = Oldalak
app-palette-worktrees = Worktree-k
app-palette-sessions = Munkamenetek
app-palette-open-sidebar = Oldalsáv megnyitása
app-palette-fold-sidebar = Oldalsáv összecsukása
app-palette-next = Ugrás a következő worktree-re
app-palette-no-next = Ez az utolsó worktree az oldalsávon.
app-palette-previous = Ugrás az előző worktree-re
app-palette-no-previous = Ez az első worktree az oldalsávon.
app-palette-delete-session = A megnyitott munkamenet törlése…
app-palette-no-session = Akkor használható, ha van megnyitott munkamenet.
app-palette-new-session = Új munkamenet…
app-palette-repos = Adattárak kezelése…
app-palette-clone = Adattár klónozása…
app-palette-settings = Beállítások
app-palette-accounts = Fiókok
app-palette-branch = Ág: { $branch }
app-palette-folder = Mappa: { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-name = Új név
app-new-heading-name = Az új címsor neve
app-heading-name = A címsor neve
app-filter-conversations = Szűrés utasítás vagy első sor alapján
app-search-settings = Beállítás keresése
app-login-code = Kód
app-api-name = Például: Céges inferenciaszerver
app-reaction-name = Például: epic-review
app-folder-name = Például: my-workspace
app-clone-repo = owner/name vagy GitHub-URL
app-clone-folder = Ha üres, az adattár neve lesz
app-other-answer = Egyéb (válasz saját szavakkal)
app-plan-feedback = Írja le, min kell változtatni, és Claude új tervet készít
app-screen-feedback = Írja meg, miért nem, vagy mit tegyen helyette { $agent } (opcionális)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = A használathoz állítson be modellt és API-kulcsot a ~/.qwen/ mappában itt: { $server }.
app-agent-needs-login = A használathoz futtassa ezt: { $command } (itt: { $server }).
app-agent-not-checked = Nem ellenőrizhető: { $agent } (itt: { $server }).
app-launch-tip = { $action }: { $agent } (ügynökválasztás: jobb kattintás vagy hosszú lenyomás)
app-no-server-launches = Egyik munkaszerver sem tud munkamenetet indítani.
app-folder-missing = Adjon meg egy mappát.
app-launched = Elindítva
app-launched-warning = Elindítva ({ $warning })
app-launch-failed = Nem sikerült elindítani
app-launch-failed-why = Nem sikerült elindítani: { $error }
app-not-launched = Nem sikerült elindítani.
app-not-launched-in = Új munkamenet („{ $worktree }”): { $why }
app-unknown-reason = ismeretlen ok
app-register-folder-in-panel = Ezt a mappát az oldalsáv „Adattár hozzáadása” gombjával adhatja hozzá.
app-register-folder-in-menu = Ezt a mappát a szűrőmenü „Adattárak kezelése…” pontjában adhatja hozzá.

## The open session (src/ui/mod.rs)

app-result-lost = A kapcsolat még az eredmény megérkezése előtt megszakadt. Ha nem ment el, küldje el újra.
app-refused = A gasho-hub nem fogadta el: { $error }
app-send-failed = Nem sikerült elküldeni
app-send-failed-why = Nem sikerült elküldeni: { $error }
app-not-sent = Nem sikerült elküldeni.
app-sent-unknown = Megszakadt a kapcsolat a Gasho-szerverrel, ezért lehet, hogy az utasítás nem ment el. A Claude munkája közben érkező utasítás csak a munka végeztével jelenik meg a beszélgetésben. Ha nem jelenik meg, tegye vissza az üzenetmezőbe, és küldje el újra.
app-sent-unknown-unread = Megszakadt a kapcsolat a Gasho-szerverrel, ezért lehet, hogy az utasítás nem ment el. A Claude munkája közben érkező utasítás csak a munka végeztével jelenik meg a beszélgetésben. A kapcsolat kiesése alatt történtek betöltéséhez görgessen fel. Ha ott sincs, tegye vissza az üzenetmezőbe, és küldje el újra.
app-hub-connection-lost = Megszakadt a kapcsolat a gasho-hubbal.
app-resume-unknown = Megszakadt a kapcsolat, ezért lehet, hogy a munkamenet nem folytatódott.
app-stopped = Megszakítva
app-stop-failed = Nem sikerült megszakítani
app-task-not-stopped = Nem sikerült leállítani.
app-task-stop-failed = Nem sikerült leállítani
app-not-answered = Nem sikerült elküldeni a választ.
app-cancel-failed = Nem sikerült visszavonni
app-background-not-kept = Nem sikerült menteni, hogy nyitva van-e a háttérfeladatok listája. { $error }
app-skills-outdated = Ennek a munkaszervernek a gasho-daemonja túl régi ahhoz, hogy készségeket ajánljon. Frissítse a gasho-daemont.
app-skills-failed = Nem sikerült betölteni a készségeket: { $error }
app-skills-not-loaded = ismeretlen ok
app-skills-loading = Készségek betöltése…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = Ebben a munkamenetben nem lehet fájlt csatolni.
app-attach-remove = Ebben a munkamenetben nem lehet fájlt csatolni. Távolítsa el a mellékleteket.
app-attach-pick = Csatolandó fájlok kiválasztása
app-attach-pick-failed = Nem sikerült megnyitni a fájlválasztót: { $error }
app-save-where-failed = Nem sikerült megnyitni a mentési ablakot: { $error }
app-file-saved = Mentve: { $path }
app-file-not-saved = Nem sikerült menteni: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Nem sikerült betölteni a korábbi beszélgetéseket.
app-history-not-reopened = Nem sikerült újra megnyitni a beszélgetést.
app-history-read-failed = Nem sikerült betölteni az előzményeket. { $error }
app-history-resume-failed = Nem sikerült folytatni. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Nem sikerült kijelentkezni: { $error }
app-not-marked-read = Nem sikerült olvasottnak jelölni: { $error }
app-worktree-not-moved = Nem sikerült áthelyezni: „{ $worktree }” ({ $reason }).
app-sidebar-not-kept = Nem sikerült menteni az oldalsáv állapotát. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Használható
app-agent-logged-out = Nincs bejelentkezve
app-agent-unknown = Nem sikerült ellenőrizni
app-agy-missing = Nem található az „agy” parancs (tegye a PATH-ba, vagy adja meg a helyét a GASHO_AGY_BIN változóban)
app-agy-hub-outdated = A használatához frissítse a Gasho-szervert legalább { $version } verzióra

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Nyitott
app-ref-draft = Piszkozat
app-ref-done = Kész
app-ref-not-planned = Nem tervezett
app-ref-merged = Egyesítve
app-ref-closed = Lezárva
app-ref-issue-opened = megnyitotta: { $date }
app-ref-pr-opened = megnyitotta: { $date }
app-ref-pr-merged = · lezárva: { $date }
app-ref-files = { $count } fájl
app-ref-no-changes = Nincs módosítás
app-ref-sub-issues = Sub-issue-k: { $done }/{ $total }
app-ref-no-sub-issues = Nincs sub-issue
app-ref-comments = { $count } megjegyzés
app-ref-closed-on = Lezárva: { $date }
app-ref-missing = Nem található: #{ $number }
app-ref-failed = Nem sikerült betölteni a GitHubról
app-ref-gh-logged-out = A gh nincs bejelentkezve ezen a gépen. A megjelenítéshez futtassa a gh auth login parancsot egy terminálban.
app-ref-rate-limit = Elérte az API-korlátot. Próbálja újra egy kicsit később.
app-ref-gh-missing = A gh nincs telepítve ezen a gépen.

## Small parts

app-resize-tip = Átméretezés húzással (visszaállítás dupla kattintással)
app-undo = Visszavonás
app-badge = { $count } munkamenet vár Önre
app-desktop-comment = { $name } – natív alkalmazás

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Nem állapítható meg a beállításfájl helye (állítsa be ezt: { $variable })
app-config-failed = Nem lehet olvasni vagy írni a beállításfájlt: { $error }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Ennek az eszköznek a regisztrációja már nem érvényes. Regisztrálja újra.
app-hub-too-old = Ez a gasho-hub túl régi. A protokollja: { $protocol }, ez az alkalmazás pedig ezeket támogatja: { $from }–{ $to }.
app-hub-too-new = Ez a GPUI-alkalmazás túl régi. A gasho-hub protokollja: { $protocol }, ez az alkalmazás pedig ezeket támogatja: { $from }–{ $to }.
app-hub-url = Az URL elején http:// vagy https:// álljon: { $url }
app-hub-not-there = { $url } nem gasho-hubként válaszol ({ $why }). { $then }
app-hub-not-where-told = { $hub }, amelyre { $url } mutat, nem gasho-hubként válaszol ({ $why })
app-hub-no-answer = Nem lehet csatlakozni: { $error }
app-hub-unreachable = Nem lehet csatlakozni a gasho-hubhoz: { $error }
app-hub-status = { $what } ezt adta vissza: { $status }
app-hub-status-why = A gasho-hub ezt adta vissza: { $status } ({ $why })
app-hub-odd-answer = { $path } válasza nem a gasho-hubtól várt formátumú
app-hub-not-ok = { $path } ezt adta vissza: ok: false
app-hub-path-unread = { $path } nem olvasható: { $error }
app-hub-not-json = { $path } válasza nem { "{" }"hub"{ "}" } alakú JSON
app-hub-not-url = { $path } hub értéke nem URL: { $value }
app-hub-no-cookie = A gasho-hub válaszában nincs gasho_device cookie
app-hub-answer-unread = A válasz nem olvasható: { $error }
app-hub-file-unread = Nem sikerült beolvasni a fájlt ({ $status })
app-hub-file-unread-why = Nem sikerült beolvasni a fájlt ({ $status }): { $why }
app-hub-file-cut = Nem sikerült a teljes fájlt beolvasni: { $error }
app-hub-file-too-large = A fájl túl nagy (korlát: { $limit } MiB)
app-hub-image-failed = Nem sikerült beolvasni a képet: { $error }
app-hub-image-unread = Nem sikerült beolvasni a képet ({ $status })
app-hub-download-failed = Nem sikerült letölteni a fájlt ({ $status })
app-hub-download-failed-why = Nem sikerült letölteni a fájlt ({ $status }): { $why }
app-hub-save-cut = Nem sikerült a teljes fájlt menteni: { $error }
app-hub-save-not-placed = Nem sikerült a fájlt a mentés helyére tenni: { $error }
app-hub-no-temporary = Nem sikerült ideiglenes fájlt létrehozni
app-hub-no-temporary-why = Nem sikerült ideiglenes fájlt létrehozni: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = Nem lehet csatlakozni ide: { $url } ({ $error })
app-ws-cookie = A mentett token nem tehető cookie-ba
app-ws-no-wait = Nem sikerült előkészíteni a WebSocketre való várakozást: { $error }
app-ws-no-thread = Nem sikerült elindítani a WebSocket szálát: { $error }
app-ws-over = A kapcsolat a gasho-hubbal le van zárva
app-ws-handshake = A kézfogás túllépte az időkorlátot
app-ws-ping = A gasho-hub nem válaszol a pingekre
app-ws-closed = A gasho-hub lezárta a kapcsolatot
app-ws-closed-code = A gasho-hub lezárta a kapcsolatot ({ $code })
app-ws-closed-why = A gasho-hub lezárta a kapcsolatot ({ $code }: { $reason })
app-ws-kind = Ilyen típusú kapcsolatra nem lehet várakozni
app-ws-address = Nem található cím ehhez: { $host }
