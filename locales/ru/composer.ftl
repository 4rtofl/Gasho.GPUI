# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Стандартно ({ $model })
composer-model-default-note = Модель Claude Code по умолчанию (рекомендуется)
composer-model-default-note-checked = Модель Claude Code по умолчанию (рекомендуется; проверено { $ago })
composer-model-opus-note = Для сложной работы и повседневных задач
composer-model-fable-note = Для самых трудных задач
composer-model-sonnet-note = Эффективна в простых задачах
composer-model-haiku-note = Быстрее всех отвечает на короткие вопросы
composer-model-now = Текущая модель
composer-model-now-note = Модель, которую этот сеанс использует сейчас
composer-model-api-note = Модель API-подключения (сменить нельзя)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Другие модели
composer-now = Сейчас
composer-tool-on-now = Включено
composer-switches-on-send = Сменится при отправке
composer-switches-on-send-to = При отправке сменится на { $names }
composer-effort-low = Главное — скорость
composer-effort-medium = Обычный уровень
composer-effort-high = Думает тщательно
composer-effort-xhigh = Думает ещё тщательнее
composer-effort-max = Думает максимально тщательно
composer-effort-and-ultracode = Effort и Ultracode
composer-tools-heading = Инструменты
composer-tools-both = Ultracode и Fast
composer-ultracode-note = Каждую задачу выполняют несколько агентов (только в этом сеансе)
composer-fast-note = Ускоряет вывод (только в этом сеансе, расходует кредиты)

## The message box

composer-placeholder = Напишите промпт для агента…
composer-chat-placeholder = Напишите сообщение…
composer-read-only = Из Gasho писать в этот сеанс нельзя
composer-shell = Оболочка
composer-send = Отправить
composer-send-run = Выполнить
composer-send-schedule = Запланировать
composer-send-stop = Остановить (Esc)
composer-session-starting = Ожидание запуска сеанса…
composer-session-ended = Этот сеанс завершён

## The line under the message box

composer-hint-send = { $keys } — отправить
composer-hint-run = { $keys } — выполнить команду оболочки
composer-hint-break = { $keys } — новая строка
composer-hint-not-started-here = Сеанс запущен не из Gasho, поэтому отправлять в него нельзя
composer-not-sent = Не удалось отправить. Текст возвращён в поле ввода.
composer-too-long = Сообщение слишком длинное
composer-waiting-to-send = { $count ->
    [one] В очереди { $count } сообщение. Оно будет отправлено, когда работа закончится.
    [few] В очереди { $count } сообщения. Они будут отправлены по порядку, когда работа закончится.
    [many] В очереди { $count } сообщений. Они будут отправлены по порядку, когда работа закончится.
   *[other] В очереди { $count } сообщений. Они будут отправлены по порядку, когда работа закончится.
}
composer-question-not-arrived = Этот вопрос не дошёл до Gasho, поэтому ответьте в терминале или официальном приложении. (Так бывает, если во время вопроса gasho-daemon перезапустился, истекло время ожидания или сеанс запущен до обновления.)
composer-waiting-elsewhere = Сеанс ждёт вас. Ответьте в терминале или официальном приложении.
composer-unsent-put-back = Вернуть в поле ввода
composer-unsent-put-back-of = Вернуть в поле ввода (осталось { $count })
composer-unsent-dismiss = Закрыть

## Attachments (src/attachment.rs)

composer-attach = Прикрепить файлы
composer-plus-tip = Прикрепить файлы и другое
composer-drop = Отпустите, чтобы прикрепить
composer-attach-not-to-shell = К команде оболочки нельзя прикрепить файлы
composer-attach-shell = К команде оболочки нельзя прикрепить файлы.
composer-attach-shell-remove = К команде оболочки нельзя прикрепить файлы. Уберите вложения.
composer-attach-too-many = { $count ->
    [one] Можно прикрепить не больше { $count } файла
    [few] Можно прикрепить не больше { $count } файлов
    [many] Можно прикрепить не больше { $count } файлов
   *[other] Можно прикрепить не больше { $count } файлов
}
composer-attach-too-large = { $name } больше { $size } МБ
composer-attach-too-large-together = Общий размер вложений — не больше { $size } МБ
composer-attach-too-large-to-send = Общий размер вложений — не больше { $size } МБ.
composer-attach-unreadable = Не удалось прочитать { $name }: { $error }
composer-attach-folder = Нельзя прикрепить { $name }: это папка
composer-attach-not-a-file = Нельзя прикрепить { $name }: это не обычный файл
composer-attach-problems = { $first } (и ещё { $count })

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] Отправлен { $count } промпт
    [few] Отправлено { $count } промпта
    [many] Отправлено { $count } промптов
   *[other] Отправлено { $count } промптов
}
composer-waiting-cancel = Отменить
composer-waiting-sending = Отправка…
composer-waiting-until-done = Будет отправлен, когда работа закончится
composer-waiting-until-done-turn = Будет отправлен, когда работа закончится · станет ходом { $turn }
composer-waiting-for-step = Дойдёт после текущего шага · отменить нельзя
composer-waiting-for-answer = Дойдёт, когда вы ответите на запрос
composer-waiting-to-join = Присоединится к работе над предыдущим промптом

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Запланировать сообщение
composer-schedule-at = { $date } в { $hour }:{ $minute }
composer-schedule-sends = Отправка { $time }
composer-schedule-failed = Сообщение на { $time } не отправлено
composer-schedule-change = Изменить
composer-schedule-cancel = Отменить
composer-schedule-dismiss = Скрыть
composer-schedule-clear = Не планировать
composer-schedule-no-files = Сообщение с вложениями нельзя запланировать. Уберите вложения или не планируйте отправку.
composer-schedule-past = Время отправки уже прошло. Выберите другое.
composer-schedule-not-kept = Не удалось запланировать.
composer-schedule-not-kept-why = Не удалось запланировать: { $error }
composer-schedule-not-canceled = Не удалось отменить.
composer-schedule-not-canceled-why = Не удалось отменить: { $error }
composer-schedule-heading = Запланировать сообщение
composer-schedule-edit-heading = Изменить время отправки
composer-schedule-note = gasho-daemon отправит его в этот сеанс в выбранное время, даже если Gasho закрыт.
composer-schedule-time = Время
composer-schedule-pick-later = Нельзя выбрать прошедшее время.
composer-schedule-confirm = Подтвердить
composer-schedule-not-changed = Не удалось изменить время.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Ход { $turn } · { $heading }
composer-next-if-stopped = Если остановить без ответа, следующим станет первый из отправленных промптов
composer-next-if-denied = Если отклонить, следующим станет первый из отправленных промптов
composer-write-instead = Написать промпт

