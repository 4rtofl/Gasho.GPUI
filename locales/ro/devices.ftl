# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Dispozitive
devices-machines = Servere de lucru
devices-browsers = Browsere
devices-add-machine = Înregistrează un server de lucru
devices-add-browser = Înregistrează un browser
devices-shown-once-connected = Se afișează după conectarea la serverul Gasho.
devices-no-machines = Niciun server de lucru deocamdată
devices-no-senju = Niciun Senju deocamdată

## The sentence at the top, and what it offers

devices-see-changes = Vezi modificările
devices-update-all = Actualizează tot ({ $count })
devices-updating-all = Se actualizează ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Se actualizează la { $version }
devices-lost-machine = Nu se poate contacta { $name }
devices-lost-machine-latin = Nu se poate contacta { $name }
devices-lost-machine-since = A repornit în urmă cu peste 2 minute
devices-lost-hub = Nu se poate contacta serverul Gasho
devices-lost-hub-since = A repornit în urmă cu peste 2 minute
devices-offline = Nu există conexiune la serverul Gasho
devices-offline-note = Starea curentă va apărea după reconectare
devices-some-not-updated = Unele nu au putut fi actualizate
devices-some-not-updated-to = Unele nu au putut fi actualizate la { $version }
devices-still-previous = { $count ->
    [one] { $count } are încă versiunea anterioară
    [few] { $count } au încă versiunea anterioară
   *[other] { $count } au încă versiunea anterioară
}
devices-not-logged-in = Neautentificat în { $agent }
devices-not-logged-in-note = { $agent } nu poate fi folosit pe { $machine }
devices-db-failing = Serverul Gasho nu poate scrie în baza sa de date
devices-db-failing-note = Între timp, evenimentele, notificările și acțiunile nu sunt înregistrate
devices-checking = Se caută cele mai noi versiuni
devices-update-out = { $version } este disponibilă
devices-can-update = Se pot actualiza: { $names }
devices-update-by-command = Se actualizează cu o comandă rulată chiar pe computerul respectiv: { $names }
devices-machine-count = { $count ->
    [one] { $count } server de lucru
    [few] { $count } servere de lucru
   *[other] { $count } de servere de lucru
}
devices-updated-to = Actualizat la { $version }
devices-does-not-check = Acest server Gasho nu caută cele mai noi versiuni
devices-check-failed = Nu s-au putut căuta cele mai noi versiuni
devices-latest-unknown = Cele mai noi versiuni nu sunt încă cunoscute
devices-all-latest = Totul este actualizat
devices-checked = Verificat { $ago }
devices-check-now = Verifică acum

## The steps of an update

devices-step-install = Se instalează versiunea nouă
devices-step-check = Se verifică dacă poate porni
devices-step-wait = Se așteaptă trimiterea prompturilor din coadă
devices-step-restart = Se comută și se repornește
devices-step-trial = Se testează versiunea nouă
devices-step-unknown = În curs
devices-hub-step-check = Se verifică dacă poate porni și deschide baza de date
devices-hub-step-drain = Se așteaptă terminarea comenzilor în curs
devices-hub-step-restart = Se comută și se repornește
devices-hub-step-trial = Se testează versiunea nouă (circa 1 minut; dacă nu poate porni, se revine automat la versiunea anterioară)
devices-trial = Se testează versiunea nouă (dacă nu poate porni, se revine automat la versiunea anterioară)
devices-trial-for = Se testează versiunea nouă (circa { $length }; dacă nu poate porni, se revine automat la versiunea anterioară)
devices-minutes = { $count ->
    [one] { $count } minut
    [few] { $count } minute
   *[other] { $count } de minute
}
devices-seconds = { $count ->
    [one] { $count } secundă
    [few] { $count } secunde
   *[other] { $count } de secunde
}

## The cards

devices-hub-version-unknown = gasho-hub · versiune necunoscută
devices-version-unknown = versiune necunoscută
devices-not-connected-yet = Încă neconectat
devices-this-device = Acest dispozitiv
devices-last-seen = Ultima conectare
devices-queued = În așteptare

## What a card says when something is to be done about it

