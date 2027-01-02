# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Можно обновить Gasho App
machines-can-update-both =
    { $count ->
        [one] Можно обновить Gasho App и { $count } машину
        [few] Можно обновить Gasho App и { $count } машины
        [many] Можно обновить Gasho App и { $count } машин
       *[other] Можно обновить Gasho App и { $count } машины
    }
machines-can-update =
    { $count ->
        [one] Можно обновить { $count } машину
        [few] Можно обновить { $count } машины
        [many] Можно обновить { $count } машин
       *[other] Можно обновить { $count } машины
    }
machines-update-all = Обновить все
machines-checking = Проверка обновлений
machines-all-latest = Установлены последние версии
machines-updating = Обновление
machines-restarting = Перезапуск
machines-coming = Установка Daemon

## The page of a machine

machines-not-reached = Если с питанием и сетью всё в порядке, перезапустите Daemon.
machines-restart = Перезапустить Daemon
machines-software = Программы
machines-screen = Управление экраном
machines-connection = Подключение и версии
machines-edit = Изменить
machines-unregister-title = Отменить регистрацию «{ $name }»?

## The devices that are no machine

machines-devices = Другие устройства
machines-device-add = Добавить устройство
machines-devices-none = Нет зарегистрированных устройств.
machines-device-add-title = Добавить устройство
machines-device-add-note = Откройте Gasho на новом устройстве и введите адрес сервера-ретранслятора и этот код.
machines-device-address = Адрес
machines-device-code = Код регистрации

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Обновить до { $version }?
machines-update-one = Обновить { $name } до { $version }?
machines-update-one-close = Обновить { $name } до { $version }?
machines-update-lock = Пока обновление не завершится (1–2 минуты), пользоваться Gasho нельзя.
machines-update-goes-on = Сеансы продолжат работать.
machines-update-app-last = В конце Gasho App перезапустится.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = машины обновить обновление Gasho App Daemon Senju агенты вход код регистрации
machines-shown-once-connected = Появится после подключения к серверу-ретранслятору.
machines-none = Машин пока нет
machines-count = { $count ->
    [one] { $count } машина
    [few] { $count } машины
    [many] { $count } машин
   *[other] { $count } машины
}
machines-lost-relay = Нет связи с сервером-ретранслятором
machines-offline = Нет подключения к серверу-ретранслятору
machines-db-failing = Сервер-ретранслятор не может записывать в базу данных
machines-does-not-check = Этот сервер-ретранслятор не проверяет наличие обновлений
machines-lost-note = С перезапуска прошло больше 2 минут, а связи всё ещё нет. Посмотрите журнал машины.
machines-lost-relay-note = С перезапуска прошло больше 2 минут, а связи всё ещё нет. Посмотрите журнал на машине с сервером-ретранслятором.
machines-db-failed = Не удаётся записывать в базу данных (hub.db) уже { $elapsed } (последний сбой: { $ago }). Экраны обновляются, и работать можно, но события, уведомления и действия пока не записываются. На машине с сервером-ретранслятором проверьте свободное место на диске и возможность записи в hub.db.
machines-agy-needs-relay = Чтобы использовать, обновите сервер-ретранслятор до { $version } или новее
machines-update-relay-title = Обновить сервер-ретранслятор до { $version }?
machines-revert-relay-title = Откатить сервер-ретранслятор до { $version }?
machines-restart-note = Сеансы не остановятся. Во время перезапуска (около 10 секунд) Gasho не получает данных от этой машины.

machines-gassho-on = Режим Gassho включён
machines-gassho-turn-off = Выключить
machines-gassho-switched-on = Режим Gassho включён. Единственным эмодзи в ответах будет 🙏.
machines-gassho-switched-off = Режим Gassho выключен.
machines-gassho-not-saved = Не удалось сохранить настройку режима Gassho. { $error }
