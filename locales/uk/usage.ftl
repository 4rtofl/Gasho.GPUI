# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 год
usage-week = тиждень
usage-model-week = { $model }, тиждень
usage-limit = Ліміт
usage-span-minutes = { $count } хв
usage-span-hours = { $count } год
usage-span-days = { $count ->
    [one] { $count } день
    [few] { $count } дні
    [many] { $count } днів
   *[other] { $count } днів
}

## The limits' names where there is room

usage-five-hour-limit = 5-годинний ліміт
usage-week-limit = Тижневий ліміт
usage-week-limit-all = Тижневий ліміт (усі моделі)
usage-week-limit-of = Тижневий ліміт ({ $name })
usage-five-hour-limit-of = 5-годинний ліміт ({ $name })
usage-plan-limit = Ліміт використання
usage-span-limit = Ліміт на { $span }
usage-span-limit-of = Ліміт на { $span } ({ $name })

## When a limit starts again

usage-reset-done = Скинуто
usage-reset-at = Скидання: { $time }
usage-reset-on = Скидання: { $weekday }, { $date }, { $time }
usage-reset-in = через { $time }
usage-reset-until = до { $time }
usage-week-day = Зараз: день { $day } із 7

## The footer

usage-reconnecting = Відновлення з’єднання…
usage-connected-tip = Підключено до сервера Gasho
usage-reconnecting-tip = Відновлення з’єднання із сервером Gasho
usage-context = Контекст
usage-machine-memory = { $machine }: пам’ять
usage-memory-unsupported = Не підтримується

## The details the footer opens on

usage-memory-of = Пам’ять { $machine }
usage-context-tokens = { $used } / { $size } токенів
usage-from-reply = Станом на останню відповідь ({ $when })
usage-from-claude = Отримано з Claude.ai ({ $when })
usage-from-agy = Отримано з agy usage ({ $when })
usage-from-codex = Отримано від Codex ({ $when })
usage-from-codex-plan = Отримано від Codex, план { $plan } ({ $when })
usage-offline = Робочий сервер офлайн. Показано останні отримані значення.
usage-reading = Завантаження лімітів використання…
usage-reading-models = Завантаження тижневих лімітів моделей…
usage-none-yet = У плані Claude.ai ліміти використання з’являються після першої відповіді.
usage-no-plan = Claude Code на цьому робочому сервері не використовує план Claude.ai, тож лімітів використання немає.
usage-models-by-login = За поточного входу в Claude Code на цьому робочому сервері тижневі ліміти моделей отримати не можна.
usage-models-outdated = gasho-daemon на цьому робочому сервері застарів і не може отримати тижневі ліміти моделей.
usage-models-not-shown = { $problem } Тижневі ліміти моделей показати не можна.
usage-read-again = Повторити

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Запис у базу даних (hub.db) не працює вже { $since } (остання помилка: { $last }). Екрани оновлюються, і можна працювати далі, але події, сповіщення та дії за цей час не записуються. На машині сервера Gasho перевірте вільне місце на диску й те, чи доступна hub.db для запису. { $error }
