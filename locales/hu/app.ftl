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
app-notice-done = Kész
app-notice-permission = Önre vár
app-notice-idle = Utasításra kész
app-notice-error = Hiba miatt leállt
app-notification-open = Megnyitás

## Before the connection (src/ui/auth.rs)

app-connecting = Csatlakozás a Gasho-szerverhez…
app-connect-failed = Nem lehet csatlakozni a Gasho-szerverhez
app-connect-failed-note = Az újrapróbálkozás automatikus. Ha módosította az URL-címet, kattintson az „Újracsatlakozás” gombra.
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
app-list-unread-newer = Nem sikerült beolvasni a Gasho-szervertől (gasho-hub) kapott új listát. Az előző lista látható, ezért egyes adatok elavultak.
app-list-unread-first = Nem sikerült beolvasni a Gasho-szervertől (gasho-hub) kapott listát, ezért a munkaszerverek és a munkamenetek nem jeleníthetők meg.
app-list-unread-update = { $told } Frissítse a GPUI-alkalmazást és a Gasho-szervert a legújabb verzióra.
app-list-unread = Nem sikerült beolvasni a listát.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = Új verzió érhető el: { $version }. Ugyanúgy frissítse, ahogyan telepítette.
app-update-by-package = Új verzió érhető el: { $version }. Ezzel a paranccsal frissítheti az alkalmazást.
app-update-move-app = Új verzió érhető el: { $version }. Ha innen szeretné frissíteni, helyezze át az alkalmazást ({ $app }.app) az Alkalmazások mappába, és nyissa meg újra.
app-update-downloading = Új verzió letöltése: { $version } ({ $percent }%)
app-update-checking = Új verzió ellenőrzése: { $version }…
app-update-ready = Az új verzió ({ $version }) készen áll. Az alkalmazás újranyitásakor elvesznek az el nem küldött szövegek.
app-update-ready-unsaved = Az új verzió ({ $version }) készen áll. Az alkalmazás újranyitásakor elvesznek az el nem küldött szövegek és a fájlok nem mentett módosításai.
app-update-leave = Újranyitás
app-update-leaving = Újranyitás az új verzióval ({ $version })…
app-update-failed = Nem sikerült erre a verzióra frissíteni: { $version }. { $why }.
app-update-again = Újra
app-update-open-release = Kiadás megnyitása
app-update-did-not-start = Az új verzió ({ $version }) nem indult el, ezért az alkalmazás visszaállt az előzőre ({ $this }).
app-update-not-put = Nem sikerült az alkalmazást az új verzióra ({ $version }) cserélni, ezért a korábbi ({ $this }) nyílt meg újra.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Kezdőlap
app-worktree-not-listed = Ez a worktree nincs az oldalsávon.
app-worktree-empty = Ebben a worktree-ben nincs munkamenet. Indítson egyet a lapoktól jobbra lévő + gombbal, vagy nyisson meg újra egy korábbi beszélgetést a bal oldali előzményekből.
app-worktree-empty-without-tabs = Ebben a worktree-ben nincs munkamenet. Indítson egyet, vagy nyisson meg újra egy korábbi beszélgetést a fenti sor bal oldalán lévő előzményekből.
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
app-palette-next-session = Ugrás a következő munkamenetre
app-palette-no-next-session = Ez az utolsó munkamenet az oldalsávon.
app-palette-previous-session = Ugrás az előző munkamenetre
app-palette-no-previous-session = Ez az első munkamenet az oldalsávon.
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
app-folder-missing = Adjon meg egy mappát.
app-launched = Elindítva
app-launched-warning = Elindítva ({ $warning })
app-not-launched = Nem sikerült elindítani.
app-not-launched-in = Új munkamenet („{ $worktree }”): { $why }
app-unknown-reason = ismeretlen ok
app-register-folder-in-panel = Ezt a mappát az oldalsáv „Adattár hozzáadása” gombjával adhatja hozzá.
app-register-folder-in-menu = Ezt a mappát a szűrőmenü „Adattárak kezelése…” pontjában adhatja hozzá.

## The open session (src/ui/mod.rs)

