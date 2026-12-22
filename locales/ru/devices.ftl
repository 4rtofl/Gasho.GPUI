# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Устройства
devices-machines = Рабочие серверы
devices-browsers = Браузеры
devices-add-machine = Зарегистрировать рабочий сервер
devices-add-browser = Зарегистрировать браузер
devices-shown-once-connected = Появится после подключения к серверу Gasho.
devices-no-machines = Рабочих серверов пока нет
devices-no-senju = Senju пока нет

## The sentence at the top, and what it offers

devices-see-changes = Что изменилось
devices-update-all = Обновить все ({ $count })
devices-updating-all = Обновление ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Обновление до { $version }
devices-lost-machine = Нет связи с { $name }
devices-lost-machine-latin = Нет связи с { $name }
devices-lost-machine-since = С перезапуска прошло больше 2 минут
devices-lost-hub = Нет связи с сервером Gasho
devices-lost-hub-since = С перезапуска прошло больше 2 минут
devices-offline = Нет подключения к серверу Gasho
devices-offline-note = Текущее состояние появится после переподключения
devices-some-not-updated = Не всё удалось обновить
devices-some-not-updated-to = Не всё удалось обновить до { $version }
devices-still-previous = { $count ->
    [one] { $count } сервер остался на прежней версии
    [few] { $count } сервера остались на прежней версии
    [many] { $count } серверов остались на прежней версии
   *[other] { $count } серверов остались на прежней версии
}
devices-not-logged-in = Не выполнен вход в { $agent }
devices-not-logged-in-note = { $agent } нельзя использовать на { $machine }
devices-db-failing = Сервер Gasho не может записывать в базу данных
devices-db-failing-note = Пока это так, события, уведомления и действия не записываются
devices-checking = Проверка обновлений
devices-update-out = Доступна версия { $version }
devices-can-update = Можно обновить: { $names }
devices-update-by-command = Обновляются командой на самой машине: { $names }
devices-machine-count = { $count ->
    [one] { $count } рабочий сервер
    [few] { $count } рабочих сервера
    [many] { $count } рабочих серверов
   *[other] { $count } рабочих серверов
}
devices-updated-to = Обновлено до { $version }
devices-does-not-check = Этот сервер Gasho не проверяет наличие обновлений
devices-check-failed = Не удалось проверить наличие обновлений
devices-latest-unknown = Последние версии пока неизвестны
devices-all-latest = Установлены последние версии
devices-checked = Проверено { $ago }
devices-check-now = Проверить сейчас

## The steps of an update

devices-step-install = Установка новой версии
devices-step-check = Проверка запуска новой версии
devices-step-wait = Ожидание отправки промптов из очереди
devices-step-restart = Переключение и перезапуск
devices-step-trial = Проверка новой версии в работе
devices-step-unknown = Выполняется
devices-hub-step-check = Проверка запуска и доступа к базе данных
devices-hub-step-drain = Ожидание завершения текущих команд
devices-hub-step-restart = Переключение и перезапуск
devices-hub-step-trial = Проверка новой версии в работе (около 1 минуты; если она не запустится, автоматически вернётся предыдущая)
devices-trial = Проверка новой версии в работе (если она не запустится, автоматически вернётся предыдущая)
devices-trial-for = Проверка новой версии в работе (около { $length }; если она не запустится, автоматически вернётся предыдущая)
devices-minutes = { $count } мин
devices-seconds = { $count } с

## The cards

devices-hub-version-unknown = gasho-hub · версия неизвестна
devices-version-unknown = версия неизвестна
devices-not-connected-yet = Ещё не подключался
devices-this-device = Это устройство
devices-last-seen = Последнее подключение
devices-queued = В очереди

## What a card says when something is to be done about it