## A permission request

composer-permission-heading = Запрос разрешения
composer-permission-input = Входные данные
composer-permission-allow = Разрешить
composer-permission-always = Разрешать всегда ({ $what })
composer-permission-always-tip = Дальше разрешать без запроса: { $what }
composer-permission-deny = Отклонить
composer-permission-deny-claude = Claude остановит работу и будет ждать следующего промпта
composer-permission-deny-agent = { $agent } получит ваш отказ и ответит с его учётом
composer-permission-old-daemon = Ответить из Gasho нельзя: gasho-daemon на этом рабочем сервере слишком старый. Ответьте в терминале или официальном приложении.

## A question

composer-question-from = Вопрос от { $agent }
composer-question-many = Можно выбрать несколько
composer-question-as-message = На этот вопрос нельзя ответить прямо из Gasho. Когда вы ответите, вопрос в терминале закроется, а ваш ответ уйдёт в Claude следующим сообщением.
composer-question-answered = Отвечено: { $answered } из { $total }
composer-question-sent = Отправлено
composer-question-answer = Ответить
composer-question-answer-all = Ответьте на все вопросы
composer-question-stop = Остановить без ответа
composer-question-stop-claude = Останавливает Claude без ответа на вопрос. Claude будет ждать следующего промпта.
composer-question-stop-agent = Возвращает управление агенту { $agent } без ответа
composer-question-bubble = ✋ Вопрос

## A question to answer in the terminal

composer-terminal-badge = Ответ в терминале
composer-terminal-expired = Время ожидания ответа истекло, и ответить из Gasho уже нельзя. Ответьте в терминале.
composer-terminal-undelivered = Этот вопрос не дошёл до Gasho, поэтому ответить отсюда нельзя. Ответьте в терминале.
composer-terminal-unanswerable = Ответить на этот вопрос из Gasho больше нельзя. Ответьте в терминале.
composer-terminal-attach = Выполните эту команду на рабочем сервере, чтобы открыть терминал этого сеанса (выход — Ctrl+]).
composer-terminal-list = Выполните эту команду на рабочем сервере, чтобы увидеть список терминалов сеансов.
composer-terminal-pick = Найдите в списке имя для папки этого сеанса ({ $folder }) и откройте его командой { $command } (выход — Ctrl+]).
composer-terminal-pick-command = gasho-daemon attach <имя>
composer-open-official-app = Открыть в официальном приложении

## A plan to approve

composer-plan-heading = Одобрение плана
composer-plan-question = План от { $agent } готов. Работать по нему?
composer-plan-auto = Да, в режиме auto
composer-plan-edits = Да, и одобрять каждую правку
composer-plan-edits-tip = Запрашивает разрешение при каждом изменении файла
composer-plan-revise = Сказать, что изменить
composer-plan-send = Отправить
composer-plan-stop = Остановить
composer-plan-stop-tip = Останавливает Claude без одобрения плана. Claude будет ждать следующего промпта.

## The work running in the background

composer-background-heading = Выполняется в фоне
composer-background-show = Показать, что выполняется в фоне
composer-background-hide = Скрыть, что выполняется в фоне
composer-background-stop = Остановить
composer-background-stop-tip = Останавливает задачу через список задач Claude Code. Claude узнает об остановке.
composer-background-stop-all = Остановить все
composer-background-stop-all-tip = Останавливает всё, что выполняется в фоне
composer-background-stopping = Остановка…

## A paused session coming back

composer-resuming = Возобновление { $agent }.
composer-not-resumed = Не удалось возобновить: { $error }
composer-resume-again = Повторить
