# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Типова ({ $model })
composer-model-default-note = Типова (рекомендована) модель Claude Code
composer-model-opus-note = Для складної та щоденної роботи
composer-model-fable-note = Для найскладніших завдань
composer-model-sonnet-note = Ефективна для простих завдань
composer-model-haiku-note = Найшвидші відповіді на короткі запитання
composer-model-now = Поточна модель
composer-model-api-note = Модель підключення API (перемкнути не можна)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Інші моделі
composer-switches-on-send = Перемкнеться під час надсилання
composer-switches-on-send-simplify = Перемкнеться під час надсилання (Спрощувати відповіді: увімкнено)
composer-switches-on-send-to = Під час надсилання перемкнеться на { $names }
composer-effort-low = Насамперед швидкість
composer-effort-medium = Стандартно
composer-effort-high = Думає ретельно
composer-effort-xhigh = Думає ще ретельніше
composer-effort-max = Думає якнайретельніше
composer-effort-and-ultracode = Effort і Ultracode
composer-tools-heading = Інструменти
composer-tools-both = Ultracode і Fast
composer-tools-simplify = Спрощувати відповіді
composer-tools-simplify-on = Спрощувати відповіді (увімкнено)
composer-tools-goal = Ціль
composer-tools-goal-about = Наступне повідомлення стане ціллю

## The message box

composer-placeholder = Напишіть промпт для агента…
composer-chat-placeholder = Напишіть повідомлення…
composer-read-only = Писати в цей сеанс із Gasho не можна
composer-shell = Оболонка
composer-shell-tip = Текст, що починається з «!», виконується як команда оболонки (режим оболонки Claude Code)
composer-send = Надіслати
composer-send-run = Виконати
composer-send-schedule = Запланувати
composer-send-stop = Зупинити (Esc)
composer-session-starting = Очікування запуску сеансу…
composer-session-ended = Цей сеанс завершено

## The line under the message box

composer-hint-send = { $keys } — надіслати
composer-hint-run = { $keys } — виконати команду оболонки
composer-hint-break = { $keys } — новий рядок
composer-hint-not-started-here = Цей сеанс запущено не з Gasho, тож надсилати в нього не можна
composer-too-long = Повідомлення задовге. Скоротіть його до 20{ "\u00A0" }000 символів.
composer-waiting-to-send = { $count ->
    [one] У черзі { $count } повідомлення. Надсилання почнеться, коли робота завершиться.
    [few] У черзі { $count } повідомлення. Їх буде надіслано одне за одним, коли робота завершиться.
    [many] У черзі { $count } повідомлень. Їх буде надіслано одне за одним, коли робота завершиться.
   *[other] У черзі { $count } повідомлень. Їх буде надіслано одне за одним, коли робота завершиться.
}
composer-waiting-elsewhere = На цей запит не можна відповісти з Gasho. Дайте відповідь у терміналі чи офіційному застосунку.
composer-unsent = З’єднання втрачено, тож останній промпт міг не дійти.
composer-unsent-put-back = Повернути в поле повідомлення
composer-unsent-put-back-of = Повернути в поле повідомлення (лишилося { $count })
composer-session-no-model = У цьому сеансі не можна змінити модель.
composer-session-no-effort = У цьому сеансі не можна змінити Effort.
composer-session-no-ultracode = У цьому сеансі не можна використовувати Ultracode.
composer-session-no-fast = У цьому сеансі не можна використовувати Fast.
composer-model-no-model = Поточну модель не можна змінити.
composer-model-no-effort = Для поточної моделі не можна змінити Effort.
composer-model-no-ultracode = З поточною моделлю не можна використовувати Ultracode.
composer-model-no-fast = З поточною моделлю не можна використовувати Fast.

## Attachments (src/attachment.rs)

composer-attach = Вкласти файли
composer-plus-tip = Вкласти файли та інше
composer-drop = Відпустіть, щоб вкласти
composer-attach-not-to-shell = До команди оболонки не можна вкласти файли
composer-attach-shell = До команди оболонки не можна вкласти файли.
composer-attach-shell-remove = До команди оболонки не можна вкласти файли. Вилучіть вкладення.
composer-attach-too-many = { $count ->
    [one] Можна вкласти щонайбільше { $count } файл
    [few] Можна вкласти щонайбільше { $count } файли
    [many] Можна вкласти щонайбільше { $count } файлів
   *[other] Можна вкласти щонайбільше { $count } файлів
}
composer-attach-too-large = Розмір файлу { $name } перевищує { $size } МБ
composer-attach-too-large-together = Загальний розмір вкладень — не більше ніж { $size } МБ
composer-attach-too-large-to-send = Загальний розмір вкладень — не більше ніж { $size } МБ.
composer-attach-unreadable = Не вдалося прочитати { $name }: { $error }
composer-attach-folder = Не можна вкласти { $name }, бо це папка
composer-attach-not-a-file = Не можна вкласти { $name }, бо це не звичайний файл
composer-attach-problems = { $first } (і ще { $count })

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] Надіслано { $count } промпт
    [few] Надіслано { $count } промпти
    [many] Надіслано { $count } промптів
   *[other] Надіслано { $count } промптів
}
composer-waiting-cancel = Скасувати
composer-waiting-sending = Надсилання…
composer-waiting-until-done = Буде надіслано, коли робота завершиться
composer-waiting-until-done-turn = Буде надіслано, коли робота завершиться · це буде хід { $turn }
composer-waiting-for-step = Надійде після поточного кроку · скасувати не можна
composer-waiting-until-step = Надійде після поточного кроку
composer-waiting-for-answer = Надійде, коли ви відповісте на запит
composer-waiting-to-join = Долучиться до роботи над попереднім промптом

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Запланувати повідомлення
composer-schedule-at = { $date }, { $hour }:{ $minute }
composer-schedule-sending = Буде надіслано { $time } ({ $left })
composer-schedule-soon = з хвилини на хвилину
composer-schedule-in-minutes = через { $count } хв
composer-schedule-in-hours = через { $count } год
composer-schedule-in-hours-minutes = через { $hours } год { $minutes } хв
composer-schedule-in-days = { $count ->
    [one] через { $count } день
    [few] через { $count } дні
    [many] через { $count } днів
   *[other] через { $count } днів
}
composer-schedule-in-days-hours = { $days ->
    [one] через { $days } день { $hours } год
    [few] через { $days } дні { $hours } год
    [many] через { $days } днів { $hours } год
   *[other] через { $days } днів { $hours } год
}
composer-schedule-sends-note = { $sending }, навіть якщо цей екран закрито.
composer-schedule-failed = Повідомлення на { $time } не надіслано
composer-schedule-change = Змінити
composer-schedule-cancel = Скасувати
composer-schedule-dismiss = Прибрати
composer-schedule-no-files = Не можна запланувати повідомлення з вкладеннями. Вилучіть їх або не плануйте надсилання.
composer-schedule-no-goal = Ціль не можна запланувати. Вимкніть «Ціль» або не плануйте надсилання.
composer-schedule-past = Час надсилання вже минув. Виберіть інший час.
composer-schedule-not-kept = Не вдалося запланувати.
composer-schedule-not-canceled = Не вдалося скасувати.
composer-schedule-heading = Запланувати повідомлення
composer-schedule-edit-heading = Змінити час надсилання
composer-schedule-time = Час
composer-schedule-pick-later = Не можна вибрати час у минулому.
composer-schedule-confirm = Підтвердити
composer-schedule-not-changed = Не вдалося змінити час.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Хід { $turn } · { $heading }
composer-next-if-stopped = Якщо зупинити без відповіді, далі піде перший із надісланих промптів
composer-next-if-denied = Якщо відхилити, далі піде перший із надісланих промптів

