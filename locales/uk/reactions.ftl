# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Автоматизації
reactions-automations-list = Усі автоматизації
reactions-automations-none = Автоматизацій немає. Щоб створити, попросіть про це в сеансі, наприклад: «Коли PR отримає рев’ю, запусти /auto-review-triage».
reactions-with-chrome = Із Chrome
reactions-with-chrome-tip = У сеансах, які вона запускає, доступний Claude in Chrome
reactions-draft = Чернетка (ще не вирішено, що й коли робити)
reactions-conditions = Умови: { $conditions }
reactions-folder-undecided = Ще не вирішено
reactions-prompt = Промпт
reactions-working-server = Де працює
reactions-last-run = Востаннє
reactions-never-ran = Ніколи

## The list of the Reactions

reactions-new = Нова Reaction
reactions-group-draft = Чернетки
reactions-group-enabled = Увімкнені
reactions-group-paused = Призупинені
reactions-enabled = Увімкнено
reactions-paused = Призупинено
reactions-none-yet = Reactions ще немає
reactions-none-yet-how = Щоб створити Reaction, виберіть емодзі й назву, а потім у її розмові вирішіть, що й коли вона робитиме.
reactions-older-daemon = На { $names } старий gasho-daemon, тож автоматизацій звідти тут не видно. Оновіть gasho-daemon, щоб бачити їх як Reactions.

## A Reaction and its conversation

reactions-not-found = Цю Reaction не знайдено. Її видалено, або її робочий сервер офлайн.
reactions-chat-preparing = Підготовка розмови…
reactions-chat-failed = Не вдалося підготувати розмову.
reactions-offline = { $server } офлайн. Коли з’єднання відновиться, розмову можна буде продовжити.
reactions-intro-draft = Вирішіть у цій розмові, що й коли робити. Наприклад, напишіть: «Коли рев’ю PR у 4rtofl/Gasho.Epic вимагає змін, запусти /auto-review-triage в його worktree».
reactions-intro = У цій розмові можна змінити подію, умови й промпт або призупинити Reaction. Після кожного запуску тут з’являється допис про те, що зроблено.
reactions-pause = Призупинити
reactions-resume = Відновити
reactions-resume-undecided = Увімкнути можна, коли вирішено, що й коли робити
reactions-run-now = Запустити зараз
reactions-run-undecided = Запустити можна, коли вирішено, що й коли робити
reactions-run-needs-pr = Ця Reaction працює у worktree гілки PR, тож без PR запустити її зараз не можна
reactions-run-needs-session = Ця Reaction працює в папці сеансу, що зупинився, тож без такого сеансу запустити її зараз не можна
reactions-edit = Змінити назву й емодзі
reactions-delete-note = Її розмову теж буде видалено.

## Its dialog

reactions-new-note = Виберіть емодзі й назву, які буде видно на бічній панелі та в списку. Що й коли робити, вирішите після створення в розмові.
reactions-edit-note = Змініть емодзі й назву, які видно на бічній панелі та в списку.
reactions-emoji = Емодзі для значка
reactions-no-emoji = Без емодзі (перші літери назви)
reactions-create = Створити
reactions-creating = Створення…
reactions-name-empty = Введіть назву.
reactions-name-long = Назва може містити до { $max } символів.
reactions-name-taken = На цьому робочому сервері вже є Reaction із такою назвою.
reactions-not-created = Не вдалося створити.
reactions-not-run = Не вдалося запустити.

## What starts it (src/automation.rs)

reactions-when-review = Коли PR у { $repo } отримує рев’ю
reactions-when-checks = Коли завершується CI для PR у { $repo }
reactions-when-comment-issue = Коли з’являється коментар до issue в { $repo }
reactions-when-comment-pr = Коли з’являється коментар до PR у { $repo }
reactions-when-comment = Коли з’являється коментар до issue чи PR у { $repo }
reactions-when-review-request = Коли надходить запит на рев’ю PR у { $repo }
reactions-when-days = Щотижня: { $days }, { $time }
reactions-when-every-day = Щодня, { $time }
reactions-when-stopped-question = Коли сеанс зупиняється із запитанням
reactions-when-stopped-ended = Коли сеанс завершує хід
reactions-when-stopped-either = Коли сеанс зупиняється із запитанням або завершує хід
reactions-when-stopped = Коли сеанс зупиняється
reactions-when-unknown = Тригер, який ця версія Gasho не може прочитати
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = Worktree гілки PR
reactions-folder-of-stopped = Папка сеансу, що зупинився

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = рев’ю від { $author }
reactions-if-approved = схвалено
reactions-if-changes-requested = потрібні зміни
reactions-if-commented = прокоментовано
reactions-if-verdict = вердикт: { $state }
reactions-if-body = текст містить «{ $body }»
reactions-if-success = перевірки пройдено
reactions-if-failure = перевірки не пройдено
reactions-if-result = результат: { $state }
reactions-if-comment-by = коментар від { $author }
reactions-requested-of = запит до { $reviewer }
reactions-requested-of-me = запит до вас
reactions-pr-of = PR від { $author }
reactions-if-session-in = сеанс у папці { $folder }
reactions-if-question = запитання містить «{ $body }»
reactions-if-last-reply = остання відповідь містить «{ $body }»
reactions-if-question-or-reply = запитання або остання відповідь містить «{ $body }»

## The event that ran it

reactions-event-review = Рев’ю
reactions-event-checks = CI завершено
reactions-event-comment = Коментар
reactions-event-review-request = Запит на рев’ю
reactions-event-question = Запитання в сеансі
reactions-event-turn-ended = Хід завершено
reactions-event-stopped = Сеанс зупинився
reactions-event-schedule = За розкладом: { $time }
reactions-event-manual = Запущено вручну
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = схвалено
reactions-verdict-changes-requested = потрібні зміни
reactions-verdict-commented = прокоментовано
reactions-result-success = пройдено
reactions-result-failure = не пройдено

## What came of a run

reactions-skipped-no-worktree = Пропущено, бо немає worktree
reactions-skipped-daily-limit = Пропущено, бо досягнуто денного ліміту
reactions-not-started = Не вдалося запустити
reactions-running = Виконується
reactions-no-reply = Без тексту відповіді
reactions-open-session = Відкрити сеанс
reactions-session-ended = Сеанс завершено

## The records of the runs

reactions-history = Історія
reactions-history-note = Що Reactions робили під час кожного запуску
reactions-filter-automations = Фільтр за назвою чи подією
reactions-filter = Фільтр за назвою чи подією
reactions-runs = { $count ->
    [one] { $count } запуск
    [few] { $count } запуски
    [many] { $count } запусків
   *[other] { $count } запусків
}
reactions-no-runs = Запусків ще не було.
reactions-runs-shown = Показано { $shown } з { $total }
reactions-runs-more = Показати ще { $count }
reactions-column-time = Час
reactions-column-automation = Автоматизація
reactions-column-event = Подія
reactions-column-result = Результат
reactions-sort-none = Сортування: типовий порядок
reactions-sort-time = Сортування: час
reactions-sort-automation = Сортування: автоматизація
reactions-sort-reaction = Сортування: Reaction
reactions-name-deleted = { $name } (видалено)
reactions-history-not-loaded = Не вдалося завантажити історію.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Подія:{ " " }
reactions-post-skipped = Пропущено
reactions-post-done = Готово
reactions-post-working = Працює…
reactions-post-no-reply = Тексту відповіді немає.
