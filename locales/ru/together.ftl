# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Сервер Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] { $count } рабочий сервер
    [few] { $count } рабочих сервера
    [many] { $count } рабочих серверов
   *[other] { $count } рабочих серверов
}
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = Доступна версия { $version }
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Можно обновить: { $names }
# …or does not.
together-summary-can-close = Можно обновить: { $names }

## The dialog that asks before the updates start

# The last line of the dialog of one card's update.
together-ask-lock = Пока обновление не завершится, пользоваться Gasho нельзя.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] Отправки ждёт { $count } промпт. Переключение произойдёт после отправки. Если через 5 минут очередь не опустеет, обновление этого рабочего сервера отменится.
    [few] Отправки ждут { $count } промпта. Переключение произойдёт после их отправки. Если через 5 минут в очереди ещё что-то останется, обновление этого рабочего сервера отменится.
    [many] Отправки ждут { $count } промптов. Переключение произойдёт после их отправки. Если через 5 минут в очереди ещё что-то останется, обновление этого рабочего сервера отменится.
   *[other] Отправки ждут { $count } промптов. Переключение произойдёт после их отправки. Если через 5 минут в очереди ещё что-то останется, обновление этого рабочего сервера отменится.
}
together-ask-requests = { $count ->
    [one] Ответа ждёт { $count } запрос разрешения. После перезапуска ответить из Gasho будет нельзя, поэтому ответьте в терминале или официальном приложении.
    [few] Ответа ждут { $count } запроса разрешения. После перезапуска ответить на них из Gasho будет нельзя, поэтому ответьте в терминале или официальном приложении.
    [many] Ответа ждут { $count } запросов разрешения. После перезапуска ответить на них из Gasho будет нельзя, поэтому ответьте в терминале или официальном приложении.
   *[other] Ответа ждут { $count } запросов разрешения. После перезапуска ответить на них из Gasho будет нельзя, поэтому ответьте в терминале или официальном приложении.
}
together-ask-run = Обновить

## The panel over the whole window while the updates run

together-lock-sub = Пока обновление не завершится, пользоваться Gasho нельзя. Сеансы продолжат работать.
together-lock-leaving = Перезапуск с версией { $version }…
together-lock-failed = Не всё удалось обновить до { $version }
together-lock-failed-sub = { $count ->
    [one] { $count } компонент остался на прежней версии
    [few] { $count } компонента остались на прежней версии
    [many] { $count } компонентов остались на прежней версии
   *[other] { $count } компонентов остались на прежней версии
}
together-lock-ready = Версия { $version } готова к установке
together-lock-ready-sub = При перезапуске пропадёт неотправленный текст.
together-lock-ready-sub-files = При перезапуске пропадут неотправленный текст и несохранённые изменения в файлах.
together-lock-done = Обновлено до { $version }
together-lock-later = Позже
together-lock-reopen = Перезапустить
together-lock-close = Закрыть

## A line of the panel: the step one update is at

together-step-starting = Запуск обновления
together-step-install = Установка новой версии
together-step-check = Проверка запуска новой версии
together-step-check-hub = Проверка запуска и доступа к базе данных
together-step-wait = Ожидание отправки промптов из очереди
together-step-drain = Ожидание завершения текущих команд
together-step-restart = Переключение и перезапуск
together-step-restart-hub = Переключение и перезапуск
together-step-trial = Проверка новой версии в работе
# A step this version of the app does not know.
together-step-other = Выполняется
together-step-download = Скачивание версии { $version } ({ $percent }%)
together-step-checking = Проверка версии { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Ожидание завершения остальных обновлений
together-step-ready = Версия { $version } готова к установке
together-step-leaving = Перезапуск с версией { $version }…
together-step-done = Обновлено

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Не удалось обновить до { $version } ({ $error }). Ничего не изменено.
together-failed-plain = Не удалось обновить до { $version }. Ничего не изменено.
together-rolled-back = Версия { $from } не запустилась, поэтому автоматически возвращена { $to }.
together-timed-out = Обновление до { $version } не завершилось за 10 минут, поэтому ожидание прекращено.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Не удалось начать обновление до { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = Теперь доступна версия { $version }. Обновите ещё раз.
together-not-answered = Ответа не было.
together-gone = Не удалось обновить: регистрация отменена.

## A Senju's card

# In its 「…」.
together-senju-update = Обновить до { $version }
together-senju-cannot = Обновить из Gasho нельзя.
