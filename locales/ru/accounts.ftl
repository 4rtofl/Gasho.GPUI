# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Аккаунты
accounts-note = Аккаунты Claude Code, Codex, Antigravity и API-подключения на каждом рабочем сервере.
accounts-note-two-agents = Аккаунты Claude Code и Codex на каждом рабочем сервере.
accounts-no-machines = Рабочих серверов пока нет.
accounts-awaiting-machines = Ожидание списка рабочих серверов…
accounts-no-agents = Не удалось найти ни Claude Code, ни Codex.
accounts-agents-untold = Этот gasho-daemon не сообщает о состоянии агентов.
accounts-daemon-too-old = Этот gasho-daemon не поддерживает вход и смену аккаунта на этом экране. Обновите его, чтобы они стали доступны.
accounts-log-in-by-command = Чтобы войти, выполните эту команду на рабочем сервере.
accounts-none = Аккаунтов нет.
accounts-none-add = Аккаунтов нет. Нажмите +, чтобы добавить.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API-подключение
accounts-how-claude = Войти в браузере и вставить код
accounts-how-codex = Ввести код устройства в браузере
accounts-how-antigravity = Войти через Google и вставить код
accounts-how-api = Указать URL, модель и API-ключ

## An account

accounts-home = Имеющийся вход на этой машине
accounts-no-address = Адрес неизвестен
accounts-this-one = без имени
accounts-state-ready = Готов к работе
accounts-state-logged-out = Вход не выполнен
accounts-state-unchecked = Не удалось проверить состояние
accounts-state-unknown = Состояние неизвестно
accounts-no-limits = Лимитов использования нет: тариф не Claude.ai
accounts-reading-usage = Загрузка данных об использовании…

## The buttons of the list

accounts-add = Добавить аккаунт
accounts-log-in = Войти
accounts-log-out = Выйти
accounts-make-default = Сделать основным

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] Сейчас выполняется { $count } ход Codex. При смене аккаунта Codex перезапустится, и выполнение прервётся. Всё равно сменить?
    [few] Сейчас выполняются { $count } хода Codex. При смене аккаунта Codex перезапустится, и эти ходы остановятся. Всё равно сменить?
    [many] Сейчас выполняется { $count } ходов Codex. При смене аккаунта Codex перезапустится, и эти ходы остановятся. Всё равно сменить?
   *[other] Сейчас выполняется { $count } ходов Codex. При смене аккаунта Codex перезапустится, и эти ходы остановятся. Всё равно сменить?
}
accounts-ask-log-out = Выйти из аккаунта «{ $name }»?
accounts-ask-log-out-default = Выйти из аккаунта «{ $name }»? Это основной аккаунт. Вместо него основным снова станет имеющийся вход на этой машине.
accounts-ask-log-out-of = Выйти из аккаунта «{ $name }» ({ $provider })?
accounts-ask-log-out-in-use = Аккаунт «{ $name }» используется в сеансах из списка ниже. Если выйти, они не смогут продолжить работу с этим аккаунтом. Всё равно выйти?
accounts-ask-remove-api = Удалить API-подключение «{ $name }»? Его ключ тоже будет удалён с этой машины.
accounts-ask-remove-api-in-use = API-подключение «{ $name }» используется в сеансах из списка ниже. Если удалить его, они не смогут продолжить работу через него. Всё равно удалить?
accounts-switch-now = Остановить и сменить
accounts-log-out-now = Выйти
accounts-remove-now = Удалить

## What was done, under the accounts

accounts-logged-in = Вход выполнен.
accounts-logged-out = Выполнен выход из аккаунта «{ $name }».
accounts-removed = Удалено: { $name }.
accounts-added = Добавлено: { $name }.
accounts-cvp-on = CVP включена для аккаунта «{ $name }». В его сеансах Opus, Sonnet и Mythos рядом с названием модели отображается «CVP».
accounts-cvp-off = CVP отключена для аккаунта «{ $name }».
accounts-switched = Выбран аккаунт «{ $name }». Он будет использоваться в новых сеансах.
accounts-switched-stopped = { $count ->
    [one] Выбран аккаунт «{ $name }». Остановлен { $count } ход Codex.
    [few] Выбран аккаунт «{ $name }». Остановлено { $count } хода Codex.
    [many] Выбран аккаунт «{ $name }». Остановлено { $count } ходов Codex.
   *[other] Выбран аккаунт «{ $name }». Остановлено { $count } ходов Codex.
}
accounts-default-set = Аккаунт «{ $name }» теперь основной для { $provider }. С ним будут запускаться новые сеансы.
accounts-default-set-stopped = { $count ->
    [one] Аккаунт «{ $name }» теперь основной для { $provider }. Остановлен { $count } ход Codex.
    [few] Аккаунт «{ $name }» теперь основной для { $provider }. Остановлено { $count } хода Codex.
    [many] Аккаунт «{ $name }» теперь основной для { $provider }. Остановлено { $count } ходов Codex.
   *[other] Аккаунт «{ $name }» теперь основной для { $provider }. Остановлено { $count } ходов Codex.
}
accounts-failed = Не получилось.

