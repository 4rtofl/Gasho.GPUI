# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Aplikaci Gasho App lze aktualizovat
machines-can-update-both =
    { $count ->
        [one] Lze aktualizovat Gasho App a { $count } počítač
        [few] Lze aktualizovat Gasho App a { $count } počítače
       *[other] Lze aktualizovat Gasho App a { $count } počítačů
    }
machines-can-update =
    { $count ->
        [one] Lze aktualizovat { $count } počítač
        [few] Lze aktualizovat { $count } počítače
       *[other] Lze aktualizovat { $count } počítačů
    }
machines-update-all = Aktualizovat vše
machines-checking = Zjišťují se nejnovější verze
machines-all-latest = Vše je aktuální
machines-updating = Probíhá aktualizace
machines-restarting = Restartuje se
machines-coming = Instaluje se Daemon

## The page of a machine

machines-not-reached = Pokud jsou napájení a síť v pořádku, restartujte Daemon.
machines-restart = Restartovat Daemon
machines-software = Software
machines-screen = Ovládání obrazovky
machines-connection = Připojení a verze
machines-edit = Upravit
machines-unregister-title = Zrušit registraci „{ $name }“?

## The devices that are no machine

machines-devices = Další zařízení
machines-device-add = Přidat zařízení
machines-devices-none = Nejsou zaregistrována žádná zařízení.
machines-device-add-title = Přidat zařízení
machines-device-add-note = Na novém zařízení otevřete Gasho a zadejte adresu předávacího serveru a tento kód.
machines-device-address = Adresa
machines-device-code = Registrační kód

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Aktualizovat na verzi { $version }?
machines-update-one = Aktualizovat { $name } na verzi { $version }?
machines-update-one-close = Aktualizovat { $name } na verzi { $version }?
machines-update-lock = Dokud aktualizace neskončí (1–2 minuty), nelze Gasho používat.
machines-update-goes-on = Relace běží dál.
machines-update-app-last = Nakonec se znovu otevře Gasho App.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = počítače aktualizovat aktualizace Gasho App Daemon Senju agenti přihlášení registrační kód
