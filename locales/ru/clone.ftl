# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Запустить новый сеанс
clone-launch-note = Запускает сеанс на рабочем сервере. Писать в него можно из Gasho.
clone-launch-note-claude = Запускает { $command } на рабочем сервере. Писать в него можно из Gasho, а управлять — ещё и из официального приложения.
clone-launch-no-server = Нет рабочего сервера, на котором можно запустить сеанс. Нужен подключённый сервер, который может открывать терминалы для сеансов (см. строку о терминале в gasho-daemon doctor).
clone-launch-server = Рабочий сервер
clone-launch-name = Имя (необязательно)
clone-launch-name-claude = Имя (необязательно, видно и в Claude)
clone-launch-name-by-codex = Если пусто, имя выберет Codex
clone-launch-name-by-message = Если пусто — первое сообщение
clone-launch-name-example = Например: исследование Bobert
clone-launch-agent = Агент
clone-launch-account-default = { $name } (основной)
clone-launch-other-folder = Указать другую папку…
clone-launch-folder-example = /home/rg/repos/… (абсолютный путь)
clone-launch-folders-note = В списке — папки, которым доверяет Claude Code, и их родительские папки. Если Claude Code ещё не доверяет папке, перед запуском сеанса вас спросят, доверять ли ей.
clone-launch-folders-note-old = В списке — папки, которым Claude Code уже доверяет. Чтобы использовать другую папку, один раз запустите в ней claude в терминале и подтвердите доверие.
clone-launch-start = Запустить
clone-launch-starting = Запуск… (до 30 секунд)
clone-launch-started = Сеанс запущен.
clone-launch-open = Открыть сеанс

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Чтобы создавать папки и клонировать репозитории, обновите gasho-daemon на { $server } до 0.10.0 или новее.
clone-launch-new-folder = Новая папка
clone-launch-from-github = Клонировать с GitHub
clone-launch-new-folder-name = Имя папки, которая будет создана в выбранной
clone-launch-make = Создать
clone-launch-making = Создание…
clone-launch-made = Папка создана и выбрана
clone-launch-not-made = Не удалось создать папку.
clone-launch-repo = Репозиторий (owner/name или URL на GitHub)
clone-launch-repo-example = Например: owner/repo
clone-launch-clone-name = Имя папки (необязательно; если пусто — имя репозитория)
clone-launch-clone-name-empty = Введите имя папки, в которую клонировать.
clone-launch-clone-note = Выполняет { $command } через GitHub CLI на { $server }. В gh должен быть выполнен вход. Большие репозитории клонируются несколько минут.
clone-launch-clone = Клонировать
clone-launch-cloning = Клонирование…
clone-launch-cloned = Клонировано: { $repo }
clone-launch-pick-made = Выбрать эту папку

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code ещё не доверяет этой папке
clone-trust-note = Если отметить папку как доверенную, Claude Code сможет читать и изменять в ней файлы и выполнять команды. Настройки из папки тоже будут действовать (например, разрешения и хуки в .claude/settings.json). Доверяйте только тому, что создали сами, и репозиториям, которые хорошо знаете. Claude Code запомнит ваш выбор и больше не будет спрашивать.
clone-trust-warnings = Предупреждения от Claude Code
clone-trust-mcp = Даже если в .mcp.json папки есть серверы MCP, Gasho их не включит (сеанс запустится с отключёнными серверами).
clone-trust-start = Доверять и запустить

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Введите имя папки.
clone-folder-name-spaces = Имя папки не может начинаться или заканчиваться пробелом.
clone-folder-name-reserved = Это имя использовать нельзя.
clone-folder-name-slash = В имени папки нельзя использовать /.
clone-folder-name-control = В имени папки нельзя использовать переносы строк и управляющие символы.
clone-folder-name-dash = Имя не может начинаться с «-».
clone-folder-name-long = Слишком длинное имя папки.
clone-repo-empty = Укажите репозиторий, который нужно клонировать.
clone-repo-long = Слишком длинное имя или URL репозитория.
clone-repo-form = Укажите репозиторий как «owner/name» или его URL на GitHub.
clone-parent-empty = Укажите папку, в которую клонировать.
clone-parent-not-absolute = Введите абсолютный путь папки, в которую клонировать.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Что клонировать (owner/name или URL)
clone-search-place = Найдите папку или введите путь от /
clone-search-name = Имя папки
clone-step-repo = Репозиторий
clone-step-place = Расположение
clone-step-name = Имя
clone-step-clone = Клонирование
clone-status-cloning = Клонирование
clone-status-registering = Добавление в боковую панель
clone-status-done = Готово
clone-status-not-registered = Не удалось добавить

## Its list where no working server can clone

clone-no-server = Нет рабочего сервера, на который можно клонировать
clone-no-server-note = Нужен подключённый рабочий сервер с gasho-daemon 0.10.0 или новее.
clone-servers = Рабочие серверы
clone-server-old = gasho-daemon старее 0.10.0

## Its list of the repositories

