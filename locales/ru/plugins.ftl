# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Плагины
plugins-search = Поиск по имени и функциям
plugins-tab-installed = Установленные
plugins-tab-find = Обзор
plugins-tab-updates = Обновления
plugins-none-match = Подходящих плагинов нет.
plugins-none-to-update = Нет плагинов для обновления.
plugins-none-installed = Плагины ещё не установлены.
plugins-no-catalog = Каталога GashoPlugins нет.
plugins-catalog-loading = Загрузка каталога…
plugins-catalog-empty = В GashoPlugins нет плагинов.
plugins-catalog-not-loaded = Каталог ещё не загружен.
plugins-on-server = Плагины, установленные на сервере Gasho.
plugins-catalog-failed = Не удалось загрузить каталог: { $why }

## Updating them all

plugins-update-all = Обновить все ({ $count })
plugins-updating-all = Обновление ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] Обновить { $count } плагин?
    [few] Обновить { $count } плагина?
    [many] Обновить { $count } плагинов?
   *[other] Обновить { $count } плагинов?
}
plugins-update-all-how = Новые версии скачиваются из GashoPlugins и устанавливаются по одной. Каждая сразу начинает работать на открытых экранах и в gasho-daemon.
plugins-update-all-failed-one = Если плагин не удастся обновить, он останется как был, а остальные продолжат обновляться.
plugins-update-all-leaving = Если уйти с этого экрана, текущий плагин обновится до конца, а следующие — нет.
plugins-confirm-update = Обновить

## A card and its button

plugins-actions = { $count ->
    [one] { $count } действие
    [few] { $count } действия
    [many] { $count } действий
   *[other] { $count } действий
}
plugins-asks = Какие действия запрашивает у Gasho
plugins-runs = Какие команды запускает
plugins-install = Установить
plugins-installing = Установка…
plugins-installed = Установлен
plugins-is-installed = Установлен
plugins-update = Обновить
plugins-updating = Обновление…
plugins-updated = Обновлён

## What a plugin may do, one to a line

plugins-may-input = Отправлять сообщения в сеансы
plugins-may-launch = Запускать сеансы
plugins-may-remove-session = Удалять сеансы
plugins-may-remove-worktree = Удалять worktree
plugins-may-notification = Получать уведомления сеансов
plugins-may-terminal = Открывать терминалы
plugins-may-process = Запускать команды
plugins-may-github-read = Читать данные с GitHub
plugins-may-github-write = Записывать данные на GitHub
plugins-may-files-read = Читать файлы репозиториев
plugins-may-session-read = Читать беседы сеансов
plugins-may-session-ask = Задавать вопросы в копии сеанса
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = Разрешения: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Не работает на рабочем сервере.
plugins-old-daemon = На рабочем сервере устарел gasho-daemon.
plugins-old-daemons = gasho-daemon на { $servers } слишком старый, поэтому эта версия там работать не будет. Сначала обновите gasho-daemon.
plugins-old-daemons-of-all = gasho-daemon на { $servers } слишком старый, поэтому новые версии этих плагинов там работать не будут: { $plugins }. Сначала обновите gasho-daemon.
plugins-not-in-catalog = Его нет в каталоге GashoPlugins.
plugins-absorbed = Теперь это часть Gasho. Удалите плагин.
plugins-two-themes = Включено несколько тем, действует { $theme }. Отключите те, которыми не пользуетесь.
plugins-version-needs-api = Для { $version } нужен API { $api }.
plugins-needs-api = Не подходит для этого Gasho (нужен API { $api }).
plugins-disabled = Отключён.
plugins-in-development = В разработке (подключён ссылкой на папку)
plugins-web-part = Дополнения к экранам работают только в Gasho в браузере, а не в этом приложении.
plugins-component-views = Дополнения к экранам в этом Gasho не работают (они работают в Gasho Canary).

## Its detail