app-send-failed = Nem sikerült elküldeni
app-not-sent = Nem sikerült elküldeni.
app-task-not-stopped = Nem sikerült leállítani.
app-not-answered = Nem sikerült elküldeni a választ.
app-cancel-failed = Nem sikerült visszavonni.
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

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Nem sikerült kijelentkezni: { $error }
app-worktree-not-moved = Nem sikerült áthelyezni: { $worktrees } ({ $reason }).
app-worktree-not-moved-first = „{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, „{ $worktree }”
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
app-settings-not-kept = Nem sikerült menteni a beállításokat. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Ez az eszköz nincs regisztrálva.
app-hub-shuts-out = A Gasho-szerver nem engedélyezi a csatlakozást ennek az eszköznek a hálózatáról. Ellenőrizze a szerver beállításait (GASHO_ALLOW_NETS), vagy használjon https:// kezdetű URL-címet.
app-hub-too-old = Ez a gasho-hub túl régi. A protokollja: { $protocol }, ez az alkalmazás pedig ezeket támogatja: { $from }–{ $to }.
app-hub-too-new = Ez a GPUI-alkalmazás túl régi. A gasho-hub protokollja: { $protocol }, ez az alkalmazás pedig ezeket támogatja: { $from }–{ $to }.
app-hub-url = Az URL elején http:// vagy https:// álljon: { $url }
app-hub-not-there = { $url } nem Gasho-szerverként válaszol ({ $why }). { $then }
app-hub-not-where-told = { $hub }, amelyre { $url } mutat, nem Gasho-szerverként válaszol ({ $why })
app-hub-unreachable = Nem lehet csatlakozni a Gasho-szerverhez.
app-hub-status = { $path } ezt adta vissza: { $status }
app-hub-status-alone = A Gasho-szerver ezt adta vissza: { $status }
app-hub-status-why = A Gasho-szerver ezt adta vissza: { $status } ({ $why })
app-hub-odd-answer = { $path } válasza nem a Gasho-szervertől várt formátumú
app-hub-not-ok = { $path } ezt adta vissza: ok: false
app-hub-not-json = { $path } válasza nem { "{" }"hub"{ "}" } alakú JSON
app-hub-not-url = { $path } hub értéke nem URL: { $value }
app-hub-redirect-not-followed = Az alkalmazás nem vált át magától arra a címre, ahová { $path } átirányít. Ha áthelyezte a szervert, regisztrálja újra az eszközt az új URL-címmel.
app-hub-not-followed = { $path } erre a címre mutat: { $hub }. Az alkalmazás nem vált át rá magától. Ha áthelyezte a szervert, regisztrálja újra az eszközt az új URL-címmel.
app-hub-no-cookie = A Gasho-szerver válaszában nincs gasho_device cookie
app-hub-refused-too-often = Túl sok próbálkozás. Várjon néhány percet, majd írja be újra a kódot.
app-hub-refused-code = A kód hibás, már felhasználták, vagy lejárt.
app-hub-refused = Hiba ({ $status }): { $why }
app-hub-answer-unread = A válasz nem olvasható: { $error }
app-hub-file-unread = Nem sikerült beolvasni a fájlt ({ $status })
app-hub-file-unread-why = Nem sikerült beolvasni a fájlt ({ $status }): { $why }
app-hub-file-cut = Nem sikerült a teljes fájlt beolvasni: { $error }
app-hub-file-cut-or-changed = A kapcsolat megszakadt, vagy a fájl olvasás közben megváltozott
app-hub-file-size-unknown = Nem sikerült megállapítani a fájl méretét
app-hub-file-refused = A munkaszerver nem tudta beolvasni ezt a fájlt (403)
app-hub-file-gone = A fájl nem található (törölték vagy áthelyezték)
app-hub-file-offline = Nem sikerült beolvasni a fájlt, mert a munkaszerver offline (503)
app-hub-file-no-answer = A munkaszerver nem válaszolt (504)
app-hub-file-too-large = A fájl túl nagy (korlát: { $limit } MiB)
app-hub-image-failed = Nem sikerült beolvasni a képet: { $error }
app-hub-image-unread = Nem sikerült beolvasni a képet ({ $status })
app-hub-download-failed = Nem sikerült letölteni a fájlt ({ $status })
app-hub-download-failed-why = Nem sikerült letölteni a fájlt ({ $status }): { $why }
app-hub-save-cut = Nem sikerült a teljes fájlt menteni: { $error }
app-hub-save-not-placed = Nem sikerült a fájlt a mentés helyére tenni: { $error }
app-hub-no-temporary = Nem sikerült ideiglenes fájlt létrehozni
app-hub-no-temporary-why = Nem sikerült ideiglenes fájlt létrehozni: { $error }
app-hub-no-connection = Nem lehet csatlakozni a gasho-hubhoz: { $error }
app-hub-component-refused = Nem sikerült letölteni a komponenst ({ $status })
app-hub-component-refused-why = Nem sikerült letölteni a komponenst ({ $status }): { $why }
app-hub-component-failed = Nem sikerült letölteni a komponenst: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = Folyamatban van egy másik frissítés. Várja meg, amíg befejeződik.
app-update-unreachable = Nem lehet csatlakozni a letöltési forráshoz: { $error }
app-update-status = A letöltési forrás ezt adta vissza: { $status }
app-update-answer-unread = A letöltési forrás válasza nem olvasható: { $error }
app-update-cut = A letöltés megszakadt: { $error }
app-update-no-folder = Nem lehet mappát létrehozni a frissítéshez: { $error }
app-update-no-lock = Nem lehet megszerezni a frissítés zárolását: { $error }
app-update-not-written = Nem lehet menteni a letöltött fájlt: { $error }
app-update-wrong-size = { $file } mérete { $came } B, de a letöltési forrás szerint { $told } B
app-update-wrong-sha256 = { $file } SHA-256 értéke nem egyezik a letöltési forrás által megadottal
app-update-not-unpacked = Nem lehet kicsomagolni: { $file } ({ $error })
app-update-bad-path = Az archívum linket vagy az archívumon kívülre mutató útvonalat tartalmaz: { $path }
app-update-without-app = { $file } nem tartalmazza ezt az alkalmazást
app-update-no-program = Az archívumban nincs futtatható fájl
app-update-not-run = Nem lehet futtatni az új verziót: { $error }
app-update-run-failed = Nem lehet futtatni az új verziót ({ $status })
app-update-says-nothing = Az új verzió nem adja meg, hogy melyik alkalmazás
app-update-says-unread = Az új verzió válasza nem olvasható
app-update-other-app = Az archívum tartalma { $found }, nem pedig { $told }
app-update-not-started = Nem lehet elindítani a frissítési folyamatot: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Nem lehet csatlakozni ide: { $url } ({ $error })
app-ws-cookie = A mentett token nem tehető cookie-ba
app-ws-no-wait = Nem sikerült előkészíteni a WebSocketre való várakozást: { $error }
app-ws-no-thread = Nem sikerült elindítani a WebSocket szálát: { $error }
app-ws-handshake = A kézfogás túllépte az időkorlátot
app-ws-ping = A gasho-hub nem válaszol a pingekre
app-ws-closed = A gasho-hub lezárta a kapcsolatot
app-ws-closed-code = A gasho-hub lezárta a kapcsolatot ({ $code })
app-ws-closed-why = A gasho-hub lezárta a kapcsolatot ({ $code }: { $reason })
app-ws-cut = Megszakadt a kapcsolat a gasho-hubbal
app-ws-kind = Ilyen típusú kapcsolatra nem lehet várakozni
app-ws-address = Nem található cím ehhez: { $host }
app-ws-full = Nem sikerült elküldeni, mert a gasho-hub nem fogad üzeneteket
app-ws-too-large = Nem sikerült elküldeni az üzenetet, mert túl nagy

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = Az oldalon nincs gashoHost
app-page-version = A gashoHost verziói nem egyeznek (az oldalé: { $page }, ezé az alkalmazásé: { $app })
app-page-stopped = Az alkalmazás leállt: { $error }
app-page-no-reason = Az oldal nem adott meg okot
app-page-no-answer = Az oldal nem válaszolt
app-direct-registers-both = A gépen futó gasho-daemon is regisztrálva lesz, a címsorok és a beállítások pedig megmaradnak.
app-direct-back = Használat regisztráció nélkül
app-direct-moved = A gépen futó gasho-daemon regisztrálva lett egy Gasho-szerveren. A folytatáshoz regisztrálja ezt az eszközt is.
app-direct-not-registered = Nem sikerült regisztrálni a gépen futó gasho-daemont: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Az Android-alkalmazás nem adott meg hostot
