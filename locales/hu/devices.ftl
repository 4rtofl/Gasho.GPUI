# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Eszközök
devices-machines = Munkaszerverek
devices-browsers = Böngészők
devices-add-machine = Munkaszerver regisztrálása
devices-add-browser = Böngésző regisztrálása
devices-shown-once-connected = A Gasho-szerverhez való csatlakozás után jelenik meg.
devices-no-machines = Még nincs munkaszerver
devices-no-senju = Még nincs Senju

## The sentence at the top, and what it offers

devices-see-changes = Változások
devices-update-all = Összes frissítése ({ $count })
devices-updating-all = Frissítés ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Frissítés erre a verzióra: { $version }
devices-lost-machine = Nem érhető el: { $name }
devices-lost-machine-latin = Nem érhető el: { $name }
devices-lost-machine-since = Több mint 2 perce indult újra
devices-lost-hub = Nem érhető el a Gasho-szerver
devices-lost-hub-since = Több mint 2 perce indult újra
devices-offline = Nincs kapcsolat a Gasho-szerverrel
devices-offline-note = Az aktuális állapot az újracsatlakozás után jelenik meg
devices-some-not-updated = Nem mindent sikerült frissíteni
devices-some-not-updated-to = Nem mindent sikerült erre frissíteni: { $version }
devices-still-previous = { $count } még az előző verziót használja
devices-not-logged-in = Nincs bejelentkezve ide: { $agent }
devices-not-logged-in-note = { $agent } nem használható itt: { $machine }
devices-db-failing = A Gasho-szerver nem tud írni az adatbázisába
devices-db-failing-note = Közben az események, az értesítések és a műveletek nem rögzülnek
devices-checking = A legújabb verziók keresése
devices-update-out = Elérhető: { $version }
devices-can-update = Frissíthető: { $names }
devices-update-by-command = Magán a gépen, paranccsal frissíthető: { $names }
devices-machine-count = { $count } munkaszerver
devices-updated-to = Frissítve erre: { $version }
devices-does-not-check = Ez a Gasho-szerver nem keresi a legújabb verziókat
devices-check-failed = Nem sikerült megkeresni a legújabb verziókat
devices-latest-unknown = A legújabb verziók még nem ismertek
devices-all-latest = Minden naprakész
devices-checked = Ellenőrizve: { $ago }
devices-check-now = Ellenőrzés most

## The steps of an update

devices-step-install = Az új verzió telepítése
devices-step-check = Annak ellenőrzése, hogy el tud-e indulni
devices-step-wait = Várakozás a sorban álló utasítások elküldésére
devices-step-restart = Átváltás és újraindítás
devices-step-trial = Az új verzió kipróbálása
devices-step-unknown = Folyamatban
devices-hub-step-check = Annak ellenőrzése, hogy el tud-e indulni, és meg tudja-e nyitni az adatbázist
devices-hub-step-drain = Várakozás a folyamatban lévő parancsok befejezésére
devices-hub-step-restart = Átváltás és újraindítás
devices-hub-step-trial = Az új verzió kipróbálása (kb. 1 perc; ha nem tud elindulni, automatikusan visszaáll az előző verzió)
devices-trial = Az új verzió kipróbálása (ha nem tud elindulni, automatikusan visszaáll az előző verzió)
devices-trial-for = Az új verzió kipróbálása (kb. { $length }; ha nem tud elindulni, automatikusan visszaáll az előző verzió)
devices-minutes = { $count } perc
devices-seconds = { $count } másodperc

## The cards

devices-hub-version-unknown = gasho-hub · ismeretlen verzió
devices-version-unknown = ismeretlen verzió
devices-not-connected-yet = Még nem csatlakozott
devices-this-device = Ez az eszköz
devices-last-seen = Utolsó csatlakozás
devices-queued = Sorban áll

## What a card says when something is to be done about it

