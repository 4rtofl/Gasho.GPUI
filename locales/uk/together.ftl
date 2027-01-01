# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Сервер Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] { $count } робочий сервер
    [few] { $count } робочі сервери
    [many] { $count } робочих серверів
   *[other] { $count } робочих серверів
}
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = Доступно { $version }
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Можна оновити: { $names }
# …or does not.
together-summary-can-close = Можна оновити: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count ->
    [one] Оновити { $count } елемент до { $version }?
    [few] Оновити { $count } елементи до { $version }?
    [many] Оновити { $count } елементів до { $version }?
   *[other] Оновити { $count } елементів до { $version }?
}
# Where they do not all go to one version.
together-ask-all = { $count ->
    [one] Оновити { $count } елемент?
    [few] Оновити { $count } елементи?
    [many] Оновити { $count } елементів?
   *[other] Оновити { $count } елементів?
}
together-ask-together = Усе оновлюється одночасно. Доки оновлення не завершиться (1–2 хвилини), користуватися Gasho не можна. Сеанси працюватимуть далі.
together-ask-back = Те, що не запуститься як слід, автоматично повернеться до попередньої версії.
# Only when this app is one of them.
together-ask-app-last = Наостанок цей застосунок перезапуститься. Якщо є ненадісланий текст, спершу з’явиться запитання.
# The last line of the dialog of one card's update.
together-ask-lock = Доки оновлення не завершиться, користуватися Gasho не можна.
together-ask-senju = Оновити gasho-senju на «{ $name }» до { $version }?
together-ask-senju-does = Встановлює { $version }, перемикає на цю версію й перезапускає gasho-senju. Якщо щось піде не так, нічого не зміниться.
together-ask-senju-meanwhile = Під час перезапуску (кілька секунд) сеанси не можуть керувати цим Senju.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } промпт стоїть у черзі на надсилання. Перемикання відбудеться, коли черга спорожніє. Якщо за 5 хвилин у ній ще щось лишиться, оновлення цього робочого сервера буде скасовано.
    [few] { $count } промпти стоять у черзі на надсилання. Перемикання відбудеться, коли черга спорожніє. Якщо за 5 хвилин у ній ще щось лишиться, оновлення цього робочого сервера буде скасовано.
    [many] { $count } промптів стоять у черзі на надсилання. Перемикання відбудеться, коли черга спорожніє. Якщо за 5 хвилин у ній ще щось лишиться, оновлення цього робочого сервера буде скасовано.
   *[other] { $count } промптів стоять у черзі на надсилання. Перемикання відбудеться, коли черга спорожніє. Якщо за 5 хвилин у ній ще щось лишиться, оновлення цього робочого сервера буде скасовано.
}
together-ask-requests = { $count ->
    [one] { $count } запит дозволу чекає на вас. Після перезапуску відповісти з Gasho не можна буде, тож дайте відповідь у терміналі чи офіційному застосунку.
    [few] { $count } запити дозволу чекають на вас. Після перезапуску відповісти з Gasho не можна буде, тож дайте відповідь у терміналі чи офіційному застосунку.
    [many] { $count } запитів дозволу чекають на вас. Після перезапуску відповісти з Gasho не можна буде, тож дайте відповідь у терміналі чи офіційному застосунку.
   *[other] { $count } запитів дозволу чекають на вас. Після перезапуску відповісти з Gasho не можна буде, тож дайте відповідь у терміналі чи офіційному застосунку.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Переглянути зміни на GitHub
together-ask-run = Оновити

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] Оновлення { $count } елемента
    [few] Оновлення { $count } елементів
    [many] Оновлення { $count } елементів
   *[other] Оновлення { $count } елементів
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Оновлення: { $name }
# …or does not.
together-lock-title-one-close = Оновлення: { $name }
together-lock-sub = Доки оновлення не завершиться, користуватися Gasho не можна. Сеанси працюватимуть далі.
together-lock-leaving = Перезапуск із версією { $version }…
together-lock-failed = Дещо не вдалося оновити до { $version }
together-lock-failed-sub = Ще на попередній версії: { $count }
together-lock-ready = Версія { $version } готова до встановлення
together-lock-ready-sub = Після перезапуску ненадісланий текст буде втрачено.
together-lock-ready-sub-files = Після перезапуску ненадісланий текст і незбережені зміни у файлах буде втрачено.
together-lock-done = Оновлено до { $version }
together-lock-later = Пізніше
together-lock-reopen = Перезапустити
together-lock-close = Закрити

## A line of the panel: the step one update is at

together-step-starting = Початок оновлення
together-step-install = Встановлення нової версії
together-step-check = Перевірка, чи запускається нова версія
together-step-check-hub = Перевірка, чи нова версія запускається й відкриває базу даних
together-step-wait = Очікування, доки буде надіслано промпти з черги
together-step-drain = Очікування завершення поточних команд
together-step-restart = Перемикання й перезапуск
together-step-restart-hub = Перемикання й перезапуск
together-step-trial = Перевірка нової версії в роботі
# A step this version of the app does not know.
together-step-other = Виконується
together-step-download = Завантаження версії { $version } ({ $percent }%)
together-step-checking = Перевірка версії { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Очікування завершення інших оновлень
together-step-ready = Версія { $version } готова до встановлення
together-step-leaving = Перезапуск із версією { $version }…
together-step-done = Оновлено

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Не вдалося оновити до { $version } ({ $error }). Нічого не змінено.
together-failed-plain = Не вдалося оновити до { $version }. Нічого не змінено.
together-rolled-back = Версія { $from } не запустилася, тож автоматично повернуто { $to }.
together-timed-out = Оновлення до { $version } не завершилося за 10 хвилин, тож очікування припинено.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Не вдалося почати оновлення до { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = Доступно { $version }. Оновіть ще раз.
together-not-answered = Відповіді не було.
together-gone = Не вдалося оновити, бо реєстрацію скасовано.

## A Senju's card

# In its 「…」.
together-senju-update = Оновити до { $version }
together-senju-cannot = Оновити з Gasho не можна.
