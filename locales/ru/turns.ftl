# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Готово
turns-state-ask = Вопрос
turns-state-wait = Ждёт вас
turns-state-working = Работает
turns-state-progress = Продолжается
turns-state-post = Публикация

## What the message box says while it is empty

turns-placeholder-reaction = Напишите, что и когда нужно делать
turns-placeholder-next = Напишите следующий промпт
turns-placeholder-next-number = После отправки начнётся и откроется ход { $turn }
turns-placeholder-interrupt = Напишите промпт, не дожидаясь конца работы
turns-placeholder-interrupt-number = Промпт дополнит текущую работу (ход { $turn })
turns-placeholder-after-work = Промпт для отправки после этой работы
turns-placeholder-after-work-number = Промпт станет ходом { $turn } после этой работы

## The button to the latest turn, over the message box

turns-latest = К последнему (ход { $turn })
turns-latest-working = Идёт работа над ходом { $turn } · Посмотреть
turns-latest-waiting = Ход { $turn } ждёт вас · Посмотреть
turns-latest-ask = Ход { $turn }: есть вопрос к вам · Посмотреть
turns-latest-done = Ход { $turn } готов · Посмотреть

## The row of the turns, and what shows over one the pointer is on

turns-earlier = Раньше: { $count }
turns-preview = Ход { $turn } · { $from } → { $to }
turns-preview-state = Ход { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Вы: { $prompt }

## The list of the turns

turns-list = Список
turns-list-all = { $count ->
    [one] { $count } ход, сначала новые
    [few] { $count } хода, сначала новые
    [many] { $count } ходов, сначала новые
   *[other] { $count } ходов, сначала новые
}
turns-list-found = { $count ->
    [one] { $count } ход
    [few] { $count } хода
    [many] { $count } ходов
   *[other] { $count } ходов
}
turns-list-none = Подходящих ходов нет
turns-list-gap = — Перерыв с { $from } до { $to }

## A turn's page

turns-heading = Ход { $turn } · Вы
turns-heading-at = Ход { $turn } · Вы · { $time }
turns-heading-post = Ход { $turn } · Запуск: { $name } · { $time }
turns-post-event = Событие: { $event }
turns-post-ran = Запуск: { $name }
turns-answers-ask = Ответ на вопрос из хода { $turn }
turns-answered-by = Ваш ответ: «{ $prompt }» (ход { $turn })
turns-took = { $time } · { $minutes } мин
turns-added = Добавлено
turns-added-at = Добавлено · получено в { $time }
turns-stop-hook = Продолжено хуком Stop
turns-steps-hidden = Не показано: { $said ->
    [one] { $said } промежуточное сообщение
    [few] { $said } промежуточных сообщения
    [many] { $said } промежуточных сообщений
   *[other] { $said } промежуточных сообщений
} и { $tools ->
    [one] { $tools } вызов инструмента
    [few] { $tools } вызова инструмента
    [many] { $tools } вызовов инструмента
   *[other] { $tools } вызовов инструмента
}
turns-steps-show = Показать
turns-steps-hide = Скрыть

## A turn just sent, or under way

turns-sent-sending = Отправка…
turns-sent-starting = Запуск работы…
turns-working-tool = Работает · вызов инструмента { $call }
turns-answer-comes = Ответ появится здесь, когда работа закончится.
turns-waiting = Ждёт вас
turns-waiting-tip = Ответьте в поле ввода

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Разрешено: { $what }
turns-answer-always = Разрешено навсегда: { $what }
turns-answer-deny = Отклонено: { $what }
turns-answer-question = Дан ответ на вопрос: { $what }
turns-answer-approve = План одобрен
turns-answer-revise = Запрошены изменения плана: { $what }

## Skills

turns-skill = Навык
turns-skill-started = Запущен { $skill }
turns-skills-used = Использованные навыки
turns-skill-by-person = Введён вами
turns-skill-by-claude = Вызван агентом Claude
turns-skill-args = Аргументы
turns-skill-tools = { $count ->
    [one] { $count } вызов инструмента за это время
    [few] { $count } вызова инструмента за это время
    [many] { $count } вызовов инструмента за это время
   *[other] { $count } вызовов инструмента за это время
}
turns-skill-using = Используется { $skill }
turns-skill-using-since = Используется { $skill } · с { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Создаётся
turns-reply-complete = Готово
turns-reply-error = Ошибка
turns-reply-cancelled = Прервано
turns-working-since = Работает · с { $time }
turns-reply-haiku = Заголовок от Haiku
turns-reply-regenerate = Создать заново
turns-reply-not-regenerated = Не удалось создать ответ заново: { $error }
turns-reply-not-sent = Не удалось отправить промпт.
turns-reply-maybe-sent = Промпт мог не отправиться. Если его нет в беседе, попробуйте ещё раз.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP включена в настройках аккаунта
turns-cvp-on = CVP включена

## What the agent does while it works

turns-now = Сейчас
turns-awaiting-what = Чего ждёт
turns-awaiting-then = Что дальше
turns-told = Написанный текст
turns-activity-empty = Пока ничего не сделано
turns-activity-waiting = В ожидании
turns-activity-more = { $count ->
    [one] Ещё { $count } шаг
    [few] Ещё { $count } шага
    [many] Ещё { $count } шагов
   *[other] Ещё { $count } шагов
}
turns-activity-less = Показать меньше

## Its steps, and the tool calls in them

turns-steps = Шаги
turns-steps-done = Готово { $done } из { $count }
turns-waiting-steps = Шаги
turns-waiting-steps-at = Шаг { $step } / { $steps }
turns-step-tools = { $count ->
    [one] { $count } вызов инструмента
    [few] { $count } вызова инструмента
    [many] { $count } вызовов инструмента
   *[other] { $count } вызовов инструмента
}
turns-step-errors = { $count ->
    [one] { $count } ошибка
    [few] { $count } ошибки
    [many] { $count } ошибок
   *[other] { $count } ошибок
}
turns-step-running = Выполняется
turns-step-success = Успешно
turns-step-error = Ошибка
turns-step-stopped = Остановлено
turns-step-no-result = Нет результата
turns-step-said = Промежуточное сообщение
turns-step-args = Аргументы
turns-step-no-args = (Нет)

## What runs in the background

turns-background = Выполняется в фоне
turns-background-still = Ещё выполняется
turns-task-monitor = Мониторинг
turns-task-agent = Субагент
turns-task-workflow = Рабочий процесс
turns-task-shell = Оболочка
turns-task-since = уже { $time }
turns-task-stop = Остановить
turns-task-stopping = Остановка…
turns-task-stop-tip = Останавливает задачу через список задач Claude Code. Claude узнает об остановке
