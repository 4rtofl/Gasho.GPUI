# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Можна оновити Gasho App
machines-can-update-both =
    { $count ->
        [one] Можна оновити Gasho App і { $count } машину
        [few] Можна оновити Gasho App і { $count } машини
        [many] Можна оновити Gasho App і { $count } машин
       *[other] Можна оновити Gasho App і { $count } машини
    }
machines-can-update =
    { $count ->
        [one] Можна оновити { $count } машину
        [few] Можна оновити { $count } машини
        [many] Можна оновити { $count } машин
       *[other] Можна оновити { $count } машини
    }
machines-update-all = Оновити все
machines-checking = Перевірка наявності нових версій
machines-all-latest = Усі версії найновіші
machines-updating = Оновлення
machines-restarting = Перезапуск
machines-coming = Встановлення Daemon

## The page of a machine

machines-not-reached = Якщо з живленням і мережею все гаразд, перезапустіть Daemon.
machines-restart = Перезапустити Daemon
machines-software = Програми
machines-screen = Керування екраном
machines-connection = Підключення та версії
machines-edit = Змінити
machines-unregister-title = Скасувати реєстрацію «{ $name }»?

## The devices that are no machine

machines-devices = Інші пристрої
machines-device-add = Додати пристрій
machines-devices-none = Немає зареєстрованих пристроїв.
machines-device-add-title = Додати пристрій
machines-device-add-note = Відкрийте Gasho на новому пристрої та введіть адресу сервера-ретранслятора й цей код.
machines-device-address = Адреса
machines-device-code = Код реєстрації

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Оновити до { $version }?
machines-update-one = Оновити { $name } до { $version }?
machines-update-one-close = Оновити { $name } до { $version }?
machines-update-lock = Доки оновлення не завершиться (1–2 хвилини), користуватися Gasho не можна.
machines-update-goes-on = Сеанси працюватимуть далі.
machines-update-app-last = Наостанок Gasho App перезапуститься.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = машини оновити оновлення Gasho App Daemon Senju агенти вхід код реєстрації
