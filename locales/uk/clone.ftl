# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Запустити новий сеанс
clone-launch-note = Запускає сеанс на робочому сервері. Писати в нього можна з Gasho.
clone-launch-note-claude = Запускає { $command } на робочому сервері. Писати в сеанс можна з Gasho, а керувати ним — також з офіційного застосунку.
clone-launch-no-server = Жоден робочий сервер не може запустити сеанс. Потрібен підключений робочий сервер, на якому можна відкривати термінали для сеансів (див. рядок про термінали в gasho-daemon doctor).
clone-launch-server = Робочий сервер
clone-launch-name = Назва (опційно)
clone-launch-name-claude = Назва (опційно, для офіційного застосунку)
clone-launch-name-by-codex = Якщо порожньо, назве Codex
clone-launch-name-by-message = Типово: перше повідомлення
clone-launch-name-example = Наприклад: дослідження Bobert
clone-launch-agent = Агент
clone-launch-account-default = { $name } (типовий)
clone-launch-other-folder = Указати іншу папку…
clone-launch-folder-example = /home/rg/repos/… (абсолютний шлях)
clone-launch-folders-note = У списку — папки, яким довіряє Claude Code, і їхні батьківські папки. Якщо Claude Code ще не довіряє папці, перед запуском сеансу в ній вас запитають, чи довіряти їй.
clone-launch-folders-note-old = У списку — папки, яким Claude Code уже довіряє. Щоб скористатися іншою папкою, один раз запустіть у ній claude в терміналі й підтвердьте довіру.
clone-launch-start = Запустити
clone-launch-starting = Запуск… (до 30 секунд)
clone-launch-started = Сеанс запущено.
clone-launch-open = Відкрити сеанс

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Щоб створювати папки й клонувати репозиторії, оновіть gasho-daemon на { $server } до 0.10.0 або новішої версії.
clone-launch-new-folder = Нова папка
clone-launch-from-github = Клонувати з GitHub
clone-launch-new-folder-name = Назва папки, яку буде створено у вибраній
clone-launch-make = Створити
clone-launch-making = Створення…
clone-launch-made = Папку створено й вибрано
clone-launch-not-made = Не вдалося створити папку.
clone-launch-repo = Репозиторій (owner/name або URL на GitHub)
clone-launch-repo-example = Наприклад: owner/repo
clone-launch-clone-name = Назва папки (опційно; якщо порожньо — назва репозиторію)
clone-launch-clone-name-empty = Введіть назву папки, у яку клонувати.
clone-launch-clone-note = Виконує { $command } через GitHub CLI на { $server }. У gh має бути виконано вхід. Великі репозиторії клонуються кілька хвилин.
clone-launch-clone = Клонувати
clone-launch-cloning = Клонування…
clone-launch-cloned = Клоновано: { $repo }
clone-launch-pick-made = Вибрати цю папку

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code ще не довіряє цій папці
clone-trust-note = Якщо довіритися їй, Claude Code зможе читати й записувати файли в цій папці та виконувати команди. Діятимуть і налаштування з папки (як-от дозволи та hooks у .claude/settings.json). Довіряйте лише тому, що створили самі, і репозиторіям, які добре знаєте. Claude Code запам’ятає ваш вибір і більше не питатиме.
clone-trust-warnings = Застереження від Claude Code
clone-trust-mcp = Якщо у файлі .mcp.json цієї папки є сервери MCP, Gasho їх не вмикає (у запущеному сеансі вони вимкнені).
clone-trust-start = Довіритися й запустити

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Введіть назву папки.
clone-folder-name-spaces = Назва папки не може починатися чи закінчуватися пробілом.
clone-folder-name-reserved = Цю назву не можна використати.
clone-folder-name-slash = У назві папки не можна використовувати /.
clone-folder-name-control = У назві папки не можна використовувати розриви рядка чи символи керування.
clone-folder-name-dash = Назва не може починатися з «-».
clone-folder-name-long = Назва папки задовга.
clone-repo-empty = Укажіть репозиторій для клонування.
clone-repo-long = Надто довга назва чи URL репозиторію.
clone-repo-form = Укажіть репозиторій як «owner/name» або його URL на GitHub.
clone-parent-empty = Укажіть папку, куди клонувати.
clone-parent-not-absolute = Введіть абсолютний шлях до папки, куди клонувати.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Репозиторій для клонування (owner/name або URL)
clone-search-place = Знайдіть папку або введіть шлях від /
clone-search-name = Назва папки
clone-step-repo = Репозиторій
clone-step-place = Розташування
clone-step-name = Назва
clone-step-clone = Клонування
clone-status-cloning = Клонування
clone-status-registering = Додавання на бічну панель
clone-status-done = Готово
clone-status-not-registered = Не вдалося додати

## Its list where no working server can clone

clone-no-server = Жоден робочий сервер не може клонувати
clone-no-server-note = Потрібен підключений робочий сервер із gasho-daemon 0.10.0 або новішим.
clone-servers = Робочі сервери
clone-server-old = gasho-daemon старіший за 0.10.0

## Its list of the repositories

clone-repos-mine = Ваші репозиторії на GitHub
clone-repos-loading = Завантаження
clone-repos-matching = Знайдені репозиторії
clone-repos-no-match = Репозиторіїв не знайдено. Введіть owner/name або URL, щоб клонувати саме його.
clone-repos-failed = Не вдалося отримати ваші репозиторії
clone-repos-failed-hint = Введіть owner/name або URL, щоб клонувати саме його.
clone-repo-typed = Клонує саме те, що введено

