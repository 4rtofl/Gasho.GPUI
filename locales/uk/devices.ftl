# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Пристрої
devices-machines = Робочі сервери
devices-browsers = Браузери
devices-add-machine = Зареєструвати робочий сервер
devices-add-browser = Зареєструвати браузер
devices-shown-once-connected = З’явиться після підключення до сервера Gasho.
devices-no-machines = Робочих серверів ще немає
devices-no-senju = Senju ще немає

## The sentence at the top, and what it offers

devices-see-changes = Переглянути зміни
devices-update-all = Оновити все ({ $count })
devices-updating-all = Оновлення ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Оновлення до { $version }
devices-lost-machine = Немає зв’язку з { $name }
devices-lost-machine-latin = Немає зв’язку з { $name }
devices-lost-machine-since = Перезапуск був понад 2 хвилини тому
devices-lost-hub = Немає зв’язку із сервером Gasho
devices-lost-hub-since = Перезапуск був понад 2 хвилини тому
devices-offline = Немає з’єднання із сервером Gasho
devices-offline-note = Поточний стан з’явиться, коли з’єднання відновиться
devices-some-not-updated = Дещо не вдалося оновити
devices-some-not-updated-to = Дещо не вдалося оновити до { $version }
devices-still-previous = Ще на попередній версії: { $count }
devices-not-logged-in = Не виконано вхід у { $agent }
devices-not-logged-in-note = На { $machine } не можна користуватися { $agent }
devices-db-failing = Сервер Gasho не може записувати у свою базу даних
devices-db-failing-note = Тим часом події, сповіщення та дії не записуються
devices-checking = Перевірка наявності нових версій
devices-update-out = Доступно { $version }
devices-can-update = Можна оновити: { $names }
devices-update-by-command = Оновіть командою на самій машині: { $names }
devices-machine-count = { $count ->
    [one] { $count } робочий сервер
    [few] { $count } робочі сервери
    [many] { $count } робочих серверів
   *[other] { $count } робочих серверів
}
devices-updated-to = Оновлено до { $version }
devices-does-not-check = Цей сервер Gasho не перевіряє наявність нових версій
devices-check-failed = Не вдалося перевірити наявність нових версій
devices-latest-unknown = Найновіші версії ще невідомі
devices-all-latest = Усі версії найновіші
devices-checked = Перевірено { $ago }
devices-check-now = Перевірити зараз

## The steps of an update

devices-step-install = Встановлення нової версії
devices-step-check = Перевірка, чи запускається нова версія
devices-step-wait = Очікування, доки буде надіслано промпти з черги
devices-step-restart = Перемикання й перезапуск
devices-step-trial = Перевірка нової версії в роботі
devices-step-unknown = Виконується
devices-hub-step-check = Перевірка, чи нова версія запускається й відкриває базу даних
devices-hub-step-drain = Очікування завершення поточних команд
devices-hub-step-restart = Перемикання й перезапуск
devices-hub-step-trial = Перевірка нової версії в роботі (приблизно 1 хвилина; якщо вона не запуститься, автоматично повернеться попередня)
devices-trial = Перевірка нової версії в роботі (якщо вона не запуститься, автоматично повернеться попередня)
devices-trial-for = Перевірка нової версії в роботі (приблизно { $length }; якщо вона не запуститься, автоматично повернеться попередня)
devices-minutes = { $count } хв
devices-seconds = { $count } с

## The cards

devices-hub-version-unknown = gasho-hub · версія невідома
devices-version-unknown = версія невідома
devices-not-connected-yet = Ще не підключено
devices-this-device = Цей пристрій
devices-last-seen = Останнє підключення
devices-queued = У черзі

## What a card says when something is to be done about it