clone-repos-mine = Ваши репозитории на GitHub
clone-repos-loading = Загрузка
clone-repos-matching = Подходящие репозитории
clone-repos-no-match = Подходящих репозиториев нет. Введите owner/name или URL, чтобы клонировать напрямую.
clone-repos-failed = Не удалось получить ваши репозитории
clone-repos-failed-hint = Введите owner/name или URL, чтобы клонировать напрямую.
clone-repo-typed = Клонировать то, что введено

## Its list of the folders to clone into

clone-place-typed = Введённый путь
clone-place-repos = { $count ->
    [one] { $count } добавленный репозиторий внутри
    [few] { $count } добавленных репозитория внутри
    [many] { $count } добавленных репозиториев внутри
   *[other] { $count } добавленных репозиториев внутри
}
clone-place-holder = { $count ->
    [one] { $count } доверенная папка внутри
    [few] { $count } доверенные папки внутри
    [many] { $count } доверенных папок внутри
   *[other] { $count } доверенных папок внутри
}
clone-place-trusted = Claude Code доверяет этой папке
clone-place-no-match = Подходящих папок нет. Введите путь, начиная с /, чтобы клонировать в эту папку.
clone-place-server-offline = Не в сети, клонировать сейчас нельзя
clone-place-server-old = Клонировать сейчас нельзя: gasho-daemon старее 0.10.0

## Its folder's name

clone-name-at = Куда клонировать
clone-name-does = Клонирует { $repo } на { $server }
clone-name-taken = Такая папка уже есть. Введите другое имя.
clone-name-server-offline = На { $server } сейчас нельзя клонировать: сервер не в сети. Выберите другое расположение.
clone-name-server-old = На { $server } сейчас нельзя клонировать: gasho-daemon старее 0.10.0. Выберите другое расположение.

## The clone as it goes, and how it ended

clone-stage-register = Добавление в боковую панель
clone-stage-wait = Большие репозитории могут клонироваться до 10 минут. До завершения это окно нельзя закрыть.
clone-done-start = Запустить здесь сеанс
clone-failed = Не удалось клонировать
clone-failed-unknown = Не удалось клонировать.
clone-failed-again = Выбрать другой репозиторий
clone-not-registered = Репозиторий клонирован, но не добавлен
clone-not-registered-unknown = Причина неизвестна.
clone-not-registered-again = Добавить ещё раз

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Неизвестно, клонирован ли репозиторий
clone-lost-cloning-hub = Во время клонирования прервалось соединение с сервером Gasho. Возможно, на рабочем сервере клонирование ещё идёт.
clone-lost-cloning-server = Во время клонирования рабочий сервер потерял соединение с сервером Gasho. Возможно, клонирование на нём ещё идёт.
clone-lost-cloning-hint = Эта папка появится, когда клонирование завершится. { $register }
clone-lost-cloning-server-hint = Эта папка появится, когда клонирование завершится. Дождитесь, пока рабочий сервер снова подключится. { $register }
clone-lost-registering = Репозиторий клонирован, но, возможно, не добавлен
clone-lost-registering-hub = Во время добавления прервалось соединение с сервером Gasho.
clone-lost-registering-server = Во время добавления рабочий сервер потерял соединение с сервером Gasho.
clone-lost-registering-hint = Нет в списке боковой панели? { $register }
clone-lost-registering-server-hint = Рабочий сервер снова подключён, а в списке боковой панели репозитория нет? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Папка создана: { $path }
clone-left-folder-not-made = Не удалось создать папку: { $why }
clone-left-cloned = Клонировано в { $path }
clone-left-not-cloned = Не удалось клонировать: { $why }
clone-left-needs-trust = Claude Code спрашивает, доверять ли папке. Запустите сеанс ещё раз и ответьте.

## The panel that adds a repository, beside the worktrees' title

clone-add = Добавить репозиторий
clone-add-search = Найдите или введите путь от /
clone-add-from-github = Клонировать с GitHub…
clone-add-offered = Репозитории для добавления
clone-add-typed = Введённый путь
clone-add-unreadable = Репозитории, которые не удаётся прочитать
clone-add-unregister = Убрать
clone-add-done = Добавлен
clone-add-start = Запустить сеанс
clone-add-registered = Уже добавлен
clone-add-failed = Не удалось добавить.
clone-add-refused = Добавление { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = Рабочих серверов нет.
clone-add-none-connected = Нет подключённых рабочих серверов.
clone-add-server-offline = { $server } не в сети. Репозитории можно будет добавить, когда сервер подключится.
clone-add-server-old = gasho-daemon на { $server } слишком старый и не может добавлять репозитории. Обновите gasho-daemon.
clone-add-offers-old = gasho-daemon на { $server } слишком старый и не может предлагать репозитории. Обновите gasho-daemon, чтобы видеть варианты.
clone-add-no-match =
    Подходящих репозиториев нет.
    Введите путь, начиная с /, чтобы добавить папку, которой нет в списке.
clone-add-none-trusted =
    В папках, которым доверяет Claude Code, нет репозиториев Git.
    Введите путь, начиная с /, чтобы добавить другую папку.
clone-add-all-registered =
    Все найденные репозитории уже добавлены.
    Введите путь, начиная с /, чтобы добавить другую папку.

## The sidebar's list while it is empty

clone-add-none-yet = Репозиториев пока нет.
clone-add-none-shown = Нет репозиториев для показа.
