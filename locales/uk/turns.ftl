# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Готово
turns-state-ask = Запитання
turns-state-wait = Чекає
turns-state-working = У роботі
turns-state-progress = Триває
turns-state-post = Допис

## What the message box says while it is empty

turns-placeholder-reaction = Напишіть, що й коли робити
turns-placeholder-next = Надіслати наступний промпт
turns-placeholder-next-number = Після надсилання почнеться й відкриється хід { $turn }
turns-placeholder-interrupt = Надіслати промпт під час роботи
turns-placeholder-interrupt-number = Промпт доповнить роботу в ході { $turn }
turns-placeholder-after-work = Промпт, який буде надіслано після цієї роботи
turns-placeholder-after-work-number = Промпт почне хід { $turn } після цієї роботи

## The button to the latest turn, over the message box

turns-latest = До найновішого (хід { $turn })
turns-latest-working = Триває хід { $turn } · Переглянути
turns-latest-waiting = Хід { $turn } чекає на вас · Переглянути
turns-latest-ask = У ході { $turn } є запитання до вас · Переглянути
turns-latest-done = Хід { $turn } завершено · Переглянути

## The row of the turns, and what shows over one the pointer is on

turns-earlier = Раніше: { $count }
turns-preview = Хід { $turn } · { $from } → { $to }
turns-preview-state = Хід { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Ви: { $prompt }

## The list of the turns

turns-list = Список
turns-list-all = { $count ->
    [one] { $count } хід, спершу найновіші
    [few] { $count } ходи, спершу найновіші
    [many] { $count } ходів, спершу найновіші
   *[other] { $count } ходів, спершу найновіші
}
turns-list-found = { $count ->
    [one] { $count } хід
    [few] { $count } ходи
    [many] { $count } ходів
   *[other] { $count } ходів
}
turns-list-none = Відповідних ходів немає
turns-list-gap = — Перерва з { $from } до { $to }

## A turn's page

turns-heading = Хід { $turn } · Ви
turns-heading-at = Хід { $turn } · Ви · { $time }
turns-heading-post = Хід { $turn } · Запуск { $name } · { $time }
turns-post-event = Подія: { $event }
turns-post-ran = Запуск { $name }
turns-answers-ask = Відповідь на запитання в ході { $turn }
turns-answered-by = Ваша відповідь: «{ $prompt }» (хід { $turn })
turns-took = { $time } · { $minutes } хв
turns-added = Додано
turns-added-at = Додано · отримано { $time }
turns-stop-hook = Продовжено через hook Stop
turns-steps-hidden = Не показано: { $said ->
    [one] { $said } проміжне повідомлення
    [few] { $said } проміжні повідомлення
    [many] { $said } проміжних повідомлень
   *[other] { $said } проміжних повідомлень
} і { $tools ->
    [one] { $tools } виклик інструмента
    [few] { $tools } виклики інструментів
    [many] { $tools } викликів інструментів
   *[other] { $tools } викликів інструментів
}
turns-steps-show = Показати
turns-steps-hide = Сховати

## A turn just sent, or under way

turns-sent-sending = Надсилання…
turns-sent-starting = Початок роботи…
turns-working-tool = У роботі · виклик інструмента { $call }
turns-answer-comes = Відповідь з’явиться тут, коли робота завершиться.
turns-waiting = Чекає на вас
turns-waiting-tip = Дайте відповідь у полі повідомлення

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Дозволено: { $what }
turns-answer-always = Дозволено надалі: { $what }
turns-answer-deny = Відхилено: { $what }
turns-answer-question = Дано відповідь на запитання: { $what }
turns-answer-approve = Схвалено план
turns-answer-revise = Надіслано побажання до плану: { $what }

## Skills

turns-skill = Навичка
turns-skill-started = Запущено { $skill }
turns-skills-used = Використані навички
turns-skill-by-person = Введено вами
turns-skill-by-claude = Використано Claude
turns-skill-args = Аргументи
turns-skill-tools = { $count ->
    [one] { $count } виклик інструмента за цей час
    [few] { $count } виклики інструментів за цей час
    [many] { $count } викликів інструментів за цей час
   *[other] { $count } викликів інструментів за цей час
}
turns-skill-using = Використовується { $skill }
turns-skill-using-since = Використовується { $skill } · з { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Генерування
turns-reply-complete = Готово
turns-reply-error = Помилка
turns-reply-cancelled = Перервано
turns-working-since = У роботі · з { $time }
turns-reply-haiku = Заголовок від Haiku
turns-reply-regenerate = Згенерувати знову
turns-reply-not-regenerated = Не вдалося згенерувати відповідь знову: { $error }
turns-reply-not-sent = Не вдалося надіслати промпт.
turns-reply-maybe-sent = Можливо, промпт не надіслано. Якщо його немає в розмові, спробуйте ще раз.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP увімкнено в налаштуваннях акаунта
turns-cvp-on = CVP увімкнено

## What the agent does while it works

turns-now = Зараз
turns-awaiting-what = На що чекає
turns-awaiting-then = Після цього
turns-told = Що написано
turns-activity-empty = Ще нічого не зроблено
turns-activity-waiting = В очікуванні
turns-activity-more = { $count ->
    [one] Ще { $count } крок
    [few] Ще { $count } кроки
    [many] Ще { $count } кроків
   *[other] Ще { $count } кроків
}
turns-activity-less = Показати менше

## Its steps, and the tool calls in them

turns-steps = Кроки
turns-steps-done = Готово { $done } з { $count }
turns-waiting-steps = Кроки
turns-waiting-steps-at = Крок { $step } / { $steps }
turns-step-tools = { $count ->
    [one] { $count } виклик інструмента
    [few] { $count } виклики інструментів
    [many] { $count } викликів інструментів
   *[other] { $count } викликів інструментів
}
turns-step-errors = { $count ->
    [one] { $count } помилка
    [few] { $count } помилки
    [many] { $count } помилок
   *[other] { $count } помилок
}
turns-step-running = Виконується
turns-step-success = Успішно
turns-step-error = Помилка
turns-step-stopped = Зупинено
turns-step-no-result = Без результату
turns-step-said = Проміжне повідомлення
turns-step-args = Аргументи
turns-step-no-args = (Немає)

## What runs in the background

turns-background = Виконується у фоні
turns-background-still = Ще виконується
turns-task-monitor = Моніторинг
turns-task-agent = Субагент
turns-task-workflow = Робочий процес
turns-task-shell = Оболонка
turns-task-since = уже { $time }
turns-task-stop = Зупинити
turns-task-stopping = Зупинення…
turns-task-stop-tip = Зупиняє це в списку завдань Claude Code і повідомляє Claude
