# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = Начать
setup-method = Способ настройки
setup-method-note = Настройку серверов можно запустить в любое время.
setup-quick = Быстрая настройка
setup-quick-note-mac = Настраивает Gasho на этом Mac.
setup-quick-note-pc = Настраивает Gasho на этом ПК.
setup-servers = Настройка серверов
setup-servers-note = Подключается к серверам по SSH и настраивает на них Gasho.
setup-have-server = Уже есть сервер Gasho?
setup-daemon-stopped = Daemon не запущен
setup-daemon-not-ready = Не удалось подготовить Daemon.
setup-back = Назад к настройке серверов

## The machines

setup-step-machines = Машины
setup-step-software = Другие программы
setup-machines-title = Машины, на которых будут работать агенты
setup-machines-note = Добавьте по SSH машины, на которых будут работать агенты.
setup-machines-none = Не найдено машин, к которым вы уже подключались.
setup-machine-add = Добавить машину
setup-os-unknown = Неизвестная ОС
setup-connecting = Подключение…
setup-ssh-unreachable = Не удаётся подключиться к { $host }. Проверьте адрес и то, что там запущен сервер SSH.
setup-next = Далее

## Adding a machine

setup-add-title = Добавить машину
setup-add-name = Отображаемое имя
setup-add-host = Имя хоста
setup-add-more = Дополнительные настройки
setup-add-port = Порт (необязательно)
setup-add = Добавить
setup-add-required = Введите отображаемое имя и имя хоста.
setup-port-invalid = Введите порт числом от 1 до 65535.
setup-add-already = Эта машина уже добавлена: { $host }

## Editing how a machine is connected to

setup-edit = Изменить подключение
setup-edit-user = Имя пользователя
setup-edit-address = Адрес машины
setup-edit-port = Порт
setup-edit-rejoins = После сохранения подключение будет выполнено заново с новыми данными.
setup-edit-required = Введите имя пользователя и адрес машины.
setup-edit-listed = Эта машина уже есть в списке: { $host }

## Connecting to a machine

setup-connect-title = Подключиться к машине
setup-ssh-going = Подключение по SSH…
setup-trust = Вы подключаетесь к этой машине впервые. Проверьте отпечаток ключа. Продолжить подключение?
setup-trust-yes = Да
setup-trust-no = Нет
setup-checking = Проверка…
setup-print-write = Ввести отпечаток ключа
setup-print-label = Отпечаток ключа, полученный на машине
setup-print-match = Сверить и подключиться
setup-print-required = Введите отпечаток ключа.
setup-print-differs = Отпечатки ключа не совпадают.
setup-password = Пароль
setup-connect = Подключиться
setup-password-required = Введите пароль.
setup-password-wrong = Неверный пароль. Введите его ещё раз.
setup-refused = Не удалось подключиться по ключу SSH, а вход по паролю не разрешён.
setup-refused-mac = Зарегистрируйте на машине открытый ключ этого Mac и подключитесь снова.
setup-refused-pc = Зарегистрируйте на машине открытый ключ этого ПК и подключитесь снова.

## What is to be installed, before it is

setup-confirm-title = Подтверждение установки
setup-confirm-daemon = Машины, на которые будет установлен Daemon
setup-confirm-daemon-note = Daemon — это приложение, которое постоянно работает в фоне и через которое Gasho управляет агентами.
setup-confirm-windows = На машины с Windows установить Daemon по SSH нельзя.
setup-relay = Сервер-ретранслятор
setup-relay-note = Для Gasho нужен сервер-ретранслятор, к которому подключается каждый Daemon.
setup-relay-windows = На машину с Windows сервер-ретранслятор нужно установить самостоятельно. Откройте этот файл на выбранной машине. Чтобы к ней могли подключаться другие машины, разрешите на ней TCP-порт 7742 в брандмауэре Windows.
setup-relay-windows-off = Сервер-ретранслятор не запущен на { $machine }. Откройте скачанный файл на этой машине и повторите попытку.
setup-relay-best = Рекомендуется
setup-relay-find = Найти машину
setup-relay-none = Машины не найдены.
setup-install = Установить
setup-terminal-run = Выполните эту команду в терминале на { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Установить другие программы
setup-software-none = Нужна хотя бы одна из этих программ: Claude Code, Codex, Antigravity, Qwen Code.
setup-install-all = Установить на все
setup-login = Войти
setup-git-set = Настроить
setup-choose-machine = Выбрать машину для { $product }
setup-do-install = Установить на { $machine }
setup-do-login = Войти на { $machine }
setup-do-git = Настроить на { $machine }
setup-waiting = В ожидании
setup-installing = Установка…
setup-failed = Сбой
setup-logged-in = Вход выполнен
setup-git-done = Настроено
setup-optional = Необязательно
setup-left = { $count ->
    [one] Осталась { $count } машина
    [few] Осталось { $count } машины
    [many] Осталось { $count } машин
   *[other] Осталось { $count } машин
}
setup-installing-on = Установка на: { $machines }
setup-core-installing = Установка сервера-ретранслятора и Daemon…
setup-not-installed = Не удалось установить на { $machine }: { $product }
setup-relay-unreachable = Не удаётся подключиться к { $host }. Проверьте адрес и то, что сервер-ретранслятор запущен.
setup-relay-shut-out = Сервер-ретранслятор на { $host } не принимает подключения из Tailscale. Добавьте GASHO_ALLOW_NETS=lan,tailscale в ~/.config/gasho/hub.env на той машине и перезапустите gasho-hub.
setup-relay-another = { $server } — не выбранный сервер-ретранслятор. Проверьте адрес.
setup-daemon-left = Не удалось отменить регистрацию Daemon на { $machine }. Остановите Daemon там в терминале.
setup-open = Открыть Gasho
setup-quick-title-mac = Gasho на этом Mac
setup-quick-title-pc = Gasho на этом ПК
setup-quick-installing-mac = Установка на этот Mac…
setup-quick-installing-pc = Установка на этот ПК…
setup-quick-agent = Установить агента
setup-quick-failed = { $count ->
    [one] Не удалось установить { $count } компонент
    [few] Не удалось установить { $count } компонента
    [many] Не удалось установить { $count } компонентов
   *[other] Не удалось установить { $count } компонента
}

## The terms agreed to before a product is installed

setup-terms-title = Установить { $product }
setup-terms-note = Устанавливая, вы соглашаетесь с этими условиями.
setup-terms-on = Будет установлено на: { $machines }
setup-terms-use = Условия использования
setup-terms-commercial = Коммерческие условия
setup-terms-consumer = Условия для потребителей
setup-terms-open = Открыть: { $terms } ({ $maker })
setup-agree = Принять и установить

## Logging in, and Git

setup-login-title = Войти в { $product } на { $machine }
setup-quick-login = Войти в { $product }
setup-login-next = Далее — вход на: { $machines }
setup-git-title = Настроить Git
setup-git-note = Это имя и адрес эл. почты записываются в коммиты.
setup-git-on = Машины: { $machines }
setup-git-name = Имя
setup-git-email = Адрес эл. почты
setup-git-required = Введите имя и адрес эл. почты.
setup-git-email-invalid = Проверьте формат адреса эл. почты.

## The server the person has already

setup-hub-title = Подключиться к серверу-ретранслятору
setup-hub-address = Адрес сервера-ретранслятора
setup-hub-required = Введите адрес сервера-ретранслятора.
setup-hub-invalid = Проверьте формат адреса.
