# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = Почати
setup-method = Спосіб налаштування
setup-method-note = Налаштування серверів можна запустити будь-коли.
setup-quick = Швидке налаштування
setup-quick-note-mac = Налаштовує Gasho на цьому Mac.
setup-quick-note-pc = Налаштовує Gasho на цьому ПК.
setup-servers = Налаштування серверів
setup-servers-note = Підключається до серверів через SSH і налаштовує на них Gasho.
setup-have-server = Уже маєте сервер Gasho?
setup-daemon-stopped = Daemon не запущено
setup-daemon-not-ready = Не вдалося підготувати Daemon.
setup-back = Назад до налаштування серверів

## The machines

setup-step-machines = Машини
setup-step-software = Інші програми
setup-machines-title = Машини, на яких працюватимуть агенти
setup-machines-note = Додайте через SSH машини, на яких працюватимуть агенти.
setup-machines-none = Не знайдено машин, до яких ви вже підключалися.
setup-machine-add = Додати машину
setup-os-unknown = Невідома ОС
setup-connecting = Підключення…
setup-ssh-unreachable = Не вдається підключитися до { $host }. Перевірте адресу та чи працює там сервер SSH.
setup-next = Далі

## Adding a machine

setup-add-title = Додати машину
setup-add-name = Показувана назва
setup-add-host = Ім’я хоста
setup-add-more = Додаткові налаштування
setup-add-port = Порт (опційно)
setup-add = Додати
setup-add-required = Введіть показувану назву та ім’я хоста.
setup-port-invalid = Введіть порт числом від 1 до 65535.
setup-add-already = Цю машину вже додано: { $host }

## Editing how a machine is connected to

setup-edit = Змінити підключення
setup-edit-user = Ім’я користувача
setup-edit-address = Адреса машини
setup-edit-port = Порт
setup-edit-rejoins = Після збереження підключення буде виконано знову з новими даними.
setup-edit-required = Введіть ім’я користувача та адресу машини.
setup-edit-listed = Ця машина вже є в списку: { $host }

## Connecting to a machine

setup-connect-title = Підключитися до машини
setup-ssh-going = Підключення через SSH…
setup-trust = Ви підключаєтеся до цієї машини вперше. Перевірте відбиток ключа. Продовжити підключення?
setup-trust-yes = Так
setup-trust-no = Ні
setup-checking = Перевірка…
setup-print-write = Ввести відбиток ключа
setup-print-label = Відбиток ключа, отриманий на машині
setup-print-match = Звірити й підключитися
setup-print-required = Введіть відбиток ключа.
setup-print-differs = Відбитки ключа не збігаються.
setup-password = Пароль
setup-connect = Підключитися
setup-password-required = Введіть пароль.
setup-password-wrong = Неправильний пароль. Введіть його ще раз.
setup-refused = Не вдалося підключитися за ключем SSH, а вхід за паролем не дозволено.
setup-refused-mac = Зареєструйте на машині відкритий ключ цього Mac і підключіться знову.
setup-refused-pc = Зареєструйте на машині відкритий ключ цього ПК і підключіться знову.

## What is to be installed, before it is