devices-lost-machine-note = Több mint 2 perce indult újra, de még mindig nem érhető el. Nézze meg a munkaszerver naplóját.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Több mint 2 perce indult újra, de még mindig nem érhető el. Nézze meg a naplót a Gasho-szerver gépén.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Ez a verzió nem frissíthető a Gashóból. Frissítse egyszer ezzel a paranccsal, és onnantól a Gasho is tudja frissíteni.
devices-machine-install-to = Ez a verzió a Gashóból nem frissíthető erre: { $version }. Frissítse egyszer ezzel a paranccsal, és onnantól a Gasho is tudja frissíteni.
devices-hub-install = Ez a verzió nem frissíthető a Gashóból. Futtassa egyszer ezt a parancsot, és onnantól a Gasho is tudja frissíteni.
devices-cannot-update = A Gashóból nem frissíthető.
devices-update-failed = Nem sikerült erre frissíteni: { $version } ({ $ago }). Semmi sem változott.
devices-rolled-back = { $from } nem indult el, ezért automatikusan visszaállt az előző: { $to } ({ $ago }).
devices-db-failed = Az adatbázis (hub.db) nem írható (ennyi ideje: { $elapsed }; legutóbbi hiba: { $ago }). A képernyők továbbra is frissülnek és működnek, de közben az események, az értesítések és a műveletek nem rögzülnek. Ellenőrizze a Gasho-szerver gépén a szabad lemezterületet, és azt, hogy írható-e a hub.db.
devices-codex-old = Régebbi, mint a Gashóval tesztelt verzió ({ $version })
devices-agy-missing = Nem található az „agy” parancs (tegye a PATH-ba, vagy adja meg a helyét a GASHO_AGY_BIN változóban)
devices-agy-needs-hub = A használatához frissítse a Gasho-szervert legalább { $version } verzióra

## The menu of a card

devices-menu-update = Frissítés erre: { $version }
devices-menu-revert = Visszaállítás erre: { $version }
devices-unregister = Regisztráció visszavonása

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Frissíti a gasho-daemont { $version } verzióra itt: „{ $name }”?
devices-revert-machine-title = Visszaállítja a gasho-daemont { $version } verzióra itt: „{ $name }”?
devices-update-hub-title = Frissíti a Gasho-szervert { $version } verzióra?
devices-revert-hub-title = Visszaállítja a Gasho-szervert { $version } verzióra?
devices-update-all-title = Frissít { $count } elemet?
devices-update-all-title-to = Frissít { $count } elemet { $version } verzióra?
devices-update-run = Frissítés
devices-revert-run = Visszaállítás
devices-update-starting = Indítás…
devices-changes-since = Változások a GitHubon ({ $version } óta)
devices-changes-tip = A változások megtekintése a GitHubon
devices-machine-switches = Átvált a már telepített verzióra ({ $version }), és újraindítja a gasho-daemont.
devices-machine-installs = Telepíti az új verziót ({ $version }), ellenőrzi, hogy el tud-e indulni, majd átvált rá, és újraindítja a gasho-daemont. Ha ez nem sikerül, semmi sem változik.
devices-machine-restart = A munkamenetek tovább futnak. Az újraindítás alatt (kb. 10 másodperc) a Gasho nem kap adatot erről a munkaszerverről.
devices-machine-goes-back = Ha az új verzió nem indul el rendesen (leáll, mielőtt eltelik { $length }), automatikusan visszaáll az előző verzió.
devices-inputs-wait = { $count ->
    [one] { $count } utasítás küldésre vár. A váltás az elküldése után történik meg. Ha 5 perc múlva is vár, a frissítés elmarad.
   *[other] { $count } utasítás küldésre vár. A váltás az elküldésük után történik meg. Ha 5 perc múlva is marad várakozó, a frissítés elmarad.
}
devices-inputs-wait-one = { $count ->
    [one] { $count } utasítás küldésre vár. A váltás az elküldése után történik meg. Ha 5 perc múlva is vár, ennek a munkaszervernek a frissítése elmarad.
   *[other] { $count } utasítás küldésre vár. A váltás az elküldésük után történik meg. Ha 5 perc múlva is marad várakozó, ennek a munkaszervernek a frissítése elmarad.
}
devices-requests-wait = { $count ->
    [one] { $count } engedélykérés válaszra vár. Az újraindítás után a Gashóból már nem lehet rá válaszolni, ezért a terminálban vagy a hivatalos alkalmazásban válaszoljon.
   *[other] { $count } engedélykérés válaszra vár. Az újraindítás után a Gashóból már nem lehet rájuk válaszolni, ezért a terminálban vagy a hivatalos alkalmazásban válaszoljon.
}
devices-hub-switches = Átvált a már telepített verzióra ({ $version }), és újraindítja a Gasho-szervert.
devices-hub-installs = Telepíti az új verziót ({ $version }), ellenőrzi, hogy el tud-e indulni, és meg tudja-e nyitni az adatbázist (annak egy másolatát), majd átvált rá, és újraindítja a Gasho-szervert. Ha ez nem sikerül, semmi sem változik.
devices-hub-drains = Az újraindítás előtt megvárja, amíg a folyamatban lévő parancsok befejeződnek (küldés egy munkamenetnek, indítás, bővítmény hozzáadása stb.). Közben nem fogad új parancsot, és ha 2 perc után sem végeztek, a frissítés elmarad.
devices-hub-restart = Az újraindítás alatt (néhány másodperc) nem lehet a Gashóhoz csatlakozni. A munkamenetek tovább futnak a munkaszervereken.
devices-hub-goes-back = Ha az új verzió nem indul el rendesen (1 percen belül leáll), automatikusan visszaáll az előző verzió.
devices-hub-reloads = A megnyitott oldalak az újracsatlakozás után az új képernyőkkel töltődnek be újra. Ha az üzenetmezőben elküldetlen szöveg van, az oldal az újratöltés előtt rákérdez.
devices-update-all-note = A frissítés fentről lefelé halad. A munkamenetek tovább futnak. Ha elhagyja ezt a képernyőt, a hátralévők nem frissülnek.