devices-lost-machine-note = С перезапуска прошло больше 2 минут, а связи всё ещё нет. Посмотрите журнал рабочего сервера.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = С перезапуска прошло больше 2 минут, а связи всё ещё нет. Посмотрите журнал на машине с сервером Gasho.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Эту версию нельзя обновить из Gasho. Обновите её один раз этой командой, и дальше её можно будет обновлять из Gasho.
devices-machine-install-to = Эту версию нельзя обновить до { $version } из Gasho. Обновите её один раз этой командой, и дальше её можно будет обновлять из Gasho.
devices-hub-install = Эту версию нельзя обновить из Gasho. Выполните эту команду один раз, и дальше её можно будет обновлять из Gasho.
devices-cannot-update = Обновить из Gasho нельзя.
devices-update-failed = Не удалось обновить до { $version } ({ $ago }). Ничего не изменено.
devices-rolled-back = Версия { $from } не запустилась, поэтому автоматически возвращена { $to } ({ $ago }).
devices-db-failed = Не удаётся записывать в базу данных (hub.db) уже { $elapsed } (последний сбой: { $ago }). Экраны обновляются, и работать можно, но события, уведомления и действия пока не записываются. На машине с сервером Gasho проверьте свободное место на диске и возможность записи в hub.db.
devices-codex-old = Старее { $version } — версии, проверенной с Gasho
devices-agy-missing = Не удаётся найти agy (добавьте его в PATH или укажите путь в GASHO_AGY_BIN)
devices-agy-needs-hub = Чтобы использовать, обновите сервер Gasho до { $version } или новее

## The menu of a card

devices-menu-update = Обновить до { $version }
devices-menu-revert = Откатить до { $version }
devices-unregister = Отменить регистрацию

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Обновить gasho-daemon на «{ $name }» до { $version }?
devices-revert-machine-title = Откатить gasho-daemon на «{ $name }» до { $version }?
devices-update-hub-title = Обновить сервер Gasho до { $version }?
devices-revert-hub-title = Откатить сервер Gasho до { $version }?
devices-update-all-title = { $count ->
    [one] Обновить { $count } сервер?
    [few] Обновить { $count } сервера?
    [many] Обновить { $count } серверов?
   *[other] Обновить { $count } серверов?
}
devices-update-all-title-to = { $count ->
    [one] Обновить { $count } сервер до { $version }?
    [few] Обновить { $count } сервера до { $version }?
    [many] Обновить { $count } серверов до { $version }?
   *[other] Обновить { $count } серверов до { $version }?
}
devices-update-run = Обновить
devices-revert-run = Откатить
devices-update-starting = Запуск…
devices-changes-since = Посмотреть на GitHub, что изменилось с версии { $version }
devices-changes-tip = Посмотреть изменения на GitHub
devices-machine-switches = gasho-daemon переключится на уже установленную версию { $version } и перезапустится.
devices-machine-installs = Версия { $version } будет установлена и проверена на запуск, затем gasho-daemon переключится на неё и перезапустится. Если что-то пойдёт не так, ничего не изменится.
devices-machine-restart = Сеансы не остановятся. Во время перезапуска (около 10 секунд) Gasho не получает данных от этого рабочего сервера.
devices-machine-goes-back = Если новая версия не запустится как следует (остановится в течение { $length }), автоматически вернётся предыдущая.
devices-inputs-wait = { $count ->
    [one] Отправки ждёт { $count } промпт. Переключение произойдёт после отправки. Если через 5 минут очередь не опустеет, обновление отменится.
    [few] Отправки ждут { $count } промпта. Переключение произойдёт после их отправки. Если через 5 минут в очереди ещё что-то останется, обновление отменится.
    [many] Отправки ждут { $count } промптов. Переключение произойдёт после их отправки. Если через 5 минут в очереди ещё что-то останется, обновление отменится.
   *[other] Отправки ждут { $count } промптов. Переключение произойдёт после их отправки. Если через 5 минут в очереди ещё что-то останется, обновление отменится.
}
devices-inputs-wait-one = { $count ->
    [one] Отправки ждёт { $count } промпт. Переключение произойдёт после отправки. Если через 5 минут очередь не опустеет, обновление этого рабочего сервера отменится.
    [few] Отправки ждут { $count } промпта. Переключение произойдёт после их отправки. Если через 5 минут в очереди ещё что-то останется, обновление этого рабочего сервера отменится.
    [many] Отправки ждут { $count } промптов. Переключение произойдёт после их отправки. Если через 5 минут в очереди ещё что-то останется, обновление этого рабочего сервера отменится.
   *[other] Отправки ждут { $count } промптов. Переключение произойдёт после их отправки. Если через 5 минут в очереди ещё что-то останется, обновление этого рабочего сервера отменится.
}
devices-requests-wait = { $count ->
    [one] Ответа ждёт { $count } запрос разрешения. После перезапуска ответить из Gasho будет нельзя, поэтому ответьте в терминале или официальном приложении.
    [few] Ответа ждут { $count } запроса разрешения. После перезапуска ответить на них из Gasho будет нельзя, поэтому ответьте в терминале или официальном приложении.
    [many] Ответа ждут { $count } запросов разрешения. После перезапуска ответить на них из Gasho будет нельзя, поэтому ответьте в терминале или официальном приложении.
   *[other] Ответа ждут { $count } запросов разрешения. После перезапуска ответить на них из Gasho будет нельзя, поэтому ответьте в терминале или официальном приложении.
}
devices-hub-switches = Сервер Gasho переключится на уже установленную версию { $version } и перезапустится.
devices-hub-installs = Версия { $version } будет установлена, проверена на запуск и на открытие базы данных (на её копии), затем сервер Gasho переключится на неё и перезапустится. Если что-то пойдёт не так, ничего не изменится.
devices-hub-drains = Перед перезапуском сервер дождётся завершения текущих команд (отправка в сеанс, запуск, добавление плагина и т. д.). Новые команды в это время не принимаются. Если текущие не завершатся за 2 минуты, обновление отменится.
devices-hub-restart = Во время перезапуска (несколько секунд) подключиться к Gasho нельзя. Сеансы продолжат работать на рабочих серверах.
devices-hub-goes-back = Если новая версия не запустится как следует (остановится в течение 1 минуты), автоматически вернётся предыдущая.
devices-hub-reloads = Открытые страницы после переподключения перезагрузятся с новым интерфейсом. Если в поле ввода остался неотправленный текст, страница сначала спросит, перезагружать ли её.
devices-update-all-note = Обновление идёт сверху вниз. Сеансы не остановятся. Если уйти с этого экрана, оставшиеся серверы не обновятся.