devices-lost-machine-note = A repornit în urmă cu peste 2 minute și încă nu poate fi contactat. Verificați jurnalul serverului de lucru.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = A repornit în urmă cu peste 2 minute și încă nu poate fi contactat. Verificați jurnalul pe computerul serverului Gasho.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Această versiune nu poate fi actualizată din Gasho. Actualizați-o o dată cu această comandă, iar apoi actualizarea se poate face din Gasho.
devices-machine-install-to = Această versiune nu poate fi actualizată la { $version } din Gasho. Actualizați-o o dată cu această comandă, iar apoi actualizarea se poate face din Gasho.
devices-hub-install = Această versiune nu poate fi actualizată din Gasho. Rulați o dată această comandă, iar apoi actualizarea se poate face din Gasho.
devices-cannot-update = Nu poate fi actualizat din Gasho.
devices-update-failed = Nu s-a putut actualiza la { $version } ({ $ago }). Nu s-a modificat nimic.
devices-rolled-back = { $from } nu a pornit, așa că s-a revenit automat la { $to } ({ $ago }).
devices-db-failed = De { $elapsed } nu se poate scrie în baza de date (hub.db) (ultima eroare: { $ago }). Ecranele se actualizează și funcționează în continuare, dar evenimentele, notificările și acțiunile nu sunt înregistrate între timp. Pe computerul serverului Gasho, verificați spațiul liber de pe disc și dacă se poate scrie în hub.db.
devices-codex-old = Mai vechi decât { $version }, versiunea testată cu Gasho
devices-agy-missing = agy nu a fost găsit (puneți-l în PATH sau indicați-l prin GASHO_AGY_BIN)
devices-agy-needs-hub = Pentru a-l folosi, actualizați serverul Gasho la { $version } sau la o versiune ulterioară

## The menu of a card

devices-menu-update = Actualizează la { $version }
devices-menu-revert = Revino la { $version }
devices-unregister = Anulează înregistrarea

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Actualizați gasho-daemon de pe „{ $name }” la { $version }?
devices-revert-machine-title = Reveniți la { $version } pentru gasho-daemon de pe „{ $name }”?
devices-update-hub-title = Actualizați serverul Gasho la { $version }?
devices-revert-hub-title = Reveniți la { $version } pentru serverul Gasho?
devices-update-all-title = { $count ->
    [one] Actualizați { $count } element?
    [few] Actualizați { $count } elemente?
   *[other] Actualizați { $count } de elemente?
}
devices-update-all-title-to = { $count ->
    [one] Actualizați { $count } element la { $version }?
    [few] Actualizați { $count } elemente la { $version }?
   *[other] Actualizați { $count } de elemente la { $version }?
}
devices-update-run = Actualizează
devices-revert-run = Revino
devices-update-starting = Se începe…
devices-changes-since = Vezi pe GitHub ce s-a schimbat de la { $version }
devices-changes-tip = Vezi modificările pe GitHub
devices-machine-switches = Trece la { $version }, care este deja instalată, și repornește gasho-daemon.
devices-machine-installs = Instalează { $version }, verifică dacă poate porni, apoi trece la ea și repornește gasho-daemon. Dacă nu reușește, nu se modifică nimic.
devices-machine-restart = Sesiunile rulează în continuare. În timpul repornirii (circa 10 secunde), Gasho nu primește nimic de la acest server de lucru.
devices-machine-goes-back = Dacă versiunea nouă nu pornește corect (se oprește în mai puțin de { $length }), se revine automat la versiunea anterioară.
devices-inputs-wait = { $count ->
    [one] { $count } prompt așteaptă să fie trimis. Trecerea are loc după trimitere. Dacă tot așteaptă după 5 minute, actualizarea se anulează.
    [few] { $count } prompturi așteaptă să fie trimise. Trecerea are loc după trimitere. Dacă mai rămâne vreunul după 5 minute, actualizarea se anulează.
   *[other] { $count } de prompturi așteaptă să fie trimise. Trecerea are loc după trimitere. Dacă mai rămâne vreunul după 5 minute, actualizarea se anulează.
}
devices-inputs-wait-one = { $count ->
    [one] { $count } prompt așteaptă să fie trimis. Trecerea are loc după trimitere. Dacă tot așteaptă după 5 minute, actualizarea acestui server de lucru se anulează.
    [few] { $count } prompturi așteaptă să fie trimise. Trecerea are loc după trimitere. Dacă mai rămâne vreunul după 5 minute, actualizarea acestui server de lucru se anulează.
   *[other] { $count } de prompturi așteaptă să fie trimise. Trecerea are loc după trimitere. Dacă mai rămâne vreunul după 5 minute, actualizarea acestui server de lucru se anulează.
}
devices-requests-wait = { $count ->
    [one] { $count } cerere de permisiune așteaptă răspuns. După repornire nu mai puteți răspunde din Gasho, așa că răspundeți în terminal sau în aplicația oficială.
    [few] { $count } cereri de permisiune așteaptă răspuns. După repornire nu mai puteți răspunde din Gasho, așa că răspundeți în terminal sau în aplicația oficială.
   *[other] { $count } de cereri de permisiune așteaptă răspuns. După repornire nu mai puteți răspunde din Gasho, așa că răspundeți în terminal sau în aplicația oficială.
}
devices-hub-switches = Trece la { $version }, care este deja instalată, și repornește serverul Gasho.
devices-hub-installs = Instalează { $version }, verifică dacă poate porni și deschide baza de date (o copie a ei), apoi trece la ea și repornește serverul Gasho. Dacă nu reușește, nu se modifică nimic.
devices-hub-drains = Înainte de repornire, așteaptă terminarea comenzilor în curs (trimiterea într-o sesiune, pornirea unei sesiuni, adăugarea unui plugin etc.). Între timp nu acceptă comenzi noi, iar dacă acestea nu se termină în 2 minute, anulează actualizarea.
devices-hub-restart = În timpul repornirii (câteva secunde) nu vă puteți conecta la Gasho. Sesiunile rulează în continuare pe serverele de lucru.
devices-hub-goes-back = Dacă versiunea nouă nu pornește corect (se oprește în mai puțin de 1 minut), se revine automat la versiunea anterioară.
devices-hub-reloads = Paginile deschise se reîncarcă cu ecranele noi după reconectare. O pagină cu un text netrimis în caseta de mesaj întreabă înainte de reîncărcare.
devices-update-all-note = Se actualizează de sus în jos. Sesiunile rulează în continuare. Dacă părăsiți acest ecran, elementele rămase nu se mai actualizează.

