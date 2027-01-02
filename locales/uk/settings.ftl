# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Налаштування
settings-none-found = Відповідних налаштувань немає.
settings-agents-heading = Типове для нових сеансів
settings-agents = Агенти

## 一般

settings-general = Загальні
settings-general-value-on = Надсилання: Ctrl+Enter
settings-general-value-off = Надсилання: Enter
settings-general-words = надсилати натисканням Ctrl+Enter новий рядок розрив рядка Return

settings-ctrl-enter-send = Надсилати натисканням Ctrl+Enter
settings-ctrl-enter-send-description = Коли ввімкнено, Enter у полі повідомлення починає новий рядок, а Ctrl+Enter (⌘+Enter на macOS) надсилає. Коли вимкнено, Enter надсилає, а Shift+Enter починає новий рядок. Діє лише на цьому пристрої.
settings-ctrl-enter-send-not-saved = Не вдалося зберегти спосіб надсилання. { $error }

## 表示

settings-display = Вигляд
settings-display-value = Текст розмови: { $size }px
settings-display-words = розмір тексту розмови шрифт зразок скинути до типового

settings-theme = Тема
settings-theme-description = Кольори всього екрана. Поки ви не виберете тему, використовуються кольори ввімкненого плагіна теми. Діє лише на цьому пристрої.
settings-theme-gasho = Gasho (типово)
settings-theme-light = Світла
settings-theme-not-saved = Не вдалося зберегти тему. { $error }
settings-theme-plugin-note = Тему можна вибрати в налаштуваннях, у розділі «Вигляд».
settings-theme-words = тема колірна схема кольори оформлення

settings-island-header = Показувати верхню панель як Dynamic Island
settings-island-header-description = Верхня панель на екрані сеансу ширяє над розмовою як Dynamic Island. Зазвичай вона згорнута й розгортається, коли навести на неї вказівник. Діє лише на цьому пристрої.
settings-island-header-not-saved = Не вдалося зберегти налаштування верхньої панелі. { $error }

settings-text-size = Розмір тексту розмови
settings-text-size-description = Текст розмови на екрані сеансу. Текст у полі повідомлення не змінюється. Діє лише на цьому пристрої.
settings-text-size-description-plugins = Текст розмови на екрані сеансу й текст на екранах плагінів. Поле повідомлення та кнопки не змінюються. Діє лише на цьому пристрої.
settings-text-size-standard = { " " }(типово)
settings-text-size-reset = Скинути до типового
settings-text-size-smaller = Менше
settings-text-size-larger = Більше
settings-text-size-sample = Зразок
settings-text-size-not-saved = Не вдалося зберегти розмір тексту. { $error }

