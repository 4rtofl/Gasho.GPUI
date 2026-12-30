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
plugins-runs = Команди, які запускає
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
plugins-may-process = Запускати команди
plugins-may-github-read = Читати дані з GitHub
plugins-may-github-write = Записувати дані на GitHub
plugins-may-files-read = Читати файли репозиторіїв
plugins-may-session-read = Читати розмови сеансів
plugins-may-session-ask = Ставити запитання в копії сеансу
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = Дозволи: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Не працює на робочому сервері.
plugins-old-daemon = Є робочий сервер зі старим gasho-daemon.
plugins-old-daemons = gasho-daemon на { $servers } застарів, тож ця версія там не працюватиме. Спершу оновіть gasho-daemon.
plugins-old-daemons-of-all = gasho-daemon на { $servers } застарів, тож нові версії цих плагінів там не працюватимуть: { $plugins }. Спершу оновіть gasho-daemon.
plugins-not-in-catalog = Немає в каталозі GashoPlugins.
plugins-absorbed = Це вже частина Gasho. Вилучіть плагін.
plugins-two-themes = Увімкнено дві або більше тем, а використовується { $theme }. Вимкніть ті, які не потрібні.
plugins-version-needs-api = Для { $version } потрібен API { $api }.
plugins-needs-api = Не працює в цьому Gasho (потрібен API { $api }).
plugins-disabled = Вимкнено.
plugins-in-development = У розробці (за посиланням на папку)
plugins-web-part = Те, що він додає до екранів, не працює в застосунку Gasho (лише в Gasho у браузері).
plugins-component-views = Те, що він додає до екранів, не працює в цьому Gasho (працює в Gasho Canary).

## Its detail