## Why an update did not go

devices-already-starting = Actualizarea este deja în curs de pornire
devices-start-unconfirmed = Nu s-a putut confirma că actualizarea a început.
devices-start-failed = Nu s-a putut începe actualizarea.
devices-start-failed-why = Nu s-a putut începe actualizarea
devices-not-started = Nu s-a putut începe actualizarea la { $version }. { $why }
devices-gave-up = Actualizarea la { $version } nu s-a terminat după 10 minute, așa că s-a trecut mai departe fără a o mai aștepta.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Modifică numele afișat în lista de dispozitive și în bara laterală. Toate dispozitivele afișează același nume.
devices-rename-note = Modifică numele afișat în lista de dispozitive. Toate dispozitivele afișează același nume.
devices-unregistering = Se anulează…
devices-unregister-this-title = Anulați înregistrarea acestui dispozitiv?
devices-unregister-this-note = Este dispozitivul pe care îl folosiți acum („{ $name }”). După anulare se revine la ecranul de înregistrare și nu puteți folosi Gasho aici până nu îl înregistrați din nou.
devices-unregister-title = Anulați înregistrarea pentru { $device }?
devices-unregister-note = Nu va mai putea fi folosit până la o nouă înregistrare.
devices-named = { $kind } „{ $name }”
devices-kind-machine = serverul de lucru
devices-kind-browser = browserul

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Înregistrează un dispozitiv
devices-tab-browser = Browser
devices-tab-machine = Server de lucru
devices-code-new = Obține un cod
devices-code-issuing = Se obține un cod…
devices-code-failed = Nu s-a putut obține un cod.
devices-code-left = Timp rămas: { $time }
devices-code-expired = Expirat
devices-code-again = Obține un cod nou
devices-register-browser = Deschideți Gasho pe noul dispozitiv și introduceți acest cod.
devices-register-machine = Rulați această comandă pe computerul pe care doriți să îl înregistrați.
devices-register-copy = Copiază codul de înregistrare

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Claude Code a fost închis în { $count } conversație. O puteți redeschide în Gasho din conversațiile anterioare, în stânga filelor.
    [few] Claude Code a fost închis în { $count } conversații. Le puteți redeschide în Gasho din conversațiile anterioare, în stânga filelor.
   *[other] Claude Code a fost închis în { $count } de conversații. Le puteți redeschide în Gasho din conversațiile anterioare, în stânga filelor.
}
