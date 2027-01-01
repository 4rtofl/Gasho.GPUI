# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orkesztráció

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Ez a munkamenet lesz az orkesztrátor: más ügynökök és modellek munkameneteinek ad munkát, és összesíti az eredményeiket.
orchestration-commander-model = Az orkesztrátor modellje
orchestration-launch = Indítás orkesztrációval…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } ({ $agent })
orchestration-limit-of-account = { $limit } ({ $agent }, { $account })
orchestration-limit-of-model = { $model } korlátja
orchestration-reached = { $limit } elérve.
orchestration-used = { $limit }: { $percent }% felhasználva.
orchestration-near = { $limit } majdnem elérve.
orchestration-as-reached = { $limit } elérve
orchestration-as-used = { $limit }: { $percent }% felhasználva
orchestration-as-near = { $limit } majdnem elérve
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Már nullázódott.
orchestration-stays-once-usable = Ebben a beszélgetésben folytathatja a munkát, amint a modell újra használható
orchestration-stays-after-reset = A nullázódás után ebben a beszélgetésben folytathatja a munkát
orchestration-stays = Változatlanul ebben a beszélgetésben folytathatja a munkát
orchestration-not-switched = „Váltás nélkül”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Átadás új orkesztrátornak
orchestration-handoff-about = Az „Átadás” gombbal a kiválasztott modell lesz az új orkesztrátor. Megkapja, hol tartanak a lépések, átveszi a folyamatban lévő munkát, és folytatja. Ez a beszélgetés megmarad.
orchestration-handoff-none = Most egyetlen modell sem tudja átvenni a munkát: mindegyik vagy nem használható, vagy közel jár a használati korlátjához. Ez a beszélgetés megmarad.
orchestration-handoff-best = Ajánlott
orchestration-handoff-keep = Váltás nélkül
orchestration-handoff-go = Átadás
orchestration-handoff-going = Átadás…
orchestration-handoff-failed = Nem sikerült. Próbálja újra.
orchestration-handoff-notice = „{ $session }” átadása: { $says }
orchestration-rerouted = Modellváltás: { $from } → { $to }
orchestration-trust = A mappa megbízhatósága
orchestration-trust-asks = Megbízhatónak jelöli ezt a mappát, és elindítja ezt: „{ $name }”?
orchestration-trust-about = Ha megbízhatónak jelöli, a Claude Code olvashatja és írhatja a mappa fájljait, és parancsokat futtathat. A mappa beállításai és hookjai kérdés nélkül is lefuthatnak. A Claude Code megjegyzi a választását, és többé nem kérdez rá.
orchestration-trust-changed = A Claude Code figyelmeztetései megváltoztak, ezért a mappa még nem megbízható. Nézze át az új figyelmeztetéseket, és válaszoljon újra.
orchestration-trust-refusing = „Nem megbízható”: a feladat nem indul el, és az orkesztrátor értesül róla
orchestration-trust-refuse = Nem megbízható
orchestration-trust-go = Megjelölés megbízhatóként és indítás
orchestration-trust-going = Indítás…
orchestration-trust-notice = „{ $name }” mappájának megbízhatósága: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } nincs telepítve
orchestration-logged-out = Nincs bejelentkezve ide: { $agent }
orchestration-untold = Nem sikerült ellenőrizni { $agent } állapotát
orchestration-no-account = Ez az API-kapcsolat nem létezik

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count } szerepkör · { $changed }
orchestration-value-built-in = beépített
orchestration-value-changed = módosítva
orchestration-needs-update = Frissítés szükséges
orchestration-old-hub = Ehhez olyan Gasho-szerver (gasho-hub) kell, amely el tudja menteni ezeket a beállításokat. Ha itt szeretné módosítani őket, frissítse a gasho-hubot.
orchestration-old-daemon = Egyik munkaszerveren sincs olyan gasho-daemon, amely támogatja ezeket a beállításokat. Ha itt szeretné módosítani őket, frissítse a gasho-daemont.
orchestration-not-saved-yet = Az itt látható beállítások még nincsenek mentve. A többi eszköz és a gasho-daemon továbbra is a korábbi beállításokat használja.
orchestration-not-kept = Nem sikerült menteni: { $why }
orchestration-discard = Módosítások elvetése
orchestration-save-again = Mentés újra
orchestration-reset = Alapértelmezés visszaállítása
orchestration-reset-ask = Törli az összes orkesztrációs beállítást, és visszaállítja a beépített alapértékeket? A hozzáadott szerepkörök és az átírt erősségek is törlődnek.
orchestration-reset-confirm = Beépített alapértékek visszaállítása

