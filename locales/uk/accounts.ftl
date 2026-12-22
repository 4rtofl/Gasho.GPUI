# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Акаунти
accounts-note = Акаунти на кожному робочому сервері: Claude Code, Codex, Antigravity та підключення API.
accounts-note-two-agents = Акаунти Claude Code і Codex на кожному робочому сервері.
accounts-no-machines = Робочих серверів ще немає.
accounts-awaiting-machines = Очікування списку робочих серверів…
accounts-no-agents = Не знайдено ні Claude Code, ні Codex.
accounts-agents-untold = Цей gasho-daemon не повідомляє про стан своїх агентів.
accounts-daemon-too-old = Цей gasho-daemon не підтримує вхід і перемикання акаунтів на цьому екрані. Оновіть його, щоб користуватися цими функціями.
accounts-log-in-by-command = Щоб увійти, виконайте цю команду на робочому сервері.
accounts-none = Акаунтів немає.
accounts-none-add = Акаунтів немає. Щоб додати, натисніть +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = Підключення API
accounts-how-claude = Увійти через браузер і вставити код
accounts-how-codex = Ввести код пристрою в браузері
accounts-how-antigravity = Увійти через Google і вставити код
accounts-how-api = Зареєструвати URL, модель і ключ API

## An account

accounts-home = Наявний вхід на цій машині
accounts-no-address = Акаунт із невідомою адресою
accounts-this-one = цей акаунт
accounts-state-ready = Готово до використання
accounts-state-logged-out = Вхід не виконано
accounts-state-unchecked = Не вдалося перевірити стан
accounts-state-unknown = Стан невідомий
accounts-no-limits = Це не план Claude.ai, тож лімітів немає
accounts-reading-usage = Завантаження даних про використання…

## The buttons of the list

accounts-add = Додати акаунт
accounts-log-in = Увійти
accounts-log-out = Вийти
accounts-make-default = Зробити типовим

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] Зараз виконується { $count } хід Codex. Перемикання перезапустить Codex і перерве цю роботу. Усе одно перемкнути?
    [few] Зараз виконуються { $count } ходи Codex. Перемикання перезапустить Codex і перерве цю роботу. Усе одно перемкнути?
    [many] Зараз виконується { $count } ходів Codex. Перемикання перезапустить Codex і перерве цю роботу. Усе одно перемкнути?
   *[other] Зараз виконується { $count } ходів Codex. Перемикання перезапустить Codex і перерве цю роботу. Усе одно перемкнути?
}
accounts-ask-log-out = Вийти з акаунта «{ $name }»?
accounts-ask-log-out-default = Вийти з акаунта «{ $name }»? Він типовий, тож типовим знову стане наявний вхід на цій машині.
accounts-ask-log-out-of = Вийти з акаунта «{ $name }» ({ $provider })?
accounts-ask-log-out-in-use = Сеанси нижче використовують акаунт «{ $name }». Якщо вийти, вони не зможуть продовжити роботу з ним. Усе одно вийти?
accounts-ask-remove-api = Вилучити підключення API «{ $name }»? Його ключ теж буде видалено з цієї машини.
accounts-ask-remove-api-in-use = Сеанси нижче використовують підключення API «{ $name }». Якщо його вилучити, вони не зможуть продовжити роботу з ним. Усе одно вилучити?
accounts-switch-now = Зупинити й перемкнути
accounts-log-out-now = Вийти
accounts-remove-now = Вилучити

## What was done, under the accounts

accounts-logged-in = Вхід виконано.
accounts-logged-out = Виконано вихід з акаунта «{ $name }».
accounts-removed = Вилучено: { $name }.
accounts-added = Додано: { $name }.
accounts-cvp-on = CVP увімкнено для акаунта «{ $name }». У його сеансах Opus, Sonnet і Mythos біля назви моделі показується «CVP».
accounts-cvp-off = CVP вимкнено для акаунта «{ $name }».
accounts-switched = Вибрано акаунт «{ $name }». Його використовуватимуть нові сеанси.
accounts-switched-stopped = { $count ->
    [one] Вибрано акаунт «{ $name }». Зупинено { $count } хід Codex.
    [few] Вибрано акаунт «{ $name }». Зупинено { $count } ходи Codex.
    [many] Вибрано акаунт «{ $name }». Зупинено { $count } ходів Codex.
   *[other] Вибрано акаунт «{ $name }». Зупинено { $count } ходів Codex.
}
accounts-default-set = Акаунт «{ $name }» тепер типовий для { $provider }. Його використовуватимуть нові сеанси.
accounts-default-set-stopped = { $count ->
    [one] Акаунт «{ $name }» тепер типовий для { $provider }. Зупинено { $count } хід Codex.
    [few] Акаунт «{ $name }» тепер типовий для { $provider }. Зупинено { $count } ходи Codex.
    [many] Акаунт «{ $name }» тепер типовий для { $provider }. Зупинено { $count } ходів Codex.
   *[other] Акаунт «{ $name }» тепер типовий для { $provider }. Зупинено { $count } ходів Codex.
}
accounts-failed = Не вдалося виконати.

