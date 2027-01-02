# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session }: відповідь готова
app-notification-error = { $session }: зупинено через помилку
app-notification-question = { $session }: є запитання до вас
app-notification-plan = { $session }: план чекає на ваше схвалення
app-notification-permission = { $session }: потрібен ваш дозвіл
app-notification-idle = { $session }: готовий до промпту
app-notice-done = Відповідь готова
app-notice-permission = Чекає на вас
app-notice-idle = Готовий до промпту
app-notice-error = Зупинено через помилку
app-notification-open = Відкрити

## Before the connection (src/ui/auth.rs)

app-connecting = Підключення до сервера Gasho…
app-connect-failed = Не вдається підключитися до сервера Gasho
app-connect-failed-note = Повторні спроби виконуються автоматично. Якщо ви змінили URL, натисніть «Підключитися».
app-server-url = URL сервера
app-reconnect = Підключитися
app-register-again = Зареєструвати знову
app-register-title = Зареєструйте цей пристрій
app-register-note = Щоб користуватися Gasho, зареєструйте цей пристрій за допомогою коду реєстрації.
app-registration-code = Код реєстрації
app-device-name = Назва цього пристрою
app-code-how = Код реєстрації можна отримати одним із цих способів. Код діє 10 хвилин, і використати його можна лише раз.
app-code-by-command = Виконайте { $command } на сервері Gasho
app-code-by-device = На зареєстрованому пристрої відкрийте екран «Пристрої» в Gasho
app-connects-to = Сервер: { $url }
app-change-server = Змінити

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Сервер Gasho (gasho-hub) старіший за цей застосунок, тож дещо не працюватиме як слід. Оновіть сервер Gasho на екрані «Пристрої».
app-outdated = Застосунок GPUI (gasho-gpui) старіший за сервер Gasho, тож дещо не працюватиме як слід. Оновіть застосунок GPUI.
app-open-devices = Відкрити «Пристрої»
app-open-releases = Відкрити релізи застосунку GPUI
app-list-unread-newer = Не вдалося прочитати новий список із сервера Gasho (gasho-hub). Показано попередній список, тож частина даних застаріла.
app-list-unread-first = Не вдалося прочитати список із сервера Gasho (gasho-hub), тож робочі сервери й сеанси не показано.
app-list-unread-update = { $told } Оновіть застосунок GPUI і сервер Gasho до найновіших версій.
app-list-unread = Не вдалося прочитати список.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = Доступна версія { $version }. Оновіть застосунок так само, як його встановлювали.
app-update-by-package = Доступна версія { $version }. Оновіть застосунок цією командою.
app-update-move-app = Доступна версія { $version }. Щоб оновити застосунок звідси, перенесіть { $app }.app до папки «Програми» й відкрийте його знову.
app-update-downloading = Завантаження версії { $version } ({ $percent }%)
app-update-checking = Перевірка версії { $version }…
app-update-ready = Версія { $version } готова до встановлення. Після перезапуску ненадісланий текст буде втрачено.
app-update-ready-unsaved = Версія { $version } готова до встановлення. Після перезапуску ненадісланий текст і незбережені зміни у файлах буде втрачено.
app-update-leave = Перезапустити
app-update-leaving = Перезапуск із версією { $version }…
app-update-failed = Не вдалося оновити до версії { $version }. { $why }.
app-update-again = Повторити
app-update-open-release = Відкрити реліз
app-update-did-not-start = Версія { $version } не запустилася, тож повернуто { $this }.
app-update-not-put = Не вдалося встановити версію { $version }, тож знову запущено { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Головна
app-worktree-not-listed = Цього worktree немає на бічній панелі.
app-worktree-empty = У цьому worktree немає сеансів. Запустіть новий кнопкою + праворуч від вкладок або знову відкрийте минулу розмову з історії ліворуч.
app-worktree-empty-without-tabs = У цьому worktree немає сеансів. Запустіть новий або знову відкрийте минулу розмову з історії ліворуч у рядку вище.
app-worktree-of-registered = Це worktree доданого вами репозиторію, тож воно буде на бічній панелі, доки є в списку Git.
app-worktree-of-registered-named = Це worktree доданого вами репозиторію ({ $repo }), тож воно буде на бічній панелі, доки є в списку Git.
app-worktree-forget = Вилучити з бічної панелі
app-session-starting = Сеанс запускається. Він скоро з’явиться.
app-session-not-gasho = Цей сеанс не показано, бо його запущено не з Gasho.
app-session-missing = Сеанс не знайдено. Він завершився, або gasho-daemon на цьому робочому сервері не підключено.
app-session-missing-on = Сеанс не знайдено. Він завершився, або gasho-daemon на { $server } не підключено.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Пошук worktree, сеансів і дій
app-palette-none = За запитом «{ $query }» нічого не знайдено
app-palette-move = Вибрати
app-palette-run = Виконати
app-palette-toggle = Відкрити чи закрити
app-palette-actions = Дії
app-palette-pages = Сторінки
app-palette-worktrees = Worktree
app-palette-sessions = Сеанси
app-palette-open-sidebar = Відкрити бічну панель
app-palette-fold-sidebar = Згорнути бічну панель
app-palette-next = Перейти до наступного worktree
app-palette-no-next = Це останнє worktree на бічній панелі.
app-palette-previous = Перейти до попереднього worktree
app-palette-no-previous = Це перше worktree на бічній панелі.
app-palette-next-session = Перейти до наступного сеансу
app-palette-no-next-session = Це останній сеанс на бічній панелі.
app-palette-previous-session = Перейти до попереднього сеансу
app-palette-no-previous-session = Це перший сеанс на бічній панелі.
app-palette-delete-session = Видалити відкритий сеанс…
app-palette-no-session = Доступно, коли відкрито сеанс.
app-palette-new-session = Новий сеанс…
app-palette-repos = Керувати репозиторіями…
app-palette-clone = Клонувати репозиторій…
app-palette-settings = Налаштування
app-palette-accounts = Акаунти
app-palette-branch = Гілка { $branch }
app-palette-folder = Папка { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = Назва нового заголовка
app-heading-name = Назва заголовка
app-filter-conversations = Фільтр за промптом чи першим рядком
app-search-settings = Пошук налаштувань
app-login-code = Код
app-api-name = Наприклад: корпоративний сервер інференсу
app-reaction-name = Наприклад: epic-review
app-folder-name = Наприклад: my-workspace
app-clone-repo = owner/name або URL на GitHub
app-clone-folder = Якщо порожньо — назва репозиторію
app-other-answer = Інше (відповісти своїми словами)
app-plan-feedback = Напишіть, що змінити, і Claude складе план заново
app-screen-feedback = Чому ні або що зробити натомість: пояснення для { $agent } (опційно)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Щоб користуватися ним, укажіть модель і ключ API в ~/.qwen/ на { $server }.
app-agent-needs-login = Щоб користуватися ним, виконайте { $command } на { $server }.
app-agent-not-checked = Не вдається перевірити { $agent } на { $server }.
app-launch-tip = { $action }: { $agent } (щоб вибрати агента, клацніть правою кнопкою або натисніть і утримуйте)
app-folder-missing = Укажіть папку.
app-launched = Запущено
app-launched-warning = Запущено ({ $warning })
app-not-launched = Не вдалося запустити.
app-not-launched-in = Новий сеанс у «{ $worktree }»: { $why }
app-unknown-reason = невідома причина
app-register-folder-in-panel = Цю папку можна додати через «Додати репозиторій» на бічній панелі.
app-register-folder-in-menu = Цю папку можна додати через «Керувати репозиторіями…» в меню фільтра.

## The open session (src/ui/mod.rs)

app-send-failed = Не вдалося надіслати
app-not-sent = Не вдалося надіслати.
app-task-not-stopped = Не вдалося зупинити.
app-not-answered = Не вдалося надіслати відповідь.
app-cancel-failed = Не вдалося скасувати.
app-background-not-kept = Не вдалося зберегти, чи розгорнуто список фонових завдань. { $error }
app-skills-outdated = gasho-daemon на цьому робочому сервері застарів і не може пропонувати навички. Оновіть gasho-daemon.
app-skills-failed = Не вдалося завантажити навички: { $error }
app-skills-not-loaded = невідома причина
app-skills-loading = Завантаження навичок…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = У цьому сеансі не можна вкладати файли.
app-attach-remove = У цьому сеансі не можна вкладати файли. Вилучіть вкладення.
app-attach-pick = Виберіть файли для вкладення
app-attach-pick-failed = Не вдалося відкрити вікно вибору файлів: { $error }
app-save-where-failed = Не вдалося відкрити вікно збереження: { $error }
app-file-saved = Збережено: { $path }
app-file-not-saved = Не вдалося зберегти: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Не вдалося завантажити минулі розмови.
app-history-not-reopened = Не вдалося знову відкрити розмову.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Не вдалося вийти: { $error }
app-worktree-not-moved = Не вдалося перенести { $worktrees } ({ $reason }).
app-worktree-not-moved-first = «{ $worktree }»
app-worktree-not-moved-next = { $worktrees }, «{ $worktree }»
app-sidebar-not-kept = Не вдалося зберегти стан бічної панелі. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Доступно
app-agent-logged-out = Вхід не виконано
app-agent-unknown = Не вдалося перевірити
app-agy-missing = agy не знайдено (додайте його до PATH або вкажіть шлях у GASHO_AGY_BIN)
app-agy-hub-outdated = Щоб користуватися ним, оновіть сервер Gasho до { $version } або новішої версії

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Відкрито
app-ref-draft = Чернетка
app-ref-done = Готово
app-ref-not-planned = Не заплановано
app-ref-merged = Злито
app-ref-closed = Закрито
app-ref-issue-opened = · відкрито { $date }
app-ref-pr-opened = · відкрито { $date }
app-ref-pr-merged = · закрито { $date }
app-ref-files = { $count ->
    [one] { $count } файл
    [few] { $count } файли
    [many] { $count } файлів
   *[other] { $count } файлів
}
app-ref-no-changes = Без змін
app-ref-sub-issues = Sub-issue { $done }/{ $total }
app-ref-no-sub-issues = Без sub-issue
app-ref-comments = { $count ->
    [one] { $count } коментар
    [few] { $count } коментарі
    [many] { $count } коментарів
   *[other] { $count } коментарів
}
app-ref-closed-on = Закрито { $date }
app-ref-missing = #{ $number } не знайдено
app-ref-failed = Не вдалося завантажити з GitHub
app-ref-gh-logged-out = На цій машині не виконано вхід у gh. Щоб побачити дані, виконайте gh auth login у терміналі.
app-ref-rate-limit = Досягнуто ліміту API. Спробуйте трохи згодом.
app-ref-gh-missing = На цій машині не встановлено gh.

## Small parts

app-resize-tip = Перетягніть, щоб змінити ширину (двічі клацніть, щоб скинути)
app-undo = Повернути
app-badge = { $count ->
    [one] { $count } сеанс чекає на вас
    [few] { $count } сеанси чекають на вас
    [many] { $count } сеансів чекають на вас
   *[other] { $count } сеансів чекають на вас
}
app-desktop-comment = Нативний застосунок { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Не вдається визначити, де має бути файл налаштувань (задайте { $variable })
app-config-failed = Не вдається прочитати чи записати файл налаштувань: { $error }
app-settings-not-kept = Не вдалося зберегти налаштування. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Цей пристрій не зареєстровано.
app-hub-shuts-out = Сервер Gasho не дозволяє підключення з мережі цього пристрою. Перевірте налаштування сервера (GASHO_ALLOW_NETS) або скористайтеся URL із https://.
app-hub-too-old = Цей gasho-hub застарів. Його протокол — { $protocol }, а цей застосунок підтримує { $from }–{ $to }.
app-hub-too-new = Цей застосунок GPUI застарів. Протокол gasho-hub — { $protocol }, а цей застосунок підтримує { $from }–{ $to }.
app-hub-url = URL має починатися з http:// або https://: { $url }
app-hub-not-there = { $url } не відповідає як сервер Gasho ({ $why }). { $then }
app-hub-not-where-told = { $hub }, на який вказує { $url }, не відповідає як сервер Gasho ({ $why })
app-hub-unreachable = Не вдається підключитися до сервера Gasho.
app-hub-status = { $path } повертає { $status }
app-hub-status-alone = Сервер Gasho повертає { $status }
app-hub-status-why = Сервер Gasho повертає { $status }: { $why }
app-hub-odd-answer = Відповідь { $path } не схожа на відповідь сервера Gasho
app-hub-not-ok = { $path } повертає ok: false
app-hub-not-json = Відповідь { $path } — не JSON із { "{" }"hub"{ "}" }
app-hub-not-url = Значення hub у { $path } — не URL: { $value }
app-hub-redirect-not-followed = Застосунок не перемикається автоматично на адресу, куди переспрямовує { $path }. Якщо ви перенесли сервер, зареєструйте цей пристрій знову з новим URL.
app-hub-not-followed = Застосунок не перемикається автоматично на { $hub }, на який вказує { $path }. Якщо ви перенесли сервер, зареєструйте цей пристрій знову з новим URL.
app-hub-no-cookie = У відповіді сервера Gasho немає cookie gasho_device
app-hub-refused-too-often = Забагато спроб. Зачекайте кілька хвилин і введіть код ще раз.
app-hub-refused-code = Код неправильний, його вже використано або термін його дії минув.
app-hub-refused = Помилка ({ $status }): { $why }
app-hub-answer-unread = Не вдається прочитати відповідь: { $error }
app-hub-file-unread = Не вдалося прочитати файл ({ $status })
app-hub-file-unread-why = Не вдалося прочитати файл ({ $status }): { $why }
app-hub-file-cut = Не вдалося прочитати файл повністю: { $error }
app-hub-file-cut-or-changed = З’єднання перервалося, або файл змінився під час читання
app-hub-file-size-unknown = Не вдалося дізнатися розмір файлу
app-hub-file-refused = Робочий сервер не зміг прочитати цей файл (403)
app-hub-file-gone = Файлу немає (його видалено або переміщено)
app-hub-file-offline = Не вдалося прочитати файл, бо робочий сервер офлайн (503)
app-hub-file-no-answer = Робочий сервер не відповів (504)
app-hub-file-too-large = Файл завеликий (ліміт: { $limit } МіБ)
app-hub-image-failed = Не вдалося прочитати зображення: { $error }
app-hub-image-unread = Не вдалося прочитати зображення ({ $status })
app-hub-download-failed = Не вдалося завантажити файл ({ $status })
app-hub-download-failed-why = Не вдалося завантажити файл ({ $status }): { $why }
app-hub-save-cut = Не вдалося зберегти файл повністю: { $error }
app-hub-save-not-placed = Не вдалося помістити файл у вибране місце: { $error }
app-hub-no-temporary = Не вдалося створити тимчасовий файл
app-hub-no-temporary-why = Не вдалося створити тимчасовий файл: { $error }
app-hub-no-connection = Не вдається підключитися до gasho-hub: { $error }
app-hub-component-refused = Не вдалося завантажити компонент ({ $status })
app-hub-component-refused-why = Не вдалося завантажити компонент ({ $status }): { $why }
app-hub-component-failed = Не вдалося завантажити компонент: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = Уже триває інше оновлення. Дочекайтеся його завершення.
app-update-unreachable = Не вдається підключитися до сайту завантаження: { $error }
app-update-status = Сайт завантаження повертає { $status }
app-update-answer-unread = Не вдається прочитати відповідь сайту завантаження: { $error }
app-update-cut = Завантаження перервалося: { $error }
app-update-no-folder = Не вдається створити папку для оновлення: { $error }
app-update-no-lock = Не вдається отримати блокування для оновлення: { $error }
app-update-not-written = Не вдається зберегти завантажений файл: { $error }
app-update-wrong-size = Розмір { $file } — { $came } Б, а на сайті завантаження вказано { $told } Б
app-update-wrong-sha256 = SHA-256 файлу { $file } не збігається з указаним на сайті завантаження
app-update-not-unpacked = Не вдається розпакувати { $file }: { $error }
app-update-bad-path = В архіві є посилання або шлях, що веде за його межі: { $path }
app-update-without-app = У { $file } немає цього застосунку
app-update-no-program = В архіві немає виконуваного файлу, який можна запустити
app-update-not-run = Не вдається запустити нову версію: { $error }
app-update-run-failed = Не вдається запустити нову версію ({ $status })
app-update-says-nothing = Нова версія не повідомляє, який це застосунок
app-update-says-unread = Не вдається прочитати відповідь нової версії
app-update-other-app = В архіві { $found }, а не { $told }
app-update-not-started = Не вдається запустити процес оновлення: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Не вдається підключитися до { $url }: { $error }
app-ws-cookie = Не вдається записати збережений токен у cookie
app-ws-no-wait = Не вдається налаштувати очікування WebSocket: { $error }
app-ws-no-thread = Не вдається створити потік WebSocket: { $error }
app-ws-handshake = Вичерпано час на встановлення з’єднання (handshake)
app-ws-ping = gasho-hub не відповідає на ping
app-ws-closed = gasho-hub закрив з’єднання
app-ws-closed-code = gasho-hub закрив з’єднання ({ $code })
app-ws-closed-why = gasho-hub закрив з’єднання ({ $code }: { $reason })
app-ws-cut = З’єднання з gasho-hub втрачено
app-ws-kind = Неможливо очікувати на з’єднання цього типу
app-ws-address = Не вдається знайти адресу { $host }
app-ws-full = Не вдалося надіслати: gasho-hub не приймає повідомлення
app-ws-too-large = Не вдалося надіслати повідомлення: воно завелике

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = На сторінці немає gashoHost
app-page-version = Версії gashoHost не збігаються (сторінка: { $page }, цей застосунок: { $app })
app-page-stopped = Застосунок перестав працювати: { $error }
app-page-no-reason = Сторінка не повідомила причину
app-page-no-answer = Сторінка не відповіла
app-direct-registers-both = Разом із застосунком реєструється і gasho-daemon на цьому комп’ютері; заголовки й налаштування збережуться.
app-direct-back = Користуватися без реєстрації
app-direct-moved = gasho-daemon на цьому комп’ютері зареєстровано на сервері Gasho. Зареєструйте й цей пристрій, щоб продовжити з того самого місця.
app-direct-not-registered = Не вдалося зареєструвати gasho-daemon на цьому комп’ютері: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Застосунок Android не надав хост