devices-lost-machine-note = Після перезапуску минуло понад 2 хвилини, а зв’язку досі немає. Перегляньте журнал робочого сервера.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Після перезапуску минуло понад 2 хвилини, а зв’язку досі немає. Перегляньте журнал на машині сервера Gasho.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Цю версію не можна оновити з Gasho. Оновіть її один раз цією командою, і далі це можна буде робити з Gasho.
devices-machine-install-to = Цю версію не можна оновити до { $version } з Gasho. Оновіть її один раз цією командою, і далі це можна буде робити з Gasho.
devices-hub-install = Цю версію не можна оновити з Gasho. Виконайте цю команду один раз, і далі оновлювати можна буде з Gasho.
devices-cannot-update = Оновити з Gasho не можна.
devices-update-failed = Не вдалося оновити до { $version } ({ $ago }). Нічого не змінено.
devices-rolled-back = Версія { $from } не запустилася, тож автоматично повернуто { $to } ({ $ago }).
devices-db-failed = Запис у базу даних (hub.db) не працює вже { $elapsed } (остання помилка: { $ago }). Екрани оновлюються й працюють, але події, сповіщення та дії тим часом не записуються. На машині сервера Gasho перевірте вільне місце на диску й те, чи доступна hub.db для запису.
devices-codex-old = Старіша за { $version } — версію, перевірену з Gasho
devices-agy-missing = agy не знайдено (додайте його до PATH або вкажіть шлях у GASHO_AGY_BIN)
devices-agy-needs-hub = Щоб користуватися ним, оновіть сервер Gasho до { $version } або новішої версії

## The menu of a card

devices-menu-update = Оновити до { $version }
devices-menu-revert = Повернути до { $version }
devices-unregister = Скасувати реєстрацію

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Оновити gasho-daemon на «{ $name }» до { $version }?
devices-revert-machine-title = Повернути gasho-daemon на «{ $name }» до { $version }?
devices-update-hub-title = Оновити сервер Gasho до { $version }?
devices-revert-hub-title = Повернути сервер Gasho до { $version }?
devices-update-all-title = { $count ->
    [one] Оновити { $count } сервер?
    [few] Оновити { $count } сервери?
    [many] Оновити { $count } серверів?
   *[other] Оновити { $count } серверів?
}
devices-update-all-title-to = { $count ->
    [one] Оновити { $count } сервер до { $version }?
    [few] Оновити { $count } сервери до { $version }?
    [many] Оновити { $count } серверів до { $version }?
   *[other] Оновити { $count } серверів до { $version }?
}
devices-update-run = Оновити
devices-revert-run = Повернути
devices-update-starting = Запуск…
devices-changes-since = Переглянути на GitHub зміни після { $version }
devices-changes-tip = Переглянути зміни на GitHub
devices-machine-switches = Перемикає на вже встановлену версію { $version } і перезапускає gasho-daemon.
devices-machine-installs = Встановлює { $version }, перевіряє, чи ця версія запускається, потім перемикає на неї й перезапускає gasho-daemon. Якщо щось піде не так, нічого не зміниться.
devices-machine-restart = Сеанси працюватимуть далі. Під час перезапуску (близько 10 секунд) Gasho не отримуватиме даних від цього робочого сервера.
devices-machine-goes-back = Якщо нова версія не запуститься як слід (зупиниться менш ніж за { $length }), автоматично повернеться попередня.
devices-inputs-wait = { $count ->
    [one] { $count } промпт стоїть у черзі на надсилання. Перемикання відбудеться, коли черга спорожніє. Якщо за 5 хвилин у ній ще щось лишиться, оновлення буде скасовано.
    [few] { $count } промпти стоять у черзі на надсилання. Перемикання відбудеться, коли черга спорожніє. Якщо за 5 хвилин у ній ще щось лишиться, оновлення буде скасовано.
    [many] { $count } промптів стоять у черзі на надсилання. Перемикання відбудеться, коли черга спорожніє. Якщо за 5 хвилин у ній ще щось лишиться, оновлення буде скасовано.
   *[other] { $count } промптів стоять у черзі на надсилання. Перемикання відбудеться, коли черга спорожніє. Якщо за 5 хвилин у ній ще щось лишиться, оновлення буде скасовано.
}
devices-inputs-wait-one = { $count ->
    [one] { $count } промпт стоїть у черзі на надсилання. Перемикання відбудеться, коли черга спорожніє. Якщо за 5 хвилин у ній ще щось лишиться, оновлення цього робочого сервера буде скасовано.
    [few] { $count } промпти стоять у черзі на надсилання. Перемикання відбудеться, коли черга спорожніє. Якщо за 5 хвилин у ній ще щось лишиться, оновлення цього робочого сервера буде скасовано.
    [many] { $count } промптів стоять у черзі на надсилання. Перемикання відбудеться, коли черга спорожніє. Якщо за 5 хвилин у ній ще щось лишиться, оновлення цього робочого сервера буде скасовано.
   *[other] { $count } промптів стоять у черзі на надсилання. Перемикання відбудеться, коли черга спорожніє. Якщо за 5 хвилин у ній ще щось лишиться, оновлення цього робочого сервера буде скасовано.
}
devices-requests-wait = { $count ->
    [one] { $count } запит дозволу чекає на вас. Після перезапуску відповісти з Gasho не можна буде, тож дайте відповідь у терміналі чи офіційному застосунку.
    [few] { $count } запити дозволу чекають на вас. Після перезапуску відповісти з Gasho не можна буде, тож дайте відповідь у терміналі чи офіційному застосунку.
    [many] { $count } запитів дозволу чекають на вас. Після перезапуску відповісти з Gasho не можна буде, тож дайте відповідь у терміналі чи офіційному застосунку.
   *[other] { $count } запитів дозволу чекають на вас. Після перезапуску відповісти з Gasho не можна буде, тож дайте відповідь у терміналі чи офіційному застосунку.
}
devices-hub-switches = Перемикає на вже встановлену версію { $version } і перезапускає сервер Gasho.
devices-hub-installs = Встановлює { $version }, перевіряє, чи ця версія запускається й відкриває базу даних (її копію), потім перемикає на неї й перезапускає сервер Gasho. Якщо щось піде не так, нічого не зміниться.
devices-hub-drains = Перезапуск почнеться, коли завершаться поточні команди (надсилання в сеанс, запуск сеансу, додавання плагіна тощо). Тим часом нові команди не приймаються, а якщо поточні не завершаться за 2 хвилини, оновлення буде скасовано.
devices-hub-restart = Під час перезапуску (кілька секунд) підключитися до Gasho не можна. Сеанси на робочих серверах працюватимуть далі.
devices-hub-goes-back = Якщо нова версія не запуститься як слід (зупиниться менш ніж за 1 хвилину), автоматично повернеться попередня.
devices-hub-reloads = Коли з’єднання відновиться, відкриті сторінки завантажать нові екрани. Сторінка з ненадісланою чернеткою в полі повідомлення спершу запитає, чи перезавантажитися.
devices-update-all-note = Оновлення йдуть згори вниз. Сеанси не зупиняться. Якщо залишити цей екран, решту не буде оновлено.