## Its list of the folders to clone into

clone-place-typed = Введена папка
clone-place-repos = { $count ->
    [one] Містить { $count } доданий репозиторій
    [few] Містить { $count } додані репозиторії
    [many] Містить { $count } доданих репозиторіїв
   *[other] Містить { $count } доданих репозиторіїв
}
clone-place-holder = { $count ->
    [one] Містить { $count } папку, якій довіряє Claude Code
    [few] Містить { $count } папки, яким довіряє Claude Code
    [many] Містить { $count } папок, яким довіряє Claude Code
   *[other] Містить { $count } папок, яким довіряє Claude Code
}
clone-place-trusted = Claude Code довіряє цій папці
clone-place-no-match = Папок не знайдено. Введіть шлях, що починається з /, щоб клонувати в цю папку.
clone-place-server-offline = Офлайн, зараз клонувати не можна
clone-place-server-old = Зараз клонувати не можна: gasho-daemon старіший за 0.10.0

## Its folder's name

clone-name-at = Куди клонувати
clone-name-does = Клонує { $repo } на { $server }
clone-name-taken = Така папка вже є. Виберіть іншу назву.
clone-name-server-offline = Зараз не можна клонувати на { $server }, бо він офлайн. Виберіть інше розташування.
clone-name-server-old = Зараз не можна клонувати на { $server }, бо gasho-daemon там старіший за 0.10.0. Виберіть інше розташування.

## The clone as it goes, and how it ended

clone-stage-register = Додати на бічну панель
clone-stage-wait = Великі репозиторії можуть клонуватися до 10 хвилин. Доки клонування не завершиться, закрити це вікно не можна.
clone-done-start = Запустити сеанс тут
clone-failed = Не вдалося клонувати
clone-failed-unknown = Не вдалося клонувати.
clone-failed-again = Вибрати інший репозиторій
clone-not-registered = Клоновано, але додати не вдалося
clone-not-registered-unknown = Причина невідома.
clone-not-registered-again = Спробувати додати ще раз

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Невідомо, чи вдалося клонувати
clone-lost-cloning-hub = З’єднання із сервером Gasho втрачено під час клонування. На робочому сервері клонування, можливо, ще триває.
clone-lost-cloning-server = Робочий сервер втратив з’єднання із сервером Gasho під час клонування. Там клонування, можливо, ще триває.
clone-lost-cloning-hint = Ця папка з’явиться, коли клонування завершиться. { $register }
clone-lost-cloning-server-hint = Ця папка з’явиться, коли клонування завершиться. Дочекайтеся, доки робочий сервер знову підключиться. { $register }
clone-lost-registering = Клоновано, але невідомо, чи додано
clone-lost-registering-hub = З’єднання із сервером Gasho втрачено під час додавання.
clone-lost-registering-server = Робочий сервер втратив з’єднання із сервером Gasho під час додавання.
clone-lost-registering-hint = Немає в списку на бічній панелі? { $register }
clone-lost-registering-server-hint = Немає в списку на бічній панелі й після того, як робочий сервер знову підключився? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Папку створено: { $path }
clone-left-folder-not-made = Не вдалося створити папку: { $why }
clone-left-cloned = Клоновано у { $path }
clone-left-not-cloned = Не вдалося клонувати: { $why }
clone-left-needs-trust = Claude Code запитує, чи довіряти папці. Запустіть сеанс ще раз і дайте відповідь.

## The panel that adds a repository, beside the worktrees' title

clone-add = Додати репозиторій
clone-add-search = Знайдіть або введіть шлях, що починається з /
clone-add-from-github = Клонувати з GitHub…
clone-add-offered = Репозиторії, які можна додати
clone-add-typed = Введена папка
clone-add-unreadable = Репозиторії, які не вдається прочитати
clone-add-unregister = Вилучити
clone-add-done = Додано
clone-add-start = Запустити сеанс
clone-add-registered = Уже додано
clone-add-failed = Не вдалося додати.
clone-add-refused = Додавання { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = Робочих серверів немає.
clone-add-none-connected = Жоден робочий сервер не підключено.
clone-add-server-offline = { $server } офлайн. Коли він підключиться, можна буде додати репозиторії.
clone-add-server-old = gasho-daemon на { $server } застарів і не може додавати репозиторії. Оновіть gasho-daemon.
clone-add-offers-old = gasho-daemon на { $server } застарів і не може пропонувати репозиторії. Оновіть gasho-daemon, щоб бачити пропозиції.
clone-add-no-match =
    Репозиторіїв не знайдено.
    Введіть шлях, що починається з /, щоб додати папку, якої немає в списку.
clone-add-none-trusted =
    У папках, яким довіряє Claude Code, немає репозиторіїв Git.
    Введіть шлях, що починається з /, щоб додати іншу папку.
clone-add-all-registered =
    Усі знайдені репозиторії вже додано.
    Введіть шлях, що починається з /, щоб додати іншу папку.

## The sidebar's list while it is empty

clone-add-none-yet = Репозиторіїв ще немає.
clone-add-none-shown = Немає репозиторіїв для показу.
