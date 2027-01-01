# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Gasho-szerver
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count } munkaszerver
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = Elérhető: { $version }
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Frissíthető: { $names }
# …or does not.
together-summary-can-close = Frissíthető: { $names }

## The dialog that asks before the updates start

together-ask-all-to = Frissít { $count } elemet { $version } verzióra?
# Where they do not all go to one version.
together-ask-all = Frissít { $count } elemet?
together-ask-together = A frissítések egyszerre futnak. Amíg be nem fejeződnek (1–2 perc), a Gasho nem használható. A munkamenetek tovább futnak.
together-ask-back = Ami nem indul el rendesen, az automatikusan visszaáll az előző verzióra.
# Only when this app is one of them.
together-ask-app-last = Utoljára ez az alkalmazás nyílik meg újra. Ha van el nem küldött szöveg, előtte megerősítést kér.
# The last line of the dialog of one card's update.
together-ask-lock = Amíg a frissítés be nem fejeződik, a Gasho nem használható.
together-ask-senju = Frissíti a gasho-senjut { $version } verzióra itt: „{ $name }”?
together-ask-senju-does = Telepíti az új verziót ({ $version }), átvált rá, és újraindítja a gasho-senjut. Ha ez nem sikerül, semmi sem változik.
together-ask-senju-meanwhile = Az újraindítás alatt (néhány másodperc) a munkamenetek nem tudják vezérelni ezt a Senjut.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } utasítás küldésre vár. A váltás az elküldése után történik meg. Ha 5 perc múlva is vár, ennek a munkaszervernek a frissítése elmarad.
   *[other] { $count } utasítás küldésre vár. A váltás az elküldésük után történik meg. Ha 5 perc múlva is marad várakozó, ennek a munkaszervernek a frissítése elmarad.
}
together-ask-requests = { $count ->
    [one] { $count } engedélykérés válaszra vár. Az újraindítás után a Gashóból már nem lehet rá válaszolni, ezért a terminálban vagy a hivatalos alkalmazásban válaszoljon.
   *[other] { $count } engedélykérés válaszra vár. Az újraindítás után a Gashóból már nem lehet rájuk válaszolni, ezért a terminálban vagy a hivatalos alkalmazásban válaszoljon.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = A változások megtekintése a GitHubon
together-ask-run = Frissítés

## The panel over the whole window while the updates run

together-lock-title = { $count } elem frissítése folyamatban
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Frissítés folyamatban: { $name }
# …or does not.
together-lock-title-one-close = Frissítés folyamatban: { $name }
together-lock-sub = Amíg a frissítés be nem fejeződik, a Gasho nem használható. A munkamenetek tovább futnak.
together-lock-leaving = Újranyitás az új verzióval ({ $version })…
together-lock-failed = Nem mindent sikerült erre frissíteni: { $version }
together-lock-failed-sub = { $count } még az előző verziót használja
together-lock-ready = Az új verzió ({ $version }) készen áll
together-lock-ready-sub = Az alkalmazás újranyitásakor elvesznek az el nem küldött szövegek.
together-lock-ready-sub-files = Az alkalmazás újranyitásakor elvesznek az el nem küldött szövegek és a fájlok nem mentett módosításai.
together-lock-done = Frissítve erre: { $version }
together-lock-later = Később
together-lock-reopen = Újranyitás
together-lock-close = Bezárás

## A line of the panel: the step one update is at

together-step-starting = A frissítés indítása
together-step-install = Az új verzió telepítése
together-step-check = Annak ellenőrzése, hogy el tud-e indulni
together-step-check-hub = Annak ellenőrzése, hogy el tud-e indulni, és meg tudja-e nyitni az adatbázist
together-step-wait = Várakozás a sorban álló utasítások elküldésére
together-step-drain = Várakozás a folyamatban lévő parancsok befejezésére
together-step-restart = Átváltás és újraindítás
together-step-restart-hub = Átváltás és újraindítás
together-step-trial = Az új verzió kipróbálása
# A step this version of the app does not know.
together-step-other = Folyamatban
together-step-download = Új verzió letöltése: { $version } ({ $percent }%)
together-step-checking = Új verzió ellenőrzése: { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Várakozás a többi frissítés befejezésére
together-step-ready = Az új verzió ({ $version }) készen áll
together-step-leaving = Újranyitás az új verzióval ({ $version })…
together-step-done = Frissítve

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Nem sikerült erre frissíteni: { $version } ({ $error }). Semmi sem változott.
together-failed-plain = Nem sikerült erre frissíteni: { $version }. Semmi sem változott.
together-rolled-back = { $from } nem indult el, ezért automatikusan visszaállt az előző: { $to }.
together-timed-out = A frissítés ({ $version }) 10 perc után sem fejeződött be, ezért a Gasho nem vár rá tovább.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Nem sikerült elindítani a frissítést erre: { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = Időközben újabb verzió jelent meg: { $version }. Indítsa el újra a frissítést.
together-not-answered = Nem érkezett válasz.
together-gone = Nem sikerült frissíteni, mert a regisztrációját visszavonták.

## A Senju's card

# In its 「…」.
together-senju-update = Frissítés erre: { $version }
together-senju-cannot = A Gashóból nem frissíthető.