## Why an update did not go

devices-already-starting = Оновлення вже починається
devices-start-unconfirmed = Не вдалося підтвердити, що оновлення почалося.
devices-start-failed = Не вдалося почати оновлення.
devices-start-failed-why = Не вдалося почати оновлення
devices-not-started = Не вдалося почати оновлення до { $version }. { $why }
devices-gave-up = Оновлення до { $version } не завершилося за 10 хвилин, тож наступні оновлення почалися, не чекаючи на нього.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Змінює назву в списку пристроїв і на бічній панелі. Вона однакова на всіх пристроях.
devices-rename-note = Змінює назву в списку пристроїв. Вона однакова на всіх пристроях.
devices-unregistering = Скасування реєстрації…
devices-unregister-this-title = Скасувати реєстрацію цього пристрою?
devices-unregister-this-note = Це пристрій, яким ви зараз користуєтеся («{ $name }»). Після скасування відкриється екран реєстрації, і ви не зможете користуватися Gasho тут, доки не зареєструєте пристрій знову.
devices-unregister-title = Скасувати реєстрацію: { $device }?
devices-unregister-note = Користуватися ним не можна буде, доки його не зареєструють знову.
devices-named = { $kind } «{ $name }»
devices-kind-machine = робочий сервер
devices-kind-browser = браузер

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Зареєструвати пристрій
devices-tab-browser = Браузер
devices-tab-machine = Робочий сервер
devices-code-new = Отримати код
devices-code-issuing = Отримання коду…
devices-code-failed = Не вдалося отримати код.
devices-code-left = Лишилося { $time }
devices-code-expired = Термін дії минув
devices-code-again = Отримати новий код
devices-register-browser = Відкрийте Gasho на новому пристрої та введіть цей код.
devices-register-machine = Виконайте цю команду на машині, яку хочете зареєструвати.
devices-register-copy = Копіювати код реєстрації

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Claude Code завершено в { $count } розмові. Відкрити знову в Gasho можна з минулих розмов ліворуч від вкладок.
    [few] Claude Code завершено в { $count } розмовах. Відкрити знову в Gasho можна з минулих розмов ліворуч від вкладок.
    [many] Claude Code завершено в { $count } розмовах. Відкрити знову в Gasho можна з минулих розмов ліворуч від вкладок.
   *[other] Claude Code завершено в { $count } розмовах. Відкрити знову в Gasho можна з минулих розмов ліворуч від вкладок.
}
