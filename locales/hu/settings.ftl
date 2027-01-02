# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Beállítások
settings-none-found = Nincs egyező beállítás.
settings-agents-heading = Új munkamenetek alapértékei
settings-agents = Ügynökök

## 一般

settings-general = Általános
settings-general-value-on = Küldés Ctrl+Enterrel: be
settings-general-value-off = Küldés Ctrl+Enterrel: ki
settings-general-words = küldés Ctrl+Enterrel Enter új sor sortörés

settings-ctrl-enter-send = Küldés Ctrl+Enterrel
settings-ctrl-enter-send-description = Bekapcsolva az Enter új sort kezd az üzenetmezőben, és a Ctrl+Enter (macOS-en ⌘+Enter) küldi el az üzenetet. Kikapcsolva az Enter küld, és a Shift+Enter kezd új sort. Ez a beállítás csak ezen az eszközön érvényes.
settings-ctrl-enter-send-not-saved = Nem sikerült menteni az üzenetküldés módját. { $error }

## 表示

settings-display = Megjelenítés
settings-display-value = Beszélgetés szövege: { $size }px
settings-display-words = beszélgetés szövegmérete betűméret minta alapértelmezés visszaállítása

settings-theme = Téma
settings-theme-description = A teljes felület színei. Amíg nem választ témát, a bekapcsolt témabővítmény színei láthatók. Ez a beállítás csak ezen az eszközön érvényes.
settings-theme-gasho = Gasho (alapértelmezett)
settings-theme-light = Világos
settings-theme-not-saved = Nem sikerült menteni a témát. { $error }
settings-theme-plugin-note = A témát a Beállítások „Megjelenítés” részében választhatja ki.
settings-theme-words = téma színtéma színséma színek

settings-island-header = A fejléc megjelenítése Dynamic Islandként
settings-island-header-description = A munkamenet képernyőjének fejléce Dynamic Islandként lebeg a beszélgetés fölött. Általában össze van csukva, és akkor nyílik ki, ha rámutat. Ez a beállítás csak ezen az eszközön érvényes.
settings-island-header-not-saved = Nem sikerült menteni a fejléc beállítását. { $error }

settings-text-size = A beszélgetés szövegmérete
settings-text-size-description = A munkamenet képernyőjén látható beszélgetés szövege. Az üzenetmező nem változik. Ez a beállítás csak ezen az eszközön érvényes.
settings-text-size-description-plugins = A munkamenet képernyőjén látható beszélgetés és a bővítmények képernyőin olvasható szöveg. Az üzenetmező és a gombok nem változnak. Ez a beállítás csak ezen az eszközön érvényes.
settings-text-size-standard = { " " }(alapértelmezett)
settings-text-size-reset = Alapértelmezés visszaállítása
settings-text-size-smaller = Kisebb
settings-text-size-larger = Nagyobb
settings-text-size-sample = Minta
settings-text-size-not-saved = Nem sikerült menteni a szövegméretet. { $error }

settings-sample-request = A bejelentkezés gombját néha nem lehet megnyomni. Derítsd ki, miért, és javítsd ki
settings-sample-cause = A hibát a gombot letiltó feltétel okozta. Ha az e-mail-cím előtt vagy után **szóköz** volt, a feltétel érvénytelennek vette a címet.
settings-sample-trimmed = A cím előtti és utáni szóközök az ellenőrzés előtt már törlődnek
settings-sample-tested = Új teszt készült a `LoginForm` komponenshez

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Leírás: { $title }

## 通知

settings-notifications = Értesítések
settings-notifications-on = Be · { $count } típus
settings-notifications-off = Ki
settings-notifications-words = csengő asztali értesítések értesítés ezen az eszközön értesítések a kezdőlapon kész Önre vár utasításra kész hiba

settings-notify = Értesítés ezen az eszközön
settings-notify-description = Amíg a Gasho fut, a rendszerértesítések csak a munkamenet nevét és az értesítés típusát mutatják, a beszélgetés tartalmát soha. Amíg a Gasho az előtérben van, ezen az eszközön nem jelenik meg értesítés. Ez a beállítás csak ezen az eszközön érvényes.
settings-notify-choose = Bekapcsolás után kiválaszthatja, miről kapjon értesítést.
settings-notify-not-saved = Nem sikerült menteni az értesítési beállításokat. { $error }
settings-notify-not-shown = Nem sikerült értesítést megjeleníteni ezen az eszközön: { $why }