## Why an update did not go

devices-already-starting = A frissítés már indul
devices-start-unconfirmed = Nem sikerült megerősíteni, hogy a frissítés elindult.
devices-start-failed = Nem sikerült elindítani a frissítést.
devices-start-failed-why = Nem sikerült elindítani a frissítést
devices-not-started = Nem sikerült elindítani a frissítést erre: { $version }. { $why }
devices-gave-up = A frissítés ({ $version }) 10 perc után sem fejeződött be, ezért a többi nem várta meg.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Az eszközök listáján és az oldalsávon megjelenő nevet módosítja. Minden eszközön ugyanaz a név látszik.
devices-rename-note = Az eszközök listáján megjelenő nevet módosítja. Minden eszközön ugyanaz a név látszik.
devices-unregistering = Visszavonás…
devices-unregister-this-title = Visszavonja ennek az eszköznek a regisztrációját?
devices-unregister-this-note = Ezt az eszközt használja most („{ $name }”). A visszavonás után a regisztrációs képernyő jelenik meg, és a Gasho itt csak újabb regisztráció után használható.
devices-unregister-title = Visszavonja a regisztrációt: { $device }?
devices-unregister-note = Csak újabb regisztráció után lesz ismét használható.
devices-named = „{ $name }” { $kind }
devices-kind-machine = munkaszerver
devices-kind-browser = böngésző

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Eszköz regisztrálása
devices-tab-browser = Böngésző
devices-tab-machine = Munkaszerver
devices-code-new = Kód kérése
devices-code-issuing = Kód kérése…
devices-code-failed = Nem sikerült kódot kérni.
devices-code-left = Még { $time }
devices-code-expired = Lejárt
devices-code-again = Új kód kérése
devices-register-browser = Nyissa meg a Gashót az új eszközön, és írja be ezt a kódot.
devices-register-machine = Futtassa ezt a parancsot a regisztrálni kívánt gépen.
devices-register-copy = Regisztrációs kód másolása

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] { $count } beszélgetésben leállt a Claude Code. A beszélgetés a Gashóban a lapoktól balra lévő korábbi beszélgetések közül nyitható meg újra.
   *[other] { $count } beszélgetésben leállt a Claude Code. A beszélgetések a Gashóban a lapoktól balra lévő korábbi beszélgetések közül nyithatók meg újra.
}
