# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App poate fi actualizată
machines-can-update-both =
    { $count ->
        [one] Gasho App și { $count } computer pot fi actualizate
        [few] Gasho App și { $count } computere pot fi actualizate
       *[other] Gasho App și { $count } de computere pot fi actualizate
    }
machines-can-update =
    { $count ->
        [one] { $count } computer poate fi actualizat
        [few] { $count } computere pot fi actualizate
       *[other] { $count } de computere pot fi actualizate
    }
machines-update-all = Actualizează tot
machines-checking = Se caută cele mai noi versiuni
machines-all-latest = Totul este actualizat
machines-updating = Se actualizează
machines-restarting = Se repornește
machines-coming = Se instalează Daemon

## The page of a machine

machines-not-reached = Dacă alimentarea și rețeaua funcționează, reporniți Daemon.
machines-restart = Repornește Daemon
machines-software = Programe
machines-screen = Controlul ecranului
machines-connection = Conexiune și versiuni
machines-edit = Editează
machines-unregister-title = Anulați înregistrarea pentru „{ $name }”?

## The devices that are no machine

machines-devices = Alte dispozitive
machines-device-add = Adaugă un dispozitiv
machines-devices-none = Nu există dispozitive înregistrate.
machines-device-add-title = Adaugă un dispozitiv
machines-device-add-note = Deschideți Gasho pe noul dispozitiv și introduceți adresa serverului de retransmisie și acest cod.
machines-device-address = Adresă
machines-device-code = Cod de înregistrare

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Actualizați la { $version }?
machines-update-one = Actualizați { $name } la { $version }?
machines-update-one-close = Actualizați { $name } la { $version }?
machines-update-lock = Până la final (1–2 minute), Gasho nu poate fi folosit.
machines-update-goes-on = Sesiunile rulează în continuare.
machines-update-app-last = La final, Gasho App se redeschide.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = computere actualizare Gasho App Daemon Senju agenți autentificare cod de înregistrare
machines-shown-once-connected = Se afișează după conectarea la serverul de retransmisie.
machines-none = Niciun computer deocamdată
machines-count = { $count ->
    [one] { $count } computer
    [few] { $count } computere
   *[other] { $count } de computere
}
machines-lost-relay = Nu se poate contacta serverul de retransmisie
machines-offline = Nu există conexiune la serverul de retransmisie
machines-db-failing = Serverul de retransmisie nu poate scrie în baza sa de date
machines-does-not-check = Acest server de retransmisie nu caută cele mai noi versiuni
machines-lost-note = A repornit în urmă cu peste 2 minute și încă nu poate fi contactat. Verificați jurnalul computerului.
machines-lost-relay-note = A repornit în urmă cu peste 2 minute și încă nu poate fi contactat. Verificați jurnalul pe computerul serverului de retransmisie.
machines-db-failed = De { $elapsed } nu se poate scrie în baza de date (hub.db) (ultima eroare: { $ago }). Ecranele se actualizează și funcționează în continuare, dar evenimentele, notificările și acțiunile nu sunt înregistrate între timp. Pe computerul serverului de retransmisie, verificați spațiul liber de pe disc și dacă se poate scrie în hub.db.
machines-agy-needs-relay = Pentru a-l folosi, actualizați serverul de retransmisie la { $version } sau la o versiune ulterioară
machines-update-relay-title = Actualizați serverul de retransmisie la { $version }?
machines-revert-relay-title = Reveniți la { $version } pentru serverul de retransmisie?
machines-restart-note = Sesiunile rulează în continuare. În timpul repornirii (circa 10 secunde), Gasho nu primește nimic de la acest computer.

machines-gassho-on = Mod Gassho activat
machines-gassho-turn-off = Dezactivează
machines-gassho-switched-on = Modul Gassho este activat. 🙏 va fi singurul emoji din răspunsuri.
machines-gassho-switched-off = Modul Gassho este dezactivat.
machines-gassho-not-saved = Nu s-a putut salva setarea modului Gassho. { $error }
