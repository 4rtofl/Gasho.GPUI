# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 ч
usage-week = неделя
usage-model-week = { $model }, неделя
usage-limit = лимит
usage-span-minutes = { $count } мин
usage-span-hours = { $count } ч
usage-span-days = { $count } дн.

## The limits' names where there is room

usage-five-hour-limit = 5-часовой лимит
usage-week-limit = Недельный лимит
usage-week-limit-all = Недельный лимит (все модели)
usage-week-limit-of = Недельный лимит ({ $name })
usage-five-hour-limit-of = 5-часовой лимит ({ $name })
usage-plan-limit = Лимит использования
usage-span-limit = Лимит ({ $span })
usage-span-limit-of = Лимит ({ $span }, { $name })

## When a limit starts again

usage-reset-done = Сброшен
usage-reset-at = Сброс в { $time }
usage-reset-on = Сброс { $date } ({ $weekday }) в { $time }
usage-reset-in = через { $time }
usage-reset-until = до { $time }
usage-week-day = Сейчас: день { $day } из 7

## The footer

usage-reconnecting = Переподключение…
usage-connected-tip = Подключено к серверу Gasho
usage-reconnecting-tip = Переподключение к серверу Gasho
usage-context = Контекст
usage-machine-memory = Память { $machine }
usage-memory-unsupported = Не поддерживается

## The details the footer opens on

usage-memory-of = Память { $machine }
usage-context-tokens = { $used } / { $size } токенов
usage-from-reply = На момент последнего ответа ({ $when })
usage-from-claude = По данным Claude.ai ({ $when })
usage-from-agy = По данным agy usage ({ $when })
usage-from-codex = По данным Codex ({ $when })
usage-from-codex-plan = По данным Codex, тариф { $plan } ({ $when })
usage-offline = Рабочий сервер не в сети. Показаны последние полученные значения.
usage-reading = Загрузка лимитов использования…
usage-reading-models = Загрузка недельных лимитов моделей…
usage-none-yet = На тарифе Claude.ai лимиты использования появляются после первого ответа.
usage-no-plan = Claude Code на этом рабочем сервере работает не на тарифе Claude.ai, поэтому лимитов использования нет.
usage-models-by-login = Вход в Claude Code на этом рабочем сервере не позволяет прочитать недельные лимиты моделей.
usage-models-outdated = gasho-daemon на этом рабочем сервере слишком старый и не может прочитать недельные лимиты моделей.
usage-models-not-shown = { $problem } Недельные лимиты моделей показать нельзя.
usage-read-again = Повторить

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Не удаётся записывать в базу данных (hub.db) уже { $since } (последний сбой: { $last }). Экраны обновляются, и работать можно, но события, уведомления и действия пока не записываются. На машине с сервером Gasho проверьте свободное место на диске и возможность записи в hub.db. { $error }