setup-confirm-title = Підтвердження встановлення
setup-confirm-daemon = Машини, на які буде встановлено Daemon
setup-confirm-daemon-note = Daemon — це застосунок, який постійно працює у фоні й через який Gasho керує агентами.
setup-confirm-windows = На машини з Windows встановити Daemon через SSH не можна.
setup-relay = Сервер-ретранслятор
setup-relay-note = Для Gasho потрібен сервер-ретранслятор, до якого підключається кожен Daemon.
setup-relay-windows = На машину з Windows сервер-ретранслятор потрібно встановити самостійно. Відкрийте цей файл на вибраній машині. Щоб до неї могли підключатися інші машини, дозвольте на ній TCP-порт 7742 у брандмауері Windows.
setup-relay-windows-off = Сервер-ретранслятор не запущено на { $machine }. Відкрийте завантажений файл на цій машині та спробуйте ще раз.
setup-relay-best = Рекомендовано
setup-relay-find = Знайти машину
setup-relay-none = Машин не знайдено.
setup-install = Встановити
setup-terminal-run = Виконайте цю команду в терміналі на { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Встановити інші програми
setup-software-none = Потрібна хоча б одна з цих програм: Claude Code, Codex, Antigravity, Qwen Code.
setup-install-all = Встановити на всі
setup-login = Увійти
setup-git-set = Налаштувати
setup-choose-machine = Вибрати машину для { $product }
setup-do-install = Встановити на { $machine }
setup-do-login = Увійти на { $machine }
setup-do-git = Налаштувати на { $machine }
setup-waiting = В очікуванні
setup-installing = Встановлення…
setup-failed = Збій
setup-logged-in = Вхід виконано
setup-git-done = Налаштовано
setup-optional = Опційно
setup-left = { $count ->
    [one] Залишилася { $count } машина
    [few] Залишилося { $count } машини
    [many] Залишилося { $count } машин
   *[other] Залишилося { $count } машин
}
setup-installing-on = Встановлення на: { $machines }
setup-core-installing = Встановлення сервера-ретранслятора та Daemon…
setup-not-installed = Не вдалося встановити на { $machine }: { $product }
setup-relay-unreachable = Не вдається підключитися до { $host }. Перевірте адресу та чи працює сервер-ретранслятор.
setup-relay-shut-out = Сервер-ретранслятор на { $host } не приймає підключення з Tailscale. Додайте GASHO_ALLOW_NETS=lan,tailscale до ~/.config/gasho/hub.env на тій машині та перезапустіть gasho-hub.
setup-relay-another = { $server } — не вибраний сервер-ретранслятор. Перевірте адресу.
setup-daemon-left = Не вдалося скасувати реєстрацію Daemon на { $machine }. Зупиніть Daemon там у терміналі.
setup-open = Відкрити Gasho
setup-quick-title-mac = Gasho на цьому Mac
setup-quick-title-pc = Gasho на цьому ПК
setup-quick-installing-mac = Встановлення на цей Mac…
setup-quick-installing-pc = Встановлення на цей ПК…
setup-quick-agent = Встановити агента
setup-quick-failed = { $count ->
    [one] Не вдалося встановити { $count } компонент
    [few] Не вдалося встановити { $count } компоненти
    [many] Не вдалося встановити { $count } компонентів
   *[other] Не вдалося встановити { $count } компонента
}

## The terms agreed to before a product is installed

setup-terms-title = Встановити { $product }
setup-terms-note = Встановлюючи, ви погоджуєтеся з цими умовами.
setup-terms-on = Буде встановлено на: { $machines }
setup-terms-use = Умови використання
setup-terms-commercial = Комерційні умови
setup-terms-consumer = Умови для споживачів
setup-terms-open = Відкрити: { $terms } ({ $maker })
setup-agree = Погодитися й встановити

## Logging in, and Git

setup-login-title = Увійти в { $product } на { $machine }
setup-quick-login = Увійти в { $product }
setup-login-next = Далі — вхід на: { $machines }
setup-git-title = Налаштувати Git
setup-git-note = Це ім’я та адреса ел. пошти записуються в коміти.
setup-git-on = Машини: { $machines }
setup-git-name = Ім’я
setup-git-email = Адреса ел. пошти
setup-git-required = Введіть ім’я та адресу ел. пошти.
setup-git-email-invalid = Перевірте формат адреси ел. пошти.

## The server the person has already

setup-hub-title = Підключитися до сервера-ретранслятора
setup-hub-address = Адреса сервера-ретранслятора
setup-hub-required = Введіть адресу сервера-ретранслятора.
setup-hub-invalid = Перевірте формат адреси.
