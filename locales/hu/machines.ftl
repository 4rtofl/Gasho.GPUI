# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = A Gasho App frissíthető
machines-can-update-both = A Gasho App és { $count } gép frissíthető
machines-can-update = { $count } gép frissíthető
machines-update-all = Összes frissítése
machines-checking = A legújabb verziók keresése
machines-all-latest = Minden naprakész
machines-updating = Frissítés folyamatban
machines-restarting = Újraindítás folyamatban
machines-coming = A Daemon telepítése

## The page of a machine

machines-not-reached = Ha az áramellátás és a hálózat rendben van, indítsa újra a Daemont.
machines-restart = Daemon újraindítása
machines-software = Szoftverek
machines-screen = Képernyővezérlés
machines-connection = Kapcsolat és verziók
machines-edit = Szerkesztés
machines-unregister-title = Visszavonja a regisztrációt: „{ $name }”?

## The devices that are no machine

machines-devices = További eszközök
machines-device-add = Eszköz hozzáadása
machines-devices-none = Nincsenek regisztrált eszközök.
machines-device-add-title = Eszköz hozzáadása
machines-device-add-note = Nyissa meg a Gashót az új eszközön, és írja be a közvetítőszerver címét és ezt a kódot.
machines-device-address = Cím
machines-device-code = Regisztrációs kód

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Frissít { $version } verzióra?
machines-update-one = Frissíti erre a verzióra: { $version }? ({ $name })
machines-update-one-close = Frissíti erre a verzióra: { $version }? ({ $name })
machines-update-lock = Amíg a frissítés be nem fejeződik (1–2 perc), a Gasho nem használható.
machines-update-goes-on = A munkamenetek tovább futnak.
machines-update-app-last = Utoljára a Gasho App nyílik meg újra.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = gépek frissítés Gasho App Daemon Senju ügynökök bejelentkezés regisztrációs kód
machines-shown-once-connected = A közvetítőszerverhez való csatlakozás után jelenik meg.
machines-none = Még nincs gép
machines-count = { $count } gép
machines-lost-relay = Nem érhető el a közvetítőszerver
machines-offline = Nincs kapcsolat a közvetítőszerverrel
machines-db-failing = A közvetítőszerver nem tud írni az adatbázisába
machines-does-not-check = Ez a közvetítőszerver nem keresi a legújabb verziókat
machines-lost-note = Több mint 2 perce indult újra, de még mindig nem érhető el. Nézze meg a gép naplóját.
machines-lost-relay-note = Több mint 2 perce indult újra, de még mindig nem érhető el. Nézze meg a naplót a közvetítőszerver gépén.
machines-db-failed = Az adatbázis (hub.db) nem írható (ennyi ideje: { $elapsed }; legutóbbi hiba: { $ago }). A képernyők továbbra is frissülnek és működnek, de közben az események, az értesítések és a műveletek nem rögzülnek. Ellenőrizze a közvetítőszerver gépén a szabad lemezterületet, és azt, hogy írható-e a hub.db.
machines-agy-needs-relay = A használatához frissítse a közvetítőszervert legalább { $version } verzióra
machines-update-relay-title = Frissíti a közvetítőszervert { $version } verzióra?
machines-revert-relay-title = Visszaállítja a közvetítőszervert { $version } verzióra?
machines-restart-note = A munkamenetek tovább futnak. Az újraindítás alatt (kb. 10 másodperc) a Gasho nem kap adatot erről a gépről.

machines-gassho-on = Gassho mód bekapcsolva
machines-gassho-turn-off = Kikapcsolás
machines-gassho-switched-on = A Gassho mód bekapcsolva. A válaszokban a 🙏 lesz az egyetlen emoji.
machines-gassho-switched-off = A Gassho mód kikapcsolva.
machines-gassho-not-saved = Nem sikerült menteni a Gassho mód beállítását. { $error }