plugins-asks-nothing = Не виконує дій із сеансами чи worktree
plugins-where = Де працює
plugins-where-everywhere = У застосунку й на всіх робочих серверах
plugins-where-app = Лише в застосунку
plugins-where-hub = У застосунку й на сервері Gasho
plugins-where-hub-and-everywhere = У застосунку, на сервері Gasho й на всіх робочих серверах
plugins-where-unknown = Може працювати й поза застосунком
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
plugins-is-missing = Плагін не встановлено.
plugins-is-disabled = Плагін вимкнено.
plugins-api-unsupported = Ця версія API плагінів не підтримується.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = У цьому плагіні немає компонента для роботи в застосунку (app).
plugins-part-newer-api = Цей Gasho підтримує частини app з API плагінів { $api } і нижче (цьому плагіну потрібен { $wanted }).
plugins-part-disabled = Плагін «{ $name }» вимкнено.
plugins-part-unavailable = На цьому комп’ютері не можна запускати частини app.
plugins-part-not-here = На цьому екрані не можна запускати частини app плагінів.
plugins-part-no-wasmtime = Не вдалося підготувати wasmtime: { $error }
plugins-part-no-thread = Не вдається створити потік плагіна: { $error }
plugins-part-no-runtime = Не вдається підготувати середовище виконання плагіна: { $error }
plugins-part-stopped = Плагін зупинився.
plugins-part-panicked = Плагін зупинено, бо під час його виконання в Gasho стався збій.
plugins-part-failed = Сталася помилка. Докладніше — у журналі Gasho.
plugins-component-wrong-shape = Неправильний формат компонента: { $error }
plugins-component-too-large = Компонент завеликий ({ $size } Б).
plugins-component-unread = Не вдалося прочитати компонент: { $error }
plugins-call-no-answer = Сервер Gasho не відповів.
plugins-call-not-sent = Не вдалося надіслати дані на сервер Gasho.
plugins-call-bad-json = Значення — не JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Цього екрана більше немає. Відкрийте його знову.
plugins-view-unknown-part = Ця версія Gasho не може показати цей елемент
plugins-view-bad-tree = Дерево елементів екрана має неправильний формат.
plugins-view-no-part = Частина плагіна, яка показує цей екран, зараз не працює.
plugins-view-starting = Запуск…
plugins-view-old-daemon = gasho-daemon на цьому робочому сервері застарів і не може запустити цей плагін. Оновіть gasho-daemon.
plugins-view-part-failed = Не вдалося запустити плагін.
plugins-view-server-missing = Робочий сервер для цього екрана не знайдено.
plugins-view-server-offline = Немає з’єднання із { $server }, тож показати цей екран не можна.
plugins-view-unusable = Показати цей екран не можна, бо плагін «{ $plugin }» недоступний на { $server } ({ $why }).
plugins-view-why-old = там працює версія, яка не підтримує цей екран
plugins-view-why-not-there = його там не встановлено
plugins-view-too-many = Відкрито забагато екранів плагінів. Закрийте інші.
plugins-view-timed-out = Зупинено, бо виконання тривало надто довго.
plugins-view-offline = Робочий сервер офлайн. Коли він підключиться, можна буде продовжити з того самого місця.
plugins-view-still-loading = Екран завантажується. Зачекайте трохи й спробуйте ще раз.
plugins-view-not-sent-why = Не вдалося надіслати. { $why }
plugins-view-hub-lost-unsent = Не вдалося надіслати: з’єднання із сервером Gasho втрачено.
plugins-view-server-lost = З’єднання з робочим сервером втрачено, тож результат невідомий.
plugins-view-server-lost-unsent = Не вдалося надіслати: з’єднання з робочим сервером втрачено.
plugins-view-part-lost = Плагін зупинився, тож результат невідомий.
plugins-view-part-lost-unsent = Не вдалося надіслати: плагін зупинився.
plugins-view-no-terminal = Термінал цього сеансу не відкрито.
plugins-number-between = Введіть число від { $min } до { $max }.
plugins-number-at-least = Введіть число { $min } або більше.
plugins-number-at-most = Введіть число { $max } або менше.
plugins-view-board-keys = Переміщуйте стрілками й натисніть Enter, щоб поставити. Esc поверне на попереднє місце.
plugins-view-menu = Меню
plugins-view-details = Докладніше
plugins-view-pick = Вибрати
plugins-view-choose = Виберіть варіант
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = Вилучити «{ $name }»
plugins-view-lines-before = { $count ->
    [one] Показати { $count } попередній рядок
    [few] Показати { $count } попередні рядки
    [many] Показати { $count } попередніх рядків
   *[other] Показати { $count } попередніх рядків
}
plugins-view-lines-after = { $count ->
    [one] Показати ще { $count } рядок
    [few] Показати ще { $count } рядки
    [many] Показати ще { $count } рядків
   *[other] Показати ще { $count } рядків
}
plugins-view-bad-image = Не вдається прочитати цей формат
plugins-view-filter = Фільтр
plugins-view-create = Створити «{ $name }»
plugins-view-picker-loading = Завантаження…
plugins-view-picker-none = Нічого не знайдено.
plugins-view-picker-more = Є й інші. Продовжуйте вводити назву.
plugins-view-picker-apply = Застосувати
plugins-view-unknown-server = Невідомий робочий сервер: { $server }.
plugins-view-no-session = Цей сеанс ({ $id }) не знайдено. Він завершився, або gasho-daemon на його робочому сервері не підключено.
plugins-view-no-worktree = Це worktree ({ $path }) не знайдено.
plugins-view-one-talk = На одному екрані можна показати лише одну розмову.
plugins-view-not-managed = Цей сеанс не показано, бо його запущено не з Gasho.
plugins-view-may-not-send = { $plugin } не має дозволу надсилати повідомлення в сеанси (permissions у gasho-plugin.json).
plugins-view-talk-unread = Не вдалося прочитати розмову: { $why }
plugins-view-talk-waits = Чекає на вас. Дайте відповідь на екрані сеансу.
plugins-view-talk-works = Працює…
plugins-no-page = Такої сторінки немає.
plugins-no-panel = Такої панелі немає.
plugins-no-settings = Екрана налаштувань немає.
plugins-no-tile = Такої плитки немає.
plugins-no-view = Такого екрана немає.
plugins-not-on-server = Цей плагін не встановлено на сервері Gasho.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = Не вдалося перемістити сеанс «{ $session }» ({ $why }).