## Why an update did not go

devices-already-starting = Обновление уже запускается
devices-start-unconfirmed = Не удалось подтвердить, что обновление началось.
devices-start-failed = Не удалось начать обновление.
devices-start-failed-why = Не удалось начать обновление
devices-not-started = Не удалось начать обновление до { $version }. { $why }
devices-gave-up = Обновление до { $version } не завершилось за 10 минут, поэтому остальные продолжились без него.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Изменяет имя в списке устройств и в боковой панели. Оно одинаково на всех устройствах.
devices-rename-note = Изменяет имя в списке устройств. Оно одинаково на всех устройствах.
devices-unregistering = Отмена регистрации…
devices-unregister-this-title = Отменить регистрацию этого устройства?
devices-unregister-this-note = Это устройство, которым вы сейчас пользуетесь («{ $name }»). После отмены откроется экран регистрации, и пользоваться Gasho здесь будет нельзя, пока вы не зарегистрируете его снова.
devices-unregister-title = Отменить регистрацию: { $device }?
devices-unregister-note = Пользоваться им будет нельзя, пока его не зарегистрируют снова.
devices-named = { $kind } «{ $name }»
devices-kind-machine = рабочий сервер
devices-kind-browser = браузер

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Регистрация устройства
devices-tab-browser = Браузер
devices-tab-machine = Рабочий сервер
devices-code-new = Получить код
devices-code-issuing = Получение кода…
devices-code-failed = Не удалось получить код.
devices-code-left = Осталось { $time }
devices-code-expired = Код истёк
devices-code-again = Получить новый код
devices-register-browser = Откройте Gasho на новом устройстве и введите этот код.
devices-register-machine = Выполните эту команду на машине, которую хотите зарегистрировать.
devices-register-copy = Копировать код регистрации

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Claude Code завершён в { $count } беседе. Её можно снова открыть в Gasho из прошлых бесед слева от вкладок.
    [few] Claude Code завершён в { $count } беседах. Их можно снова открыть в Gasho из прошлых бесед слева от вкладок.
    [many] Claude Code завершён в { $count } беседах. Их можно снова открыть в Gasho из прошлых бесед слева от вкладок.
   *[other] Claude Code завершён в { $count } беседах. Их можно снова открыть в Gasho из прошлых бесед слева от вкладок.
}