## Its orchestrator

orchestration-commander = Orkesztrátor
orchestration-commander-about = Az előre kiválasztott modell, ha új munkamenet indításakor bekapcsolja az „Orkesztráció” lehetőséget
orchestration-commander-none = Nincs megadva (indításkor választható ki)
orchestration-own-model = Alapértelmezett modell
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (API-kapcsolat)
orchestration-api-of = { $agent } API-kapcsolata

## Its roles

orchestration-roles = Modellek szerepkörönként
orchestration-roles-about = Az orkesztrátor által kiosztott munka szerepkörei. A szerepkört felülről lefelé az első használható jelölt kapja meg. Minden eszközön azonos.
orchestration-role = Szerepkör
orchestration-role-model = Modell
orchestration-role-and-model = Szerepkör és modell
orchestration-role-own = Egyéni
orchestration-role-changed = Módosítva
orchestration-role-no-model = Most egyetlen modell sem használható
orchestration-role-others = +{ $count } további
orchestration-passed = { $model }: { $why }
orchestration-unread = A gasho-daemon akkor olvassa be { $agent } modelljeinek listáját, amikor először ad neki munkát
orchestration-unread-short = Még nem tudni, hogy használható-e
orchestration-role-reset = Szerepkör visszaállítása
orchestration-role-delete = Szerepkör törlése
orchestration-candidate-add = Modell hozzáadása…
orchestration-candidate-remove = Eltávolítás a jelöltek közül
orchestration-role-new = Szerepkör hozzáadása
orchestration-role-new-name = A szerepkör neve (pl. Fordítás)
orchestration-role-new-model = Modell…
orchestration-role-new-add = Hozzáadás
orchestration-role-no-name = Adja meg a szerepkör nevét.
orchestration-role-there = „{ $name }” már létezik.
orchestration-role-pick-model = Válasszon modellt a szerepkörhöz.
orchestration-role-too-many = A módosított és a hozzáadott szerepkörök száma együtt legfeljebb { $max } lehet.

## The Effort of a role

orchestration-effort-recommended = Ajánlott
orchestration-effort-recommended-of = Ajánlott ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Rögzített
orchestration-effort-as-role = A szerepkör szerint
orchestration-effort-fixed-about = Ezen a szinten fut, bárhogy dönt is az orkesztrátor. Ha a modellnek nincs ilyen szintje, egy hozzá közelit használ.
orchestration-effort-about = Az orkesztrátor a munka nehézsége alapján dönt.
orchestration-effort-usual-about = Általában { $usual }. Az orkesztrátor a munkához igazíthatja.
orchestration-effort-range-about = Általában { $usual }, nehéz munkánál { $hard }. Az orkesztrátor módosíthatja.

## What the models are good at

orchestration-models = A modellek erősségei
orchestration-models-about = Az orkesztrátor ezt olvassa el, amikor modellt választ a munkához. Minden eszközön azonos.
orchestration-models-others = További modellek ({ $count })
orchestration-models-none = Még nincs megadva semmi
orchestration-tags = Erősségek (vesszővel elválasztva)
orchestration-tags-example = pl. gyorsaság, kutatás
orchestration-tags-too-many = Legfeljebb { $max } erősség adható meg.
orchestration-tag-too-long = Egy erősség legfeljebb { $max } karakter lehet.
orchestration-note = Megjegyzések
orchestration-note-example = pl. Jó a Rust-kód véleményezésében
orchestration-model-reset = Beépített visszaállítása
orchestration-model-clear = Törlés

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Ha közel a használati korlát
orchestration-limits-about = A korlát mekkora részének felhasználása után kerüljön a munka másik modellhez, hogy ne álljon le. A kiosztott munka automatikusan vált, az orkesztrátor váltása előtt viszont kérdés jelenik meg. Minden eszközön azonos.
orchestration-limits-worker = Kiosztott munka
orchestration-limits-worker-about = Ennyi felhasználása után a munka automatikusan a szerepkör következő jelöltjéhez kerül
orchestration-limits-commander-about = Ennyi felhasználása után a beszélgetésben kérdés jelenik meg arról, hogy átadja-e a munkát egy másik modellnek
orchestration-limits-default = { $share }% (alapértelmezett)