settings-sample-request = Кнопка входу іноді не натискається. З’ясуй чому й виправ
settings-sample-cause = Причина була в умові, яка вимикає кнопку. Якщо до чи після адреси пошти стояли **пробіли**, адреса вважалася неправильною.
settings-sample-trimmed = Тепер пробіли до й після адреси вилучаються перед перевіркою
settings-sample-tested = Додано тест для `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Докладніше: { $title }

## 通知

settings-notifications = Сповіщення
settings-notifications-on = { $count ->
    [one] Увімкнено · { $count } вид
    [few] Увімкнено · { $count } види
    [many] Увімкнено · { $count } видів
   *[other] Увімкнено · { $count } видів
}
settings-notifications-off = Вимкнено
settings-notifications-words = дзвіночок системні сповіщення сповіщати на цьому пристрої сповіщення на головній готово чекає на вас готовий до промпту помилка

settings-notify = Сповіщати на цьому пристрої
settings-notify-description = Поки Gasho працює, системні сповіщення показують лише назву сеансу й вид сповіщення, але не зміст розмови. Коли Gasho на передньому плані, сповіщень на цьому пристрої немає. Діє лише на цьому пристрої.
settings-notify-choose = Увімкніть, щоб вибрати, про що сповіщати.
settings-notify-not-saved = Не вдалося зберегти налаштування сповіщень. { $error }
settings-notify-not-shown = Не вдалося показати сповіщення на цьому пристрої: { $why }

settings-home-notify = Сповіщення на екрані «Головна»
settings-home-notify-description = Види сповіщень, які враховуються в списку на екрані «Головна», у числі біля пункту «Головна» та на дзвіночках бічної панелі й вкладок. Сповіщення вимкнених видів усе одно зберігаються. Які з них надходять на цей пристрій, визначає «Сповіщати на цьому пристрої». Однаково на всіх пристроях.

settings-notify-done = Готово
settings-notify-done-note = Коли агент завершує відповідь
settings-notify-permission = Чекає на вас
settings-notify-permission-note = Коли запит дозволу, запитання чи план потребує вашої відповіді
settings-notify-idle = Готовий до промпту
settings-notify-idle-note = Коли після відповіді певний час немає нового промпту
settings-notify-error = Помилка
settings-notify-error-note = Коли сеанс зупиняється через помилку

## The agents' defaults

settings-agent-default = Типово для { $agent }
settings-no-effort = Без Effort
settings-claude-words = типовий агент типова модель типовий Effort Opus Fable Sonnet Haiku
settings-agent-words = типовий агент модель Effort
settings-qwen-words = типовий агент модель Effort без міркувань
settings-defaults-words = типовий агент модель Effort ціни

settings-default-agent = Зробити типовим агентом
settings-default-agent-claude = «+» запускає Claude Code. Вимикається, коли ви робите типовим іншого агента. Однаково на всіх пристроях.
settings-default-agent-other = «+» запускає { $agent }, а на робочому сервері, де { $agent } недоступний, — Claude Code. Вимкніть, щоб повернутися до Claude Code. Однаково на всіх пристроях.
settings-defaults-agent = Типовий агент
settings-defaults-agent-description = Агент, якого запускає «+». На робочому сервері, де вибраний агент недоступний, запускається Claude Code. Однаково на всіх пристроях.
settings-defaults-claude-description = Модель і Effort для нових сеансів Claude Code, запущених з екрана, плагіном чи командою gasho-daemon session launch. Якщо модель не має такого Effort, сеанс запускається з найближчим, який вона має. Після запуску модель і Effort сеансу можна змінити в полі повідомлення. Не діє, коли ви знову відкриваєте сеанс чи створюєте його форк. Однаково на всіх пристроях.
settings-defaults-pick-model = Вибір моделі
settings-defaults-models = Моделі { $agent }
settings-defaults-price = Вхідні ${ $input } · вихідні ${ $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Модель для нових сеансів Claude Code, запущених з екрана, плагіном чи командою gasho-daemon session launch. Після запуску модель сеансу можна змінити в полі повідомлення. Не діє, коли ви знову відкриваєте сеанс чи створюєте його форк. Однаково на всіх пристроях.
settings-claude-effort-description = Effort для нових сеансів Claude Code. Якщо модель його не має, сеанс запускається з найближчим, який вона має. Не діє, коли ви знову відкриваєте сеанс чи створюєте його форк. Однаково на всіх пристроях.
settings-agent-model-description = Модель і Effort для нових сеансів { $agent }, запущених з екрана, плагіном чи командою gasho-daemon session launch. Якщо { $agent } на робочому сервері не має чогось із цього, сеанс запускається без нього, а на екрані з’являється повідомлення про це. Не діє, коли ви знову відкриваєте сеанс чи створюєте його форк. Однаково на всіх пристроях.
settings-agent-model-description-near = Модель і Effort для нових сеансів { $agent }, запущених з екрана, плагіном чи командою gasho-daemon session launch. Якщо { $agent } на робочому сервері не має цієї моделі, сеанс запускається без неї. Якщо модель не має такого Effort, використовується найближчий. В обох випадках на екрані з’являється повідомлення про це. Не діє, коли ви знову відкриваєте сеанс чи створюєте його форк. Однаково на всіх пристроях.

settings-model-own = Як налаштовано в { $agent } на робочому сервері
settings-model-not-listed = Немає в списку
settings-model-not-anywhere = Немає в списку на жодному робочому сервері
settings-model-not-on-pro = Недоступно в плані Pro
settings-more-models = Інші моделі
settings-no-fable-on-pro = Fable недоступна на робочому сервері з планом Pro. Навіть якщо Fable — типова модель, сеанси там запускаються з типовою моделлю Claude Code.
settings-no-models-yet = Відкрийте сеанс { $agent }, і тут можна буде вибрати одну з моделей { $agent }.

settings-claude-effort-own = Запускається, як налаштовано в Claude Code на робочому сервері (effortLevel).
settings-agent-effort-own = Запускається, як налаштовано в { $agent }.
settings-model-without-effort = { $model } не має рівнів Effort.
settings-effort-none = Без міркувань
settings-effort-none-note = Відповідає без міркувань
settings-effort-minimal-note = Відповідає майже без міркувань
settings-effort-ultra-note = Думає найретельніше й сам ділить роботу на частини

settings-default-model-gone = Типової моделі «{ $model }» немає в списку { $agent } на жодному робочому сервері. Натомість сеанси запускаються з власною типовою моделлю { $agent }.
settings-default-effort-without = { $model } не має рівнів Effort. Сеанси запускаються без типового Effort «{ $effort }».
settings-default-effort-near = { $model } не має типового Effort «{ $effort }». Сеанси запускаються з найближчим доступним.
settings-default-effort-not-on-model = Типовий Effort «{ $effort }» не можна використати з { $model }. Натомість сеанси запускаються з власним типовим Effort { $agent }.
settings-default-effort-not-on-any = Типовий Effort «{ $effort }» не можна використати з жодною моделлю { $agent }. Натомість сеанси запускаються з власним типовим Effort { $agent }.

## サイドバー

settings-sidebar = Бічна панель
settings-sidebar-value-no-headings = Без заголовків worktree
settings-sidebar-value-headings = { $count ->
    [one] { $count } заголовок worktree
    [few] { $count } заголовки worktree
    [many] { $count } заголовків worktree
   *[other] { $count } заголовків worktree
}
settings-sidebar-value-items = { $count ->
    [one] { $count } пункт · сховано { $hidden }
    [few] { $count } пункти · сховано { $hidden }
    [many] { $count } пунктів · сховано { $hidden }
   *[other] { $count } пунктів · сховано { $hidden }
}
settings-sidebar-words = заголовки worktree власні статуси пункти бічної панелі змінити порядок інші інструменти відновити початковий порядок

settings-item-look = Вигляд пунктів бічної панелі
settings-item-look-description = Як показувати пункти вгорі бічної панелі, від «Головна» до «Налаштування». Діє лише на цьому пристрої.
settings-item-look-names = З назвами
settings-item-look-standard = (типово)
settings-item-look-tiles = Лише значки
settings-item-look-not-saved = Не вдалося зберегти вигляд пунктів бічної панелі. { $error }
settings-item-look-words = вигляд пунктів бічної панелі з назвами лише значки плитки

settings-items = Пункти бічної панелі
settings-items-description = Щоб змінити порядок, перетягуйте або натискайте ↑↓. Вимкніть пункт, доданий плагіном, щоб сховати його з бічної панелі; відкрити його можна буде в меню «Інші інструменти» над пунктом «Налаштування». Однаково на всіх пристроях.
settings-items-reset = Відновити початковий порядок
settings-items-drag = Перетягніть, щоб змінити порядок
settings-items-show = Показувати «{ $item }» на бічній панелі
settings-items-of-gasho = Частина Gasho
settings-items-of-plugin = Плагін { $plugin }
settings-items-of-plugin-hidden = Плагін { $plugin } · У меню «Інші інструменти»
settings-items-more = Інші інструменти
settings-items-more-holds = { $count ->
    [one] Містить { $count } схований пункт. Завжди над пунктом «Налаштування»
    [few] Містить { $count } сховані пункти. Завжди над пунктом «Налаштування»
    [many] Містить { $count } схованих пунктів. Завжди над пунктом «Налаштування»
   *[other] Містить { $count } схованих пунктів. Завжди над пунктом «Налаштування»
}
settings-items-more-empty = З’являється, лише коли є сховані пункти
settings-items-last = Завжди в кінці

settings-headings = Заголовки worktree
settings-headings-description = Заголовки, які видно, коли на бічній панелі вибрано групування «Власні статуси». Щоб побачити їх у цьому порядку, відкрийте меню ▤ списку worktree на бічній панелі й виберіть групування «Власні статуси». Щоб додати worktree під заголовок, перетягніть його туди. Worktree, яких немає під жодним заголовком, і ті, чий заголовок видалено, показано в кінці під заголовком «Інше». Заголовки та worktree під ними однакові на всіх пристроях.
settings-headings-count = { $count ->
    [one] { $count } заголовок
    [few] { $count } заголовки
    [many] { $count } заголовків
   *[other] { $count } заголовків
}
settings-headings-none = Заголовків ще немає. Усі worktree показано під заголовком «Інше».
settings-headings-add = Додати заголовок
settings-headings-delete = Видалити
settings-headings-too-long = Назва заголовка може містити до { $max } символів.
settings-move-up = Вгору
settings-move-down = Вниз

## プラグイン

settings-plugins = Плагіни
settings-plugins-words = налаштування плагінів
settings-orchestration-words = оркестратор ролі моделі для ролей кандидати Effort додати роль ліміт майже вичерпано ліміти сильні сторони моделей скинути до типових

## バージョン

settings-versions = Версії
settings-versions-words = версії gasho-hub gasho-daemon gasho-gpui API плагінів копіювати оновити
settings-versions-hub = Сервер Gasho (gasho-hub)
settings-versions-build = Збірка застосунку
settings-versions-plugin-api = API плагінів
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = API плагінів { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Копіювати версії
settings-versions-copied = Скопійовано
settings-versions-update = Оновити до { $version }
settings-versions-newer = Вийшла версія { $version }
settings-versions-open-updates = Відкрити оновлення на екрані «Пристрої»

## ログ

settings-logs = Журнали
settings-logs-words = лог журнал запис помилка попередження експорт
settings-logs-source = Чий журнал показати
settings-logs-level = Рівень
settings-logs-level-all = Усі рівні
settings-logs-level-info = Відомості й вище
settings-logs-level-warn = Попередження й вище
settings-logs-level-error = Лише помилки
settings-logs-since = Перший день
settings-logs-since-all = Від самого початку
settings-logs-since-day = Від: { $day }
settings-logs-until = Останній день
settings-logs-until-all = До найновіших
settings-logs-until-day = До: { $day }
settings-logs-search = Фільтр за словами
settings-logs-refresh = Оновити
settings-logs-export = Експортувати
settings-logs-offline = Не вдається прочитати журнал: немає зв’язку.
settings-logs-outdated = Щоб прочитати журнал, оновіть: { $programs }
settings-logs-off = Ведення журналу вимкнено в налаштуваннях.
settings-logs-unreadable = Не вдалося прочитати журнал.
settings-logs-no-answer = Відповідь не надійшла.
settings-logs-none = Немає відповідних рядків.
settings-logs-empty = Журналів поки немає.
settings-logs-end = Старіших записів немає.
settings-logs-searched = Відповідних рядків поки не знайдено.
settings-logs-search-on = Шукати далі
settings-logs-skipped = Рядки, які не вдалося прочитати: { $count }
settings-logs-saved = Збережено: { $file }
settings-logs-not-saved = Не вдалося зберегти: { $error }

## モニタ

settings-monitor = Монітор
settings-monitor-words = обладнання монітор CPU GPU процесор пам’ять диск мережа навантаження використання
settings-monitor-every = Оновлюється кожні 2 секунди
settings-monitor-outdated = Оновіть gasho-daemon і сервер Gasho, щоб побачити значення.
settings-monitor-outdated-direct = Оновіть gasho-daemon, щоб побачити значення.
settings-monitor-behind = Поки вікно позаду іншого, оновлення призупинено.
settings-monitor-stopped = Оновлення зупинилося.
settings-monitor-cores = { $count ->
    [one] { $count } ядро
    [few] { $count } ядра
    [many] { $count } ядер
   *[other] { $count } ядер
}
settings-monitor-load = Навантаження { $load }
settings-monitor-disk = Диск
settings-monitor-network = Мережа
settings-monitor-read = Читання { $speed }
settings-monitor-written = Запис { $speed }
settings-monitor-received = Отримано { $speed }
settings-monitor-sent = Надіслано { $speed }
settings-monitor-speed = { $amount }/с
settings-monitor-highest = Максимум { $speed }
settings-monitor-graph = Останні 5 хвилин: { $values }
settings-monitor-range = від { $low } до { $high }
settings-monitor-gpus-unreadable = Не вдається прочитати значення GPU
settings-monitor-no-gpu = Немає GPU
settings-monitor-gpu-driver = Не вдається прочитати використання: nvidia-smi недоступний
settings-monitor-gpu-permission = Не вдається прочитати використання: немає прав
settings-monitor-gpu-unsupported = Використання цього GPU прочитати не можна
settings-monitor-unreadable = Не вдається прочитати
settings-monitor-disk-space-unreadable = Не вдається прочитати зайняте місце
settings-monitor-disk-speed-unreadable = Не вдається прочитати швидкість читання й запису

## Errors

settings-file-missing = Файл налаштувань не знайдено.
settings-not-saved = Не вдалося зберегти: { $error }
settings-refused = Сервер Gasho відмовив.
settings-no-answer = Відповідь не надійшла.
