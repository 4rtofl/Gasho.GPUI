# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Автоматизации
reactions-automations-list = Все автоматизации
reactions-automations-none = Автоматизаций нет. Чтобы создать автоматизацию, попросите об этом в сеансе, например: «Когда PR получит ревью, запусти /auto-review-triage».
reactions-with-chrome = С Chrome
reactions-with-chrome-tip = В запускаемых сеансах доступен Claude in Chrome
reactions-draft = Черновик (что и когда делать, ещё не решено)
reactions-conditions = Условия: { $conditions }
reactions-folder-undecided = Ещё не решено
reactions-prompt = Промпт
reactions-working-server = Где работает
reactions-last-run = Запуск
reactions-never-ran = Не было

## The list of the Reactions

reactions-new = Новая Reaction
reactions-group-draft = Черновики
reactions-group-enabled = Активные
reactions-group-paused = Приостановленные
reactions-enabled = Активна
reactions-paused = Приостановлена
reactions-none-yet = Reactions пока нет
reactions-none-yet-how = Выберите эмодзи и имя, чтобы создать Reaction, а потом в её беседе решите, что и когда она будет делать.
reactions-older-daemon = На { $names } устарел gasho-daemon, поэтому автоматизации оттуда здесь не показаны. Обновите его, чтобы увидеть их как Reactions.

## A Reaction and its conversation

reactions-not-found = Эта Reaction не найдена. Она удалена, или её рабочий сервер не в сети.
reactions-chat-preparing = Подготовка беседы…
reactions-chat-failed = Не удалось подготовить беседу.
reactions-offline = { $server } не в сети. Когда подключение восстановится, беседу можно будет продолжить.
reactions-intro-draft = Решите в этой беседе, что и когда она будет делать. Например, напишите: «Когда в ревью PR из 4rtofl/Gasho.Epic запросят изменения, запусти /auto-review-triage в его worktree».
reactions-intro = В этой беседе можно изменить событие, условия и промпт или приостановить Reaction. После каждого запуска здесь появляется его результат.
reactions-pause = Приостановить
reactions-resume = Возобновить
reactions-resume-undecided = Включить можно будет, когда будет решено, что и когда делать
reactions-run-now = Запустить сейчас
reactions-run-undecided = Запустить можно будет, когда будет решено, что и когда делать
reactions-run-needs-pr = Эта Reaction работает в worktree ветки PR, поэтому без PR её нельзя запустить сейчас
reactions-run-needs-session = Эта Reaction работает в папке остановившегося сеанса, поэтому без такого сеанса её нельзя запустить сейчас
reactions-edit = Изменить имя и эмодзи
reactions-delete-note = Беседа тоже удалится.

## Its dialog

reactions-new-note = Выберите эмодзи и имя для боковой панели и списка. Что и когда делать, вы решите потом в беседе.
reactions-edit-note = Измените эмодзи и имя для боковой панели и списка.
reactions-emoji = Эмодзи для значка
reactions-no-emoji = Без эмодзи (первые буквы имени)
reactions-create = Создать
reactions-creating = Создание…
reactions-name-empty = Введите имя.
reactions-name-long = Имя может содержать не больше { $max } символов.
reactions-name-taken = На этом рабочем сервере уже есть Reaction с таким именем.
reactions-not-created = Не удалось создать.
reactions-not-run = Не удалось запустить.

## What starts it (src/automation.rs)

reactions-when-review = Когда PR в { $repo } получает ревью
reactions-when-checks = Когда завершается CI для PR в { $repo }
reactions-when-comment-issue = Когда появляется комментарий к issue в { $repo }
reactions-when-comment-pr = Когда появляется комментарий к PR в { $repo }
reactions-when-comment = Когда появляется комментарий к issue или PR в { $repo }
reactions-when-review-request = Когда запрашивают ревью PR в { $repo }
reactions-when-days = По { $days } в { $time }
reactions-when-every-day = Каждый день в { $time }
reactions-when-stopped-question = Когда сеанс останавливается с вопросом
reactions-when-stopped-ended = Когда сеанс завершает ход
reactions-when-stopped-either = Когда сеанс останавливается с вопросом или завершает ход
reactions-when-stopped = Когда сеанс останавливается
reactions-when-unknown = Триггер, который эта версия Gasho не понимает
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = Worktree ветки PR
reactions-folder-of-stopped = Папка остановившегося сеанса

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = ревью от { $author }
reactions-if-approved = одобрено
reactions-if-changes-requested = запрошены изменения
reactions-if-commented = оставлен комментарий
reactions-if-verdict = решение: { $state }
reactions-if-body = в тексте есть «{ $body }»
reactions-if-success = проверки пройдены
reactions-if-failure = проверки не пройдены
reactions-if-result = результат: { $state }
reactions-if-comment-by = комментарий от { $author }
reactions-requested-of = запрошено у { $reviewer }
reactions-requested-of-me = запрошено у вас
reactions-pr-of = PR от { $author }
reactions-if-session-in = сеанс в папке { $folder }
reactions-if-question = в вопросе есть «{ $body }»
reactions-if-last-reply = в последнем ответе есть «{ $body }»
reactions-if-question-or-reply = в вопросе или последнем ответе есть «{ $body }»

## The event that ran it

reactions-event-review = Ревью
reactions-event-checks = CI завершён
reactions-event-comment = Комментарий
reactions-event-review-request = Запрос ревью
reactions-event-question = Вопрос в сеансе
reactions-event-turn-ended = Ход завершён
reactions-event-stopped = Сеанс остановился
reactions-event-schedule = По расписанию: { $time }
reactions-event-manual = Запуск вручную
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = одобрено
reactions-verdict-changes-requested = запрошены изменения
reactions-verdict-commented = оставлен комментарий
reactions-result-success = успешно
reactions-result-failure = неудачно

## What came of a run

reactions-skipped-no-worktree = Пропущено: нет worktree
reactions-skipped-daily-limit = Пропущено: достигнут дневной лимит
reactions-not-started = Не удалось запустить
reactions-running = Выполняется
reactions-no-reply = Нет текста ответа
reactions-open-session = Открыть сеанс
reactions-session-ended = Сеанс завершён

## The records of the runs

reactions-history = История
reactions-history-note = Что Reactions делали при каждом запуске
reactions-filter-automations = Фильтр по имени или событию
reactions-filter = Фильтр по имени или событию
reactions-runs = { $count ->
    [one] { $count } запуск
    [few] { $count } запуска
    [many] { $count } запусков
   *[other] { $count } запусков
}
reactions-no-runs = Запусков пока не было.
reactions-runs-shown = Показано { $shown } из { $total }
reactions-runs-more = Показать ещё { $count }
reactions-column-time = Время
reactions-column-automation = Имя
reactions-column-event = Событие
reactions-column-result = Результат
reactions-sort-none = Сортировка: по умолчанию
reactions-sort-time = Сортировка: время
reactions-sort-automation = Сортировка: имя
reactions-sort-reaction = Сортировка: Reaction
reactions-name-deleted = { $name } (удалена)
reactions-history-not-loaded = Не удалось загрузить историю.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Событие:{ " " }
reactions-post-skipped = Пропущено
reactions-post-done = Готово
reactions-post-working = Работает…
reactions-post-no-reply = Нет текста ответа.