## A login under way

accounts-open-login-page = Відкрити сторінку входу
accounts-copy-url = Копіювати URL
accounts-login-page = 1. Відкрийте сторінку входу й увійдіть.
accounts-login-enter-code = 2. Введіть цей код на сторінці.
accounts-login-paste-code = 2. Вставте код, який сторінка покаже після входу.
accounts-code = Код
accounts-send-code = Надіслати
accounts-login-waiting = Очікування завершення входу…
accounts-cancel-login = Скасувати

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Додати акаунт { $provider }
accounts-add-api-title = Зареєструвати підключення API
accounts-add-saved-on = Буде збережено на { $machine }
accounts-add-done = Додано: { $detail }
accounts-step-page = Відкрийте сторінку входу й увійдіть
accounts-step-google = Увійдіть через свій акаунт Google
accounts-step-enter-code = Введіть цей код на сторінці
accounts-step-paste-code = Вставте код, який сторінка покаже після входу
accounts-step-paste-code-google = Вставте код авторизації, який покаже сторінка
accounts-step-wait = Дочекайтеся завершення входу
accounts-login-starting = Підготовка до входу…
accounts-login-again = Почати знову
accounts-login-not-started = Не вдалося почати вхід.
accounts-code-refused = Код не спрацював.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL API, сумісного з Anthropic
accounts-api-model = Назва моделі
accounts-api-context = Контекст (опційно)
accounts-api-key = Ключ API
accounts-api-key-note = Зберігається лише на цьому робочому сервері. Сервер Gasho його не зберігає.
accounts-api-key-show = Показати ключ
accounts-api-key-hide = Сховати ключ
accounts-api-name-wrong = Назва має містити від 1 до { $max } символів, без символів керування.
accounts-api-model-wrong = Назва моделі має містити від 1 до { $max } символів, без символів керування.
accounts-api-context-wrong = Контекст має становити від 1 до { $max } токенів.
accounts-api-key-wrong = Ключ API має бути одним рядком від 1 до { $max } байтів, без пробілів і символів керування.
accounts-api-url-wrong = Неправильний URL.
accounts-api-url-scheme = URL має починатися з https:// або http://.
accounts-api-url-login = URL не може містити ім’я користувача чи пароль.
accounts-api-url-far = URL з http працює лише для цієї машини, приватної адреси чи адреси Tailscale. Для всього іншого використовуйте https.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Перемкнути акаунт
accounts-switch-about = Призупиняє цей сеанс і відновлює ту саму розмову з вибраним акаунтом. Кеш промптів буде втрачено, тож наступна відповідь триватиме довше й витратить більше ліміту.
accounts-switch-about-paused = Цей сеанс призупинено. Після наступного відновлення він працюватиме з вибраним акаунтом.
accounts-switch-current = Поточний акаунт: { $name }
accounts-switch-run = Перемкнути
accounts-switch-running = Перемикання…
accounts-switch-failed = Не вдалося перемкнути акаунт.
accounts-switch-not-claude = Перемикати акаунт можна лише в сеансах Claude Code.
accounts-switch-api-stays = Розмову через підключення API не можна перемкнути на інший акаунт (щоб її вміст не потрапив до іншої служби).
accounts-switch-in-turn = Під час ходу перемкнути акаунт не можна. Зробіть це, коли сеанс буде готовий до промпту.
accounts-switch-input-waits = Промпт стоїть у черзі на надсилання. Перемкніть акаунт, коли промпт буде надіслано, а сеанс знову буде готовий до промпту.
accounts-switch-background = Триває фонова робота. Перемкніть акаунт, коли вона завершиться або ви її зупините.
accounts-switch-no-target = Немає акаунта, на який можна перемкнутися. Увійдіть на екрані «Акаунти».