settings-home-notify = Értesítések a Kezdőlapon
settings-home-notify-description = A Kezdőlap listáján, a „Kezdőlap” melletti számban, valamint az oldalsáv és a lapok csengőin megjelenő típusok. A kikapcsolt típusú értesítések is megmaradnak. Azt, hogy melyik érkezik meg erre az eszközre, az „Értesítés ezen az eszközön” beállítás dönti el. Minden eszközön azonos.

settings-notify-done = Kész
settings-notify-done-note = Ha az ügynök befejezte a válaszát
settings-notify-permission = Önre vár
settings-notify-permission-note = Ha egy engedélykérés, kérdés vagy terv az Ön válaszára vár
settings-notify-idle = Utasításra kész
settings-notify-idle-note = Ha a válasz után egy ideig nem érkezik új utasítás
settings-notify-error = Hiba
settings-notify-error-note = Ha egy munkamenet hiba miatt leáll

## The agents' defaults

settings-agent-default = { $agent } alapértéke
settings-no-effort = Nincs Effort
settings-claude-words = alapértelmezett ügynök alapértelmezett modell alapértelmezett Effort Opus Fable Sonnet Haiku
settings-agent-words = alapértelmezett ügynök modell Effort
settings-qwen-words = alapértelmezett ügynök modell Effort gondolkodás nélkül
settings-defaults-words = alapértelmezett ügynök modell Effort árak

settings-default-agent = Legyen ez az alapértelmezett ügynök
settings-default-agent-claude = A „+” a Claude Code-ot indítja. Kikapcsol, ha másik ügynököt tesz alapértelmezetté. Minden eszközön azonos.
settings-default-agent-other = A „+” ezt indítja: { $agent }. Azokon a munkaszervereken, amelyeken { $agent } nem használható, a Claude Code indul. Ha kikapcsolja, ismét a Claude Code lesz az alapértelmezett. Minden eszközön azonos.
settings-defaults-agent = Alapértelmezett ügynök
settings-defaults-agent-description = A „+” ezt az ügynököt indítja. Azokon a munkaszervereken, amelyeken a kiválasztott ügynök nem használható, a Claude Code indul. Minden eszközön azonos.
settings-defaults-claude-description = Az új Claude Code-munkamenetek modellje és Effort-szintje, akár a képernyőről, akár bővítményből, akár a gasho-daemon session launch paranccsal indulnak. Ha a modellnek nincs ilyen szintje, a munkamenet a hozzá legközelebbivel indul. Indítás után az üzenetmezőben mindkettőt módosíthatja az adott munkamenetben. Újranyitáskor és elágaztatáskor nem érvényes. Minden eszközön azonos.
settings-defaults-pick-model = Modell kiválasztása
settings-defaults-models = { $agent } modelljei
settings-defaults-price = Be: { $input } $ · Ki: { $output } $
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Az új Claude Code-munkamenetek modellje, akár a képernyőről, akár bővítményből, akár a gasho-daemon session launch paranccsal indulnak. Indítás után az üzenetmezőben válthat modellt az adott munkamenetben. Újranyitáskor és elágaztatáskor nem érvényes. Minden eszközön azonos.
settings-claude-effort-description = Az új Claude Code-munkamenetek Effort-szintje. Ha a modellnek nincs ilyen szintje, a munkamenet a hozzá legközelebbivel indul. Újranyitáskor és elágaztatáskor nem érvényes. Minden eszközön azonos.
settings-agent-model-description = Az új { $agent }-munkamenetek modellje és Effort-szintje, akár a képernyőről, akár bővítményből, akár a gasho-daemon session launch paranccsal indulnak. Ha a munkaszerveren { $agent } valamelyiket nem ismeri, a munkamenet anélkül indul, és ezt a képernyőn jelzi. Újranyitáskor és elágaztatáskor nem érvényes. Minden eszközön azonos.
settings-agent-model-description-near = Az új { $agent }-munkamenetek modellje és Effort-szintje, akár a képernyőről, akár bővítményből, akár a gasho-daemon session launch paranccsal indulnak. Ha a munkaszerveren { $agent } nem ismeri a modellt, a munkamenet anélkül indul. Ha a modellnek nincs ilyen Effort-szintje, a legközelebbit használja. Mindkét esetet jelzi a képernyőn. Újranyitáskor és elágaztatáskor nem érvényes. Minden eszközön azonos.

settings-model-own = A munkaszerveren beállítottak szerint ({ $agent })
settings-model-not-listed = Nincs a listán
settings-model-not-anywhere = Egyik munkaszerver listáján sem szerepel
settings-model-not-on-pro = Pro csomagban nem érhető el
settings-more-models = További modellek
settings-no-fable-on-pro = Pro csomagot használó munkaszerveren a Fable nem használható. Ott a munkamenetek akkor is a Claude Code alapértelmezett modelljével indulnak, ha a Fable az alapértelmezett.
settings-no-models-yet = Nyisson meg egy { $agent }-munkamenetet, és utána itt választhat { $agent } modelljei közül.