plugins-asks-nothing = Не управляет сеансами и worktree
plugins-where = Где работает
plugins-where-everywhere = В приложении и на всех рабочих серверах
plugins-where-app = Только в приложении
plugins-where-hub = В приложении и на сервере Gasho
plugins-where-hub-and-everywhere = В приложении, на сервере Gasho и на всех рабочих серверах
plugins-where-unknown = Может работать и вне приложения
plugins-open-settings = Открыть настройки этого плагина
plugins-enabled-at-once = Включается сразу после установки.
plugins-detail-installing = Установка…
plugins-detail-updating = Обновление…
plugins-detail-changing = Изменение…
plugins-update-to = Обновить до v{ $version }
plugins-enable = Включить
plugins-disable = Отключить
plugins-remove = Удалить
plugins-remove-link = Удалить (убрать ссылку)
plugins-disabled-everywhere = Плагин отключён, поэтому не работает ни на одном рабочем сервере.
plugins-no-working-servers = Рабочих серверов ещё не зарегистрировано.

## How its part on a working server stands

plugins-state-running = Работает
plugins-state-stopped = Запускается
plugins-state-off = Выключен
plugins-state-old = gasho-daemon устарел
plugins-state-failed = Сбой

## Before it is installed

plugins-install-ask = Установить { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Включается сразу после установки. Плагины работают с теми же разрешениями, что и сам интерфейс Gasho.
plugins-install-servers = Часть для рабочих серверов работает на всех серверах, включая те, что вы зарегистрируете позже.

## Removing it, with 元に戻す

plugins-removed = Плагин удалён: { $name }
plugins-restored = Плагин возвращён: { $name }

## Its settings

plugins-setting-shared = Общая для всех устройств
plugins-not-a-number = Введите число.

## Errors

plugins-not-installed-now = Не удалось установить.
plugins-not-updated = Не удалось обновить.
plugins-not-updated-to = Не удалось обновить до { $version }.
plugins-not-removed = Не удалось удалить.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = Плагин не установлен.
plugins-is-disabled = Плагин отключён.
plugins-api-unsupported = Эта версия API плагинов не поддерживается.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = В этом плагине нет компонента для работы в приложении (app).
plugins-part-newer-api = Этот Gasho поддерживает части app с API плагинов { $api } и ниже (этому плагину нужен { $wanted }).
plugins-part-disabled = Плагин «{ $name }» отключён.
plugins-part-unavailable = На этом компьютере нельзя запускать части app.
plugins-part-not-here = На этом экране нельзя запускать части app плагинов.
plugins-part-no-wasmtime = Не удалось подготовить wasmtime: { $error }
plugins-part-no-thread = Не удаётся запустить поток плагина: { $error }
plugins-part-no-runtime = Не удаётся подготовить среду выполнения плагина: { $error }
plugins-part-stopped = Плагин остановился.
plugins-part-panicked = Плагин остановлен, потому что при его выполнении в Gasho произошёл сбой.
plugins-part-failed = Произошла ошибка. Подробности — в журнале Gasho.
plugins-component-wrong-shape = Неверный формат компонента: { $error }
plugins-component-too-large = Компонент слишком большой ({ $size } Б).
plugins-component-unread = Не удалось прочитать компонент: { $error }
plugins-call-no-answer = Сервер Gasho не ответил.
plugins-call-not-sent = Не удалось отправить данные на сервер Gasho.
plugins-call-bad-json = Значение — не JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Этого экрана больше нет. Откройте его снова.
plugins-view-unknown-part = Эта версия Gasho не может показать этот элемент
plugins-view-bad-tree = Дерево элементов экрана имеет неверный формат.
plugins-view-no-part = Часть плагина, которая показывает этот экран, сейчас не работает.
plugins-view-starting = Запуск…
plugins-view-old-daemon = gasho-daemon на этом рабочем сервере слишком старый и не может запустить этот плагин. Обновите gasho-daemon.
plugins-view-part-failed = Не удалось запустить плагин.
plugins-view-server-missing = Рабочий сервер для этого экрана не найден.
plugins-view-server-offline = Нет подключения к { $server }, поэтому этот экран нельзя показать.
plugins-view-unusable = Этот экран нельзя показать, потому что плагин «{ $plugin }» недоступен на { $server } ({ $why }).
plugins-view-why-old = там работает версия, которая не поддерживает этот экран
plugins-view-why-not-there = он там не установлен
plugins-view-too-many = Открыто слишком много экранов плагинов. Закройте другие.
plugins-view-timed-out = Остановлено, потому что выполнялось слишком долго.
plugins-view-offline = Рабочий сервер не в сети. Когда он подключится, можно будет продолжить с того же места.
plugins-view-still-loading = Экран загружается. Подождите немного и попробуйте ещё раз.
plugins-view-not-sent-why = Не удалось отправить. { $why }
plugins-view-hub-lost-unsent = Не удалось отправить: соединение с сервером Gasho прервалось.
plugins-view-server-lost = Соединение с рабочим сервером прервалось, поэтому результат неизвестен.
plugins-view-server-lost-unsent = Не удалось отправить: соединение с рабочим сервером прервалось.
plugins-view-part-lost = Плагин остановился, поэтому результат неизвестен.
plugins-view-part-lost-unsent = Не удалось отправить: плагин остановился.
plugins-view-no-terminal = Терминал этого сеанса не открыт.
plugins-number-between = Введите число от { $min } до { $max }.
plugins-number-at-least = Введите число не меньше { $min }.
plugins-number-at-most = Введите число не больше { $max }.
plugins-view-board-keys = Перемещайте стрелками и нажмите Enter, чтобы поставить. Esc вернёт на прежнее место.
plugins-view-menu = Меню
plugins-view-details = Подробнее
plugins-view-pick = Выбрать
plugins-view-choose = Выберите вариант
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = Убрать «{ $name }»
plugins-view-lines-before = { $count ->
    [one] Показать { $count } предыдущую строку
    [few] Показать { $count } предыдущие строки
    [many] Показать { $count } предыдущих строк
   *[other] Показать { $count } предыдущих строк
}
plugins-view-lines-after = { $count ->
    [one] Показать ещё { $count } строку
    [few] Показать ещё { $count } строки
    [many] Показать ещё { $count } строк
   *[other] Показать ещё { $count } строк
}
plugins-view-bad-image = Не удаётся прочитать этот формат
plugins-view-filter = Фильтр
plugins-view-create = Создать «{ $name }»
plugins-view-picker-loading = Загрузка…
plugins-view-picker-none = Ничего не найдено.
plugins-view-picker-more = Есть и другие. Продолжайте вводить название.
plugins-view-picker-apply = Применить
plugins-view-unknown-server = Неизвестный рабочий сервер: { $server }.
plugins-view-no-session = Этот сеанс ({ $id }) не найден. Он завершился, или gasho-daemon на его рабочем сервере не подключён.
plugins-view-no-worktree = Этот worktree ({ $path }) не найден.
plugins-view-one-talk = На одном экране можно показать только одну беседу.
plugins-view-not-managed = Этот сеанс не показан, потому что запущен не из Gasho.
plugins-view-may-not-send = У { $plugin } нет разрешения отправлять сообщения в сеансы (permissions в gasho-plugin.json).
plugins-view-talk-unread = Не удалось прочитать беседу: { $why }
plugins-view-talk-waits = Ждёт вас. Ответьте на экране сеанса.
plugins-view-talk-works = Работает…
plugins-no-page = Такой страницы нет.
plugins-no-panel = Такой панели нет.
plugins-no-settings = Экрана настроек нет.
plugins-no-tile = Такой плитки нет.
plugins-no-view = Такого экрана нет.
plugins-not-on-server = Этот плагин не установлен на сервере Gasho.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = Не удалось переместить сеанс «{ $session }» ({ $why }).
