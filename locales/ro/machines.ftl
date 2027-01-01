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