## A permission request

composer-permission-heading = Запит дозволу
composer-permission-input = Вхідні дані
composer-permission-allow = Дозволити
composer-permission-always = Завжди дозволяти ({ $what })
composer-permission-always-tip = Надалі дозволяє це без запиту: { $what }
composer-permission-deny = Відхилити
composer-permission-deny-claude = Claude зупинить роботу й чекатиме на ваш наступний промпт
composer-permission-deny-agent = Повідомляє { $agent }, що ви відхилили запит, і { $agent } відповідає з огляду на це
composer-permission-old-daemon = Відповісти з Gasho не можна, бо gasho-daemon на цьому робочому сервері застарів. Дайте відповідь у терміналі чи офіційному застосунку.

## A question

composer-question-from = Запитання від { $agent }
composer-question-many = Можна вибрати кілька варіантів
composer-question-as-message = На це запитання не можна відповісти безпосередньо з Gasho. Коли ви відповісте, запитання в терміналі буде закрито, а вашу відповідь надіслано Claude наступним повідомленням.
composer-question-answered = Відповіді: { $answered } з { $total }
composer-question-sent = Надіслано
composer-question-answer = Відповісти
composer-question-answer-all = Дайте відповідь на всі запитання
composer-question-stop = Зупинити без відповіді
composer-question-stop-claude = Зупиняє Claude без відповіді. Claude чекатиме на ваш наступний промпт.
composer-question-stop-agent = Повертається до { $agent } без відповіді
composer-question-bubble = ✋ Запитання

## A question to answer in the terminal

composer-terminal-badge = Відповісти в терміналі
composer-terminal-expired = Час на відповідь вичерпано, тож відповісти з Gasho вже не можна. Дайте відповідь у терміналі.
composer-terminal-undelivered = Це запитання не дійшло до Gasho, тож відповісти звідси не можна. Дайте відповідь у терміналі.
composer-terminal-unanswerable = На це запитання вже не можна відповісти з Gasho. Дайте відповідь у терміналі.
composer-terminal-attach = Щоб відкрити термінал цього сеансу, виконайте цю команду на робочому сервері (Ctrl+] — вийти).
composer-terminal-list = Щоб побачити список терміналів сеансів, виконайте цю команду на робочому сервері.
composer-terminal-pick = Знайдіть у списку назву для папки цього сеансу ({ $folder }) і відкрийте термінал командою { $command } (Ctrl+] — вийти).
composer-terminal-pick-command = gasho-daemon attach <назва>
composer-open-official-app = Відкрити в офіційному застосунку

## A plan to approve

composer-plan-heading = Схвалення плану
composer-plan-question = { $agent } пропонує план. Діяти за ним?
composer-plan-auto = Так, у режимі auto
composer-plan-edits = Так, схвалюючи кожну зміну
composer-plan-edits-tip = Запитує дозвіл на кожне редагування файлу
composer-plan-revise = Написати, що змінити
composer-plan-send = Надіслати
composer-plan-stop = Зупинити
composer-plan-stop-tip = Зупиняє Claude, не схвалюючи план. Claude чекатиме на ваш наступний промпт.

## The work running in the background

composer-background-heading = Виконується у фоні
composer-background-show = Показати, що виконується у фоні
composer-background-hide = Сховати те, що виконується у фоні
composer-background-stop = Зупинити
composer-background-stop-tip = Зупиняє це в списку завдань Claude Code. Claude дізнається про зупинку.
composer-background-stop-all = Зупинити все
composer-background-stop-all-tip = Зупиняє все, що виконується у фоні
composer-background-stopping = Зупинення…

## A paused session coming back

composer-resuming = Сеанс { $agent } відновлюється.
composer-not-resumed = Не вдалося відновити: { $error }
composer-resume-again = Повторити
