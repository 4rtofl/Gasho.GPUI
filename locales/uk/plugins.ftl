# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Плагіни
plugins-search = Пошук за назвою чи функцією
plugins-tab-installed = Встановлені
plugins-tab-find = Знайти
plugins-tab-updates = Оновлення
plugins-none-match = Плагінів не знайдено.
plugins-none-to-update = Немає плагінів для оновлення.
plugins-none-installed = Жодного плагіна ще не встановлено.
plugins-no-catalog = Каталогу GashoPlugins немає.
plugins-catalog-loading = Завантаження каталогу…
plugins-catalog-empty = У GashoPlugins немає плагінів.
plugins-catalog-not-loaded = Каталог ще не завантажено.
plugins-on-server = Плагіни, встановлені на сервері Gasho.
plugins-catalog-failed = Не вдалося завантажити каталог: { $why }

## Updating them all

plugins-update-all = Оновити всі ({ $count })
plugins-updating-all = Оновлення ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] Оновити { $count } плагін?
    [few] Оновити { $count } плагіни?
    [many] Оновити { $count } плагінів?
   *[other] Оновити { $count } плагінів?
}
plugins-update-all-how = Нові версії завантажуються з GashoPlugins і замінюють старі одна за одною. Кожна одразу починає працювати на відкритих екранах і в gasho-daemon.
plugins-update-all-failed-one = Плагін, який не вдасться оновити, лишиться як є, а решта оновлюватиметься далі.
plugins-update-all-leaving = Якщо залишити цей екран, поточний плагін буде оновлено, а наступні — ні.
plugins-confirm-update = Оновити

## A card and its button

plugins-actions = { $count ->
    [one] { $count } дія
    [few] { $count } дії
    [many] { $count } дій
   *[other] { $count } дій
}
plugins-asks = Дії, які виконує через Gasho
plugins-install = Встановити
plugins-installing = Встановлення…
plugins-installed = Встановлено
plugins-is-installed = Встановлено
plugins-update = Оновити
plugins-updating = Оновлення…
plugins-updated = Оновлено

## What a plugin may do, one to a line

plugins-may-input = Надсилати повідомлення в сеанси
plugins-may-launch = Запускати сеанси
plugins-may-remove-session = Видаляти сеанси
plugins-may-remove-worktree = Видаляти worktree
plugins-may-notification = Отримувати сповіщення сеансів
plugins-may-terminal = Відкривати термінали
plugins-permissions = Дозволи: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Не працює на робочому сервері.
plugins-old-daemon = Є робочий сервер зі старим gasho-daemon.
plugins-not-in-catalog = Немає в каталозі GashoPlugins.
plugins-absorbed = Це вже частина Gasho. Вилучіть плагін.
plugins-two-themes = Увімкнено дві або більше тем, а використовується { $theme }. Вимкніть ті, які не потрібні.
plugins-version-needs-api = Для { $version } потрібен API { $api }.
plugins-needs-api = Не працює в цьому Gasho (потрібен API { $api }).
plugins-disabled = Вимкнено.
plugins-in-development = У розробці (за посиланням на папку)
plugins-web-part = Те, що він додає до екранів, не працює в застосунку Gasho (лише в Gasho у браузері).

## Its detail

plugins-asks-nothing = Не виконує дій із сеансами чи worktree
plugins-where = Де працює
plugins-where-everywhere = У застосунку й на всіх робочих серверах
plugins-where-app = Лише в застосунку
plugins-open-settings = Відкрити налаштування цього плагіна
plugins-enabled-at-once = Вмикається одразу після встановлення.
plugins-detail-installing = Встановлення…
plugins-detail-updating = Оновлення…
plugins-detail-changing = Змінення…
plugins-update-to = Оновити до v{ $version }
plugins-enable = Увімкнути
plugins-disable = Вимкнути
plugins-remove = Вилучити
plugins-remove-link = Вилучити (видалити посилання)
plugins-disabled-everywhere = Плагін вимкнено, тож він не працює на жодному робочому сервері.
plugins-no-working-servers = Жодного робочого сервера ще не зареєстровано.

## How its part on a working server stands

plugins-state-running = Працює
plugins-state-stopped = Запускається
plugins-state-off = Вимкнено
plugins-state-old = Старий gasho-daemon
plugins-state-failed = Збій

## Before it is installed

plugins-install-ask = Встановити { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Вмикається одразу після встановлення. Плагіни працюють із тими самими дозволами, що й екрани Gasho.
plugins-install-servers = Частина для робочих серверів працюватиме на всіх, зокрема на тих, які ви зареєструєте пізніше.

## Removing it, with 元に戻す

plugins-removed = Вилучено: { $name }
plugins-restored = Повернуто: { $name }

## Its settings

plugins-setting-shared = Спільне для всіх пристроїв
plugins-not-a-number = Введіть число.

## Errors

plugins-not-installed-now = Не вдалося встановити.
plugins-not-updated = Не вдалося оновити.
plugins-not-updated-to = Не вдалося оновити до { $version }.
plugins-not-removed = Не вдалося вилучити.
plugins-failed-why = { $failed } { $why }
plugins-waiting = Ще триває інша зміна.
plugins-is-missing = Плагін не встановлено.
plugins-is-disabled = Плагін вимкнено.
plugins-api-unsupported = Ця версія API плагінів не підтримується.
plugins-result-unknown = З’єднання із сервером Gasho втрачено, тож результат невідомий.