settings-claude-effort-own = A Claude Code munkaszerveren lévő beállítása (effortLevel) szerint indul.
settings-agent-effort-own = { $agent } saját beállítása szerint indul.
settings-model-without-effort = Ennek a modellnek nincs Effort-szintje: { $model }.
settings-effort-none = Gondolkodás nélkül
settings-effort-none-note = Gondolkodás nélkül válaszol
settings-effort-minimal-note = Alig gondolkodik a válasz előtt
settings-effort-ultra-note = A legtovább gondolkodik, és magától részekre bontja a munkát

settings-default-model-gone = Az alapértelmezett modell („{ $model }”) egyik munkaszerveren sincs rajta { $agent } listáján. A munkamenetek helyette { $agent } saját alapértelmezett modelljével indulnak.
settings-default-effort-without = Ennek a modellnek nincs Effort-szintje: { $model }. A munkamenetek az alapértelmezett Effort („{ $effort }”) nélkül indulnak.
settings-default-effort-near = Az alapértelmezett Effort („{ $effort }”) ennél a modellnél nem érhető el: { $model }. A munkamenetek a hozzá legközelebbivel indulnak.
settings-default-effort-not-on-model = Az alapértelmezett Effort („{ $effort }”) ezzel a modellel nem használható: { $model }. A munkamenetek helyette { $agent } saját alapértelmezett Effort-szintjével indulnak.
settings-default-effort-not-on-any = Az alapértelmezett Effort („{ $effort }”) { $agent } egyik modelljével sem használható. A munkamenetek helyette { $agent } saját alapértelmezett Effort-szintjével indulnak.

## サイドバー

settings-sidebar = Oldalsáv
settings-sidebar-value-no-headings = Nincs worktree-címsor
settings-sidebar-value-headings = { $count } worktree-címsor
settings-sidebar-value-items = { $count } elem · { $hidden } rejtett
settings-sidebar-words = worktree-címsorok saját állapotok az oldalsáv elemei átrendezés további funkciók eredeti sorrend visszaállítása

settings-item-look = Az oldalsáv elemeinek megjelenése
settings-item-look-description = Hogyan jelenjenek meg az oldalsáv tetején lévő elemek a Kezdőlaptól a Beállításokig. Ez a beállítás csak ezen az eszközön érvényes.
settings-item-look-names = Névvel együtt
settings-item-look-standard = (alapértelmezett)
settings-item-look-tiles = Csak ikonok
settings-item-look-not-saved = Nem sikerült menteni az oldalsáv elemeinek megjelenését. { $error }
settings-item-look-words = az oldalsáv elemeinek megjelenése névvel együtt csak ikonok csempék

settings-items = Az oldalsáv elemei
settings-items-description = Átrendezés húzással vagy a ↑↓ gombokkal. Ha egy bővítmény által hozzáadott elemet kikapcsol, eltűnik az oldalsávról, de a „Beállítások” fölötti „További funkciók” alatt továbbra is megnyitható. Minden eszközön azonos.
settings-items-reset = Eredeti sorrend visszaállítása
settings-items-drag = Átrendezés húzással
settings-items-show = Megjelenítés az oldalsávon: { $item }
settings-items-of-gasho = A Gasho része
settings-items-of-plugin = { $plugin } bővítmény
settings-items-of-plugin-hidden = { $plugin } bővítmény · A „További funkciók” alatt
settings-items-more = További funkciók
settings-items-more-holds = { $count } rejtett elem van benne. Mindig a „Beállítások” fölött áll
settings-items-more-empty = Csak akkor jelenik meg, ha van rejtett elem
settings-items-last = Mindig az utolsó

settings-headings = Worktree-címsorok
settings-headings-description = Ezeket a címsorokat használja az oldalsáv, ha a worktree-ket „Saját állapotok” szerint csoportosítja. Ha ebben a sorrendben szeretné látni a címsorokat, nyissa meg az oldalsáv worktree-listájának ▤ menüjét, és válassza a „Saját állapotok” csoportosítást. A worktree-t a címsorra húzva sorolhatja be. Amelyik worktree nincs címsor alatt, vagy amelyiknek a címsorát törölték, az a lista végén, az „Egyéb” alatt jelenik meg. A címsorok és az alájuk sorolt worktree-k minden eszközön azonosak.
settings-headings-count = { $count } címsor
settings-headings-none = Még nincs címsor. Minden worktree az „Egyéb” alatt jelenik meg.
settings-headings-add = Címsor hozzáadása
settings-headings-delete = Törlés
settings-headings-too-long = A címsor neve legfeljebb { $max } karakter lehet.
settings-move-up = Feljebb
settings-move-down = Lejjebb