## A login under way

accounts-open-login-page = Открыть страницу
accounts-copy-url = Копировать URL
accounts-login-page = 1. Откройте страницу входа и войдите в аккаунт.
accounts-login-enter-code = 2. Введите на странице этот код.
accounts-login-paste-code = 2. Вставьте код, который появится на странице после входа.
accounts-code = Код
accounts-send-code = Отправить
accounts-login-waiting = Ожидание завершения входа…
accounts-cancel-login = Отменить

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Добавить аккаунт { $provider }
accounts-add-api-title = Добавить API-подключение
accounts-add-saved-on = Будет сохранено на { $machine }
accounts-add-done = Добавлено: { $detail }
accounts-step-page = Откройте страницу входа и войдите в аккаунт
accounts-step-google = Войдите в аккаунт Google
accounts-step-enter-code = Введите на странице этот код
accounts-step-paste-code = Вставьте код, который появится на странице после входа
accounts-step-paste-code-google = Вставьте код авторизации со страницы
accounts-step-wait = Дождитесь завершения входа
accounts-login-starting = Подготовка входа…
accounts-login-again = Начать заново
accounts-login-not-started = Не удалось начать вход.
accounts-code-refused = Код не подошёл.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL API, совместимого с Anthropic
accounts-api-model = Название модели
accounts-api-context = Контекст (необяз.)
accounts-api-key = API-ключ
accounts-api-key-note = Хранится только на этом рабочем сервере. На сервере Gasho не сохраняется.
accounts-api-key-show = Показать ключ
accounts-api-key-hide = Скрыть ключ
accounts-api-name-wrong = Имя должно содержать от 1 до { $max } символов, без управляющих символов.
accounts-api-model-wrong = Название модели должно содержать от 1 до { $max } символов, без управляющих символов.
accounts-api-context-wrong = Контекст должен быть от 1 до { $max } токенов.
accounts-api-key-wrong = API-ключ должен быть одной строкой длиной от 1 до { $max } байт, без пробелов и управляющих символов.
accounts-api-url-wrong = Неверный URL.
accounts-api-url-scheme = URL должен начинаться с https:// или http://.
accounts-api-url-login = URL не может содержать имя пользователя или пароль.
accounts-api-url-far = URL с http подходит только для этой машины, частных адресов и адресов Tailscale. Для остальных используйте https.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Сменить аккаунт
accounts-switch-about = Сеанс будет приостановлен, и та же беседа возобновится с выбранным аккаунтом. Кэш промптов сбросится, поэтому следующий ответ займёт больше времени и израсходует больше лимита.
accounts-switch-about-paused = Этот сеанс приостановлен. После возобновления он будет работать с выбранным аккаунтом.
accounts-switch-current = Текущий аккаунт: { $name }
accounts-switch-run = Сменить
accounts-switch-running = Смена аккаунта…
accounts-switch-failed = Не удалось сменить аккаунт.
accounts-switch-not-claude = Сменить аккаунт можно только в сеансах Claude Code.
accounts-switch-api-stays = Беседу через API-подключение нельзя перевести на другой аккаунт (чтобы её содержимое не попало в другой сервис).
accounts-switch-in-turn = Во время хода сменить аккаунт нельзя. Сделайте это, когда сеанс будет готов к вводу.
accounts-switch-input-waits = Один из промптов ждёт отправки. Смените аккаунт, когда он будет отправлен и сеанс будет готов к вводу.
accounts-switch-background = В фоне выполняется работа. Смените аккаунт, когда она завершится или вы её остановите.
accounts-switch-no-target = Других аккаунтов нет. Войдите в нужный на экране «Аккаунты».
