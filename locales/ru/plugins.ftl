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
plugins-permissions = Разрешения: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Не работает на рабочем сервере.
plugins-old-daemon = На рабочем сервере устарел gasho-daemon.
plugins-not-in-catalog = Его нет в каталоге GashoPlugins.
plugins-absorbed = Теперь это часть Gasho. Удалите плагин.
plugins-two-themes = Включено несколько тем, действует { $theme }. Отключите те, которыми не пользуетесь.
plugins-version-needs-api = Для { $version } нужен API { $api }.
plugins-needs-api = Не подходит для этого Gasho (нужен API { $api }).
plugins-disabled = Отключён.
plugins-in-development = В разработке (подключён ссылкой на папку)
plugins-web-part = Дополнения к экранам работают только в Gasho в браузере, а не в этом приложении.

## Its detail

plugins-asks-nothing = Не управляет сеансами и worktree
plugins-where = Где работает
plugins-where-everywhere = В приложении и на всех рабочих серверах
plugins-where-app = Только в приложении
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
plugins-waiting = Ещё выполняется другое изменение.
plugins-is-missing = Плагин не установлен.
plugins-is-disabled = Плагин отключён.
plugins-api-unsupported = Эта версия API плагинов не поддерживается.
plugins-result-unknown = Соединение с сервером Gasho прервалось, поэтому результат неизвестен.