## プラグイン

settings-plugins = Bővítmények
settings-plugins-words = bővítmények beállításai
settings-orchestration-words = orkesztrátor szerepkörök modellek szerepkörönként jelöltek Effort szerepkör hozzáadása használati korlát kevés maradt modellek erősségei alapértelmezés visszaállítása

## バージョン

settings-versions = Verziók
settings-versions-words = verziók gasho-hub gasho-daemon gasho-gpui bővítmény-API másolás frissítés
settings-versions-hub = Gasho-szerver (gasho-hub)
settings-versions-build = Alkalmazásbuild
settings-versions-plugin-api = Bővítmény-API
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = Bővítmény-API { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Verziók másolása
settings-versions-copied = Másolva
settings-versions-update = Frissítés erre: { $version }
settings-versions-newer = Megjelent: { $version }
settings-versions-open-updates = A frissítések megnyitása az Eszközök képernyőn

## ログ

settings-logs = Naplók
settings-logs-words = log napló bejegyzés hiba figyelmeztetés exportálás
settings-logs-source = Megjelenített napló
settings-logs-level = Szint
settings-logs-level-all = Minden szint
settings-logs-level-info = Információ és afölött
settings-logs-level-warn = Figyelmeztetés és afölött
settings-logs-level-error = Csak hibák
settings-logs-since = Első nap
settings-logs-since-all = A kezdetektől
settings-logs-since-day = Kezdete: { $day }
settings-logs-until = Utolsó nap
settings-logs-until-all = A legújabbig
settings-logs-until-day = Vége: { $day }
settings-logs-search = Szűrés szavakra
settings-logs-refresh = Újratöltés
settings-logs-export = Exportálás
settings-logs-offline = A napló nem olvasható, mert nincs kapcsolat.
settings-logs-outdated = A napló olvasásához frissítendő: { $programs }
settings-logs-off = A naplózás ki van kapcsolva a beállításokban.
settings-logs-unreadable = Nem sikerült beolvasni a naplót.
settings-logs-no-answer = Nem érkezett válasz.
settings-logs-none = Nincs egyező sor.
settings-logs-empty = Még nincs napló.
settings-logs-end = Nincs régebbi napló.
settings-logs-searched = Eddig nincs egyező sor.
settings-logs-search-on = Keresés folytatása
settings-logs-skipped = Nem olvasható sorok: { $count }
settings-logs-saved = Mentve: { $file }
settings-logs-not-saved = Nem sikerült menteni: { $error }

## モニタ

settings-monitor = Figyelő
settings-monitor-words = hardver figyelő monitor CPU GPU memória lemez hálózat terhelés használat
settings-monitor-every = 2 másodpercenként frissül
settings-monitor-outdated = A megtekintéséhez frissítse a gasho-daemont és a Gasho-szervert.
settings-monitor-outdated-direct = A megtekintéséhez frissítse a gasho-daemont.
settings-monitor-behind = A frissítés szünetel, amíg az ablak egy másik mögött van.
settings-monitor-stopped = A frissítés leállt.
settings-monitor-cores = { $count } mag
settings-monitor-load = Terhelés { $load }
settings-monitor-disk = Lemez
settings-monitor-network = Hálózat
settings-monitor-read = Olvasás { $speed }
settings-monitor-written = Írás { $speed }
settings-monitor-received = Fogadott { $speed }
settings-monitor-sent = Küldött { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Csúcs { $speed }
settings-monitor-graph = Az elmúlt 5 perc: { $values }
settings-monitor-range = { $low } és { $high } között
settings-monitor-gpus-unreadable = A GPU értékei nem olvashatók
settings-monitor-no-gpu = Nincs GPU
settings-monitor-gpu-driver = A kihasználtság nem olvasható, mert az nvidia-smi nem érhető el
settings-monitor-gpu-permission = A kihasználtság jogosultság nélkül nem olvasható
settings-monitor-gpu-unsupported = Ennek a GPU-nak a kihasználtsága nem olvasható
settings-monitor-unreadable = Nem olvasható
settings-monitor-disk-space-unreadable = A felhasznált hely nem olvasható
settings-monitor-disk-speed-unreadable = Az olvasási és írási sebesség nem olvasható

## Errors

settings-file-missing = A beállításfájl nem található.
settings-not-saved = Nem sikerült menteni: { $error }
settings-refused = A Gasho-szerver elutasította.
settings-no-answer = Nem érkezett válasz.
