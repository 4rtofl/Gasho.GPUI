# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session }: ответ готов
app-notification-error = { $session }: остановка из-за ошибки
app-notification-question = { $session }: есть вопрос к вам
app-notification-plan = { $session }: план ждёт вашего одобрения
app-notification-permission = { $session }: нужно ваше разрешение
app-notification-idle = { $session }: готов к вводу
app-notice-done = Ответ готов
app-notice-permission = Ждёт вас
app-notice-idle = Готов к вводу
app-notice-error = Остановка из-за ошибки
app-notification-open = Открыть

## Before the connection (src/ui/auth.rs)

app-connecting = Подключение к серверу Gasho…
app-connect-failed = Не удаётся подключиться к серверу Gasho
app-connect-failed-note = Попытки подключения повторяются автоматически. Если вы изменили URL, нажмите «Повторить».
app-server-url = URL сервера
app-reconnect = Повторить
app-register-again = Зарегистрировать заново
app-register-title = Регистрация этого устройства
app-register-note = Чтобы пользоваться Gasho, зарегистрируйте это устройство с помощью кода регистрации.
app-registration-code = Код регистрации
app-device-name = Имя этого устройства
app-code-how = Получить код регистрации можно одним из этих способов. Код действует 10 минут, использовать его можно один раз.
app-code-by-command = Выполните { $command } на сервере Gasho
app-code-by-device = Откройте в Gasho экран «Устройства» на зарегистрированном устройстве
app-connects-to = Сервер: { $url }
app-change-server = Изменить

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Сервер Gasho (gasho-hub) старее этого приложения, поэтому кое-что может работать неправильно. Обновите сервер Gasho на экране «Устройства».
app-outdated = Приложение GPUI (gasho-gpui) старее сервера Gasho, поэтому кое-что может работать неправильно. Обновите приложение GPUI.
app-open-devices = Открыть «Устройства»
app-open-releases = Открыть релизы приложения GPUI
app-list-unread-newer = Не удалось прочитать новый список с сервера Gasho (gasho-hub). Показан предыдущий список, поэтому часть данных устарела.
app-list-unread-first = Не удалось прочитать список с сервера Gasho (gasho-hub), поэтому рабочие серверы и сеансы не показаны.
app-list-unread-update = { $told } Обновите приложение GPUI и сервер Gasho до последних версий.
app-list-unread = Не удалось прочитать список.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = Доступна версия { $version }. Обновите приложение тем же способом, каким его устанавливали.
app-update-by-package = Доступна версия { $version }. Обновите приложение этой командой.
app-update-move-app = Доступна версия { $version }. Чтобы обновить приложение отсюда, переместите { $app }.app в папку «Программы» и откройте его снова.
app-update-downloading = Скачивание версии { $version } ({ $percent }%)
app-update-checking = Проверка версии { $version }…
app-update-ready = Версия { $version } готова к установке. При перезапуске пропадёт неотправленный текст.
app-update-ready-unsaved = Версия { $version } готова к установке. При перезапуске пропадут неотправленный текст и несохранённые изменения в файлах.
app-update-leave = Перезапустить
app-update-leaving = Перезапуск с версией { $version }…
app-update-failed = Не удалось обновить до версии { $version }. { $why }.
app-update-again = Повторить
app-update-open-release = Открыть релиз
app-update-did-not-start = Версия { $version } не запустилась, поэтому возвращена { $this }.
app-update-not-put = Не удалось установить версию { $version }, поэтому снова запущена { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Главная
app-worktree-not-listed = Этого worktree нет в боковой панели.
app-worktree-empty = В этом worktree нет сеансов. Запустите новый кнопкой + справа от вкладок или откройте прошлую беседу из истории слева.
app-worktree-empty-without-tabs = В этом worktree нет сеансов. Запустите новый или откройте прошлую беседу из истории слева в строке выше.
app-worktree-of-registered = Это worktree добавленного вами репозитория, поэтому он остаётся в боковой панели, пока есть в списке Git.
app-worktree-of-registered-named = Это worktree добавленного вами репозитория ({ $repo }), поэтому он остаётся в боковой панели, пока есть в списке Git.
app-worktree-forget = Убрать из боковой панели
app-session-starting = Сеанс запускается и скоро появится.
app-session-not-gasho = Этот сеанс не показан, потому что запущен не из Gasho.
app-session-missing = Этот сеанс не найден. Он завершён, или gasho-daemon на этом рабочем сервере не подключён.
app-session-missing-on = Этот сеанс не найден. Он завершён, или gasho-daemon на { $server } не подключён.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Поиск worktree, сеансов и действий
app-palette-none = По запросу «{ $query }» ничего не найдено
app-palette-move = Выбрать
app-palette-run = Выполнить
app-palette-toggle = Открыть или закрыть
app-palette-actions = Действия
app-palette-pages = Страницы
app-palette-worktrees = Worktree
app-palette-sessions = Сеансы
app-palette-open-sidebar = Открыть боковую панель
app-palette-fold-sidebar = Свернуть боковую панель
app-palette-next = Перейти к следующему worktree
app-palette-no-next = Это последний worktree в боковой панели.
app-palette-previous = Перейти к предыдущему worktree
app-palette-no-previous = Это первый worktree в боковой панели.
app-palette-next-session = Перейти к следующему сеансу
app-palette-no-next-session = Это последний сеанс в боковой панели.
app-palette-previous-session = Перейти к предыдущему сеансу
app-palette-no-previous-session = Это первый сеанс в боковой панели.
app-palette-delete-session = Удалить открытый сеанс…
app-palette-no-session = Доступно, когда открыт сеанс.
app-palette-new-session = Новый сеанс…
app-palette-repos = Управлять репозиториями…
app-palette-clone = Клонировать репозиторий…
app-palette-settings = Настройки
app-palette-accounts = Аккаунты
app-palette-branch = Ветка { $branch }
app-palette-folder = Папка { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = Название нового раздела
app-heading-name = Название раздела
app-filter-conversations = Фильтр по промпту или первой строке
app-search-settings = Поиск настроек
app-login-code = Код
app-api-name = Например: корпоративный сервер инференса
app-reaction-name = Например: epic-review
app-folder-name = Например: my-workspace
app-clone-repo = owner/name или URL на GitHub
app-clone-folder = Если пусто — имя репозитория
app-other-answer = Другое (ответить своими словами)
app-plan-feedback = Напишите, что изменить, и Claude составит план заново
app-screen-feedback = Напишите { $agent } причину или что сделать вместо этого (необязательно)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Чтобы использовать, укажите модель и API-ключ в ~/.qwen/ на { $server }.
app-agent-needs-login = Чтобы использовать, выполните { $command } на { $server }.
app-agent-not-checked = Не удаётся проверить { $agent } на { $server }.
app-launch-tip = { $action }: { $agent } (другого агента можно выбрать правой кнопкой мыши или долгим нажатием)
app-folder-missing = Укажите папку.
app-launched = Запущено
app-launched-warning = Запущено ({ $warning })
app-not-launched = Не удалось запустить.
app-not-launched-in = Новый сеанс в «{ $worktree }»: { $why }
app-unknown-reason = причина неизвестна
app-register-folder-in-panel = Эту папку можно добавить через «Добавить репозиторий» в боковой панели.
app-register-folder-in-menu = Эту папку можно добавить через «Управлять репозиториями…» в меню фильтра.

## The open session (src/ui/mod.rs)

app-send-failed = Не удалось отправить
app-not-sent = Не удалось отправить.
app-task-not-stopped = Не удалось остановить.
app-not-answered = Не удалось отправить ответ.
app-cancel-failed = Не удалось отменить.
app-background-not-kept = Не удалось сохранить, открыт ли список фоновых задач. { $error }
app-skills-outdated = gasho-daemon на этом рабочем сервере слишком старый и не может предлагать навыки. Обновите gasho-daemon.
app-skills-failed = Не удалось загрузить навыки: { $error }
app-skills-not-loaded = причина неизвестна
app-skills-loading = Загрузка навыков…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = В этом сеансе нельзя прикреплять файлы.
app-attach-remove = В этом сеансе нельзя прикреплять файлы. Уберите вложения.
app-attach-pick = Выберите файлы для вложения
app-attach-pick-failed = Не удалось открыть окно выбора файлов: { $error }
app-save-where-failed = Не удалось открыть окно сохранения: { $error }
app-file-saved = Сохранено: { $path }
app-file-not-saved = Не удалось сохранить: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Не удалось загрузить прошлые беседы.
app-history-not-reopened = Не удалось снова открыть беседу.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Не удалось выйти из аккаунта: { $error }
app-worktree-not-moved = Не удалось переместить { $worktrees } ({ $reason }).
app-worktree-not-moved-first = «{ $worktree }»
app-worktree-not-moved-next = { $worktrees }, «{ $worktree }»
app-sidebar-not-kept = Не удалось сохранить состояние боковой панели. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Доступен
app-agent-logged-out = Вход не выполнен
app-agent-unknown = Не удалось проверить
app-agy-missing = Не удаётся найти agy (добавьте его в PATH или укажите путь в GASHO_AGY_BIN)
app-agy-hub-outdated = Чтобы использовать, обновите сервер Gasho до { $version } или новее

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Открыто
app-ref-draft = Черновик
app-ref-done = Готово
app-ref-not-planned = Не планируется
app-ref-merged = Слито
app-ref-closed = Закрыто
app-ref-issue-opened = · открыто { $date }
app-ref-pr-opened = · открыто { $date }
app-ref-pr-merged = · закрыто { $date }
app-ref-files = { $count ->
    [one] { $count } файл
    [few] { $count } файла
    [many] { $count } файлов
   *[other] { $count } файлов
}
app-ref-no-changes = Нет изменений
app-ref-sub-issues = Sub-issue: { $done }/{ $total }
app-ref-no-sub-issues = Нет sub-issue
app-ref-comments = { $count ->
    [one] { $count } комментарий
    [few] { $count } комментария
    [many] { $count } комментариев
   *[other] { $count } комментариев
}
app-ref-closed-on = Закрыто { $date }
app-ref-missing = Не удаётся найти #{ $number }
app-ref-failed = Не удалось загрузить с GitHub
app-ref-gh-logged-out = На этой машине не выполнен вход в gh. Чтобы увидеть данные, выполните gh auth login в терминале.
app-ref-rate-limit = Достигнут лимит API. Повторите попытку позже.
app-ref-gh-missing = На этой машине не установлен gh.

## Small parts

app-resize-tip = Потяните, чтобы изменить ширину (двойной щелчок — сброс)
app-undo = Вернуть
app-badge = { $count ->
    [one] { $count } сеанс ждёт вас
    [few] { $count } сеанса ждут вас
    [many] { $count } сеансов ждут вас
   *[other] { $count } сеансов ждут вас
}
app-desktop-comment = Нативное приложение { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Не удаётся определить, где хранить файл настроек (задайте { $variable })
app-config-failed = Не удаётся прочитать или записать файл настроек: { $error }
app-settings-not-kept = Не удалось сохранить настройки. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Это устройство не зарегистрировано.
app-hub-shuts-out = Сервер Gasho не разрешает подключения из сети этого устройства. Проверьте настройки сервера (GASHO_ALLOW_NETS) или используйте URL с https://.
app-hub-too-old = Этот gasho-hub слишком старый. Его протокол — { $protocol }, а это приложение поддерживает { $from }–{ $to }.
app-hub-too-new = Это приложение GPUI слишком старое. Протокол gasho-hub — { $protocol }, а это приложение поддерживает { $from }–{ $to }.
app-hub-url = URL должен начинаться с http:// или https://: { $url }
app-hub-not-there = { $url } не отвечает как сервер Gasho ({ $why }). { $then }
app-hub-not-where-told = { $hub }, куда указывает { $url }, не отвечает как сервер Gasho ({ $why })
app-hub-unreachable = Не удаётся подключиться к серверу Gasho.
app-hub-status = Ответ от { $path }: { $status }
app-hub-status-alone = Сервер Gasho вернул { $status }
app-hub-status-why = Сервер Gasho вернул { $status }: { $why }
app-hub-odd-answer = Ответ от { $path } не похож на ответ сервера Gasho
app-hub-not-ok = В ответе от { $path } указано ok: false
app-hub-not-json = Ответ от { $path } — не JSON с { "{" }"hub"{ "}" }
app-hub-not-url = Значение hub в { $path } — не URL: { $value }
app-hub-redirect-not-followed = Приложение не переключается автоматически на адрес, куда перенаправляет { $path }. Если вы перенесли сервер, зарегистрируйте это устройство заново с новым URL.
app-hub-not-followed = Приложение не переключается автоматически на { $hub }, куда указывает { $path }. Если вы перенесли сервер, зарегистрируйте это устройство заново с новым URL.
app-hub-no-cookie = В ответе сервера Gasho нет cookie gasho_device
app-hub-refused-too-often = Слишком много попыток. Подождите несколько минут и введите код ещё раз.
app-hub-refused-code = Код неверен, уже использован или истёк.
app-hub-refused = Ошибка ({ $status }): { $why }
app-hub-answer-unread = Не удаётся прочитать ответ: { $error }
app-hub-file-unread = Не удалось прочитать файл ({ $status })
app-hub-file-unread-why = Не удалось прочитать файл ({ $status }): { $why }
app-hub-file-cut = Не удалось прочитать файл целиком: { $error }
app-hub-file-cut-or-changed = Соединение прервалось, или файл изменился во время чтения
app-hub-file-size-unknown = Не удалось узнать размер файла
app-hub-file-refused = Рабочий сервер не смог прочитать этот файл (403)
app-hub-file-gone = Файла нет (он удалён или перемещён)
app-hub-file-offline = Не удалось прочитать файл: рабочий сервер не в сети (503)
app-hub-file-no-answer = Рабочий сервер не ответил (504)
app-hub-file-too-large = Файл слишком большой (максимум { $limit } МиБ)
app-hub-image-failed = Не удалось прочитать изображение: { $error }
app-hub-image-unread = Не удалось прочитать изображение ({ $status })
app-hub-download-failed = Не удалось скачать файл ({ $status })
app-hub-download-failed-why = Не удалось скачать файл ({ $status }): { $why }
app-hub-save-cut = Не удалось сохранить файл целиком: { $error }
app-hub-save-not-placed = Не удалось поместить файл в выбранное место: { $error }
app-hub-no-temporary = Не удалось создать временный файл
app-hub-no-temporary-why = Не удалось создать временный файл: { $error }
app-hub-no-connection = Не удаётся подключиться к gasho-hub: { $error }
app-hub-component-refused = Не удалось скачать компонент ({ $status })
app-hub-component-refused-why = Не удалось скачать компонент ({ $status }): { $why }
app-hub-component-failed = Не удалось скачать компонент: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = Уже выполняется другое обновление. Дождитесь его завершения.
app-update-unreachable = Не удаётся подключиться к сайту загрузки: { $error }
app-update-status = Сайт загрузки вернул { $status }
app-update-answer-unread = Не удаётся прочитать ответ сайта загрузки: { $error }
app-update-cut = Скачивание прервалось: { $error }
app-update-no-folder = Не удаётся создать папку для обновления: { $error }
app-update-no-lock = Не удаётся получить блокировку для обновления: { $error }
app-update-not-written = Не удаётся сохранить скачанный файл: { $error }
app-update-wrong-size = Размер { $file } — { $came } Б, а на сайте загрузки указано { $told } Б
app-update-wrong-sha256 = SHA-256 файла { $file } не совпадает с указанным на сайте загрузки
app-update-not-unpacked = Не удаётся распаковать { $file }: { $error }
app-update-bad-path = В архиве есть ссылка или путь, ведущий за его пределы: { $path }
app-update-without-app = В { $file } нет этого приложения
app-update-no-program = В архиве нет исполняемого файла, который можно запустить
app-update-not-run = Не удаётся запустить новую версию: { $error }
app-update-run-failed = Не удаётся запустить новую версию ({ $status })
app-update-says-nothing = Новая версия не сообщает, какое это приложение
app-update-says-unread = Не удаётся прочитать ответ новой версии
app-update-other-app = В архиве { $found }, а не { $told }
app-update-not-started = Не удаётся запустить процесс обновления: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Не удаётся подключиться к { $url }: { $error }
app-ws-cookie = Не удаётся записать сохранённый токен в cookie
app-ws-no-wait = Не удаётся настроить ожидание WebSocket: { $error }
app-ws-no-thread = Не удаётся запустить поток WebSocket: { $error }
app-ws-handshake = Истекло время ожидания рукопожатия
app-ws-ping = gasho-hub не отвечает на ping
app-ws-closed = gasho-hub закрыл соединение
app-ws-closed-code = gasho-hub закрыл соединение ({ $code })
app-ws-closed-why = gasho-hub закрыл соединение ({ $code }: { $reason })
app-ws-cut = Соединение с gasho-hub прервалось
app-ws-kind = Соединения этого типа не поддерживают ожидание
app-ws-address = Не удаётся найти адрес { $host }
app-ws-full = Не удалось отправить: gasho-hub не принимает сообщения
app-ws-too-large = Не удалось отправить сообщение: оно слишком большое

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = На странице нет gashoHost
app-page-version = Версии gashoHost не совпадают (страница: { $page }, это приложение: { $app })
app-page-stopped = Приложение перестало работать: { $error }
app-page-no-reason = Страница не сообщила причину
app-page-no-answer = Страница не ответила
app-direct-registers-both = Вместе с приложением регистрируется и gasho-daemon на этом компьютере; разделы и настройки сохранятся.
app-direct-back = Использовать без регистрации
app-direct-moved = gasho-daemon на этом компьютере зарегистрирован на сервере Gasho. Зарегистрируйте и это устройство, чтобы продолжить с того же места.
app-direct-not-registered = Не удалось зарегистрировать gasho-daemon на этом компьютере: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Приложение Android не предоставило хост
