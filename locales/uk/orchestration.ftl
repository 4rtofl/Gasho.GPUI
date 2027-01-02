# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Оркестрація

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Цей сеанс стане оркестратором: він доручатиме роботу сеансам інших агентів і моделей та зводитиме їхні результати докупи.
orchestration-commander-model = Модель оркестратора
orchestration-launch = Запустити з оркестрацією…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } у { $agent }
orchestration-limit-of-account = { $limit } у { $agent } ({ $account })
orchestration-limit-of-model = Ліміт { $model }
orchestration-reached = { $limit } вичерпано.
orchestration-used = { $limit } використано на { $percent }%.
orchestration-near = { $limit } майже вичерпано.
orchestration-as-reached = { $limit } було вичерпано
orchestration-as-used = { $limit } було використано на { $percent }%
orchestration-as-near = { $limit } було майже вичерпано
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Його вже скинуто.
orchestration-stays-once-usable = Цю розмову можна буде продовжити, коли доступ відновиться
orchestration-stays-after-reset = Цю розмову можна буде продовжити після скидання ліміту
orchestration-stays = Можна й далі працювати в цій розмові
orchestration-not-switched = «Не перемикати»: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Передання оркестрації
orchestration-handoff-about = Кнопка «Передати» робить вибрану модель новим оркестратором. Модель отримує відомості про виконання кроків і поточну роботу та продовжує її. Ця розмова зберігається.
orchestration-handoff-none = Зараз немає моделі, якій можна передати оркестрацію: кожна або недоступна, або майже вичерпала свій ліміт. Ця розмова зберігається.
orchestration-handoff-best = Рекомендовано
orchestration-handoff-keep = Не перемикати
orchestration-handoff-go = Передати
orchestration-handoff-going = Передання…
orchestration-handoff-failed = Не вийшло. Спробуйте ще раз.
orchestration-handoff-notice = Передання із сеансу «{ $session }»: { $says }
orchestration-rerouted = Перемкнено з { $from } на { $to }
orchestration-trust = Довіра до папки
orchestration-trust-asks = Довіритися цій папці й запустити «{ $name }»?
orchestration-trust-about = Якщо довіритися їй, Claude Code зможе читати й записувати файли в цій папці та виконувати команди. Налаштування й hooks із папки можуть спрацьовувати без вашого підтвердження. Claude Code запам’ятає ваш вибір і більше не питатиме.
orchestration-trust-changed = Застереження від Claude Code змінилися, тому папка ще не є довіреною. Перегляньте нові застереження й дайте відповідь ще раз.
orchestration-trust-refusing = «Не довіряти»: завдання не запуститься, і оркестратор про це дізнається
orchestration-trust-refuse = Не довіряти
orchestration-trust-go = Довіритися й запустити
orchestration-trust-going = Запуск…
orchestration-trust-notice = Довіра до папки для «{ $name }»: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } не встановлено
orchestration-logged-out = Не виконано вхід у { $agent }
orchestration-untold = Не вдалося перевірити стан { $agent }
orchestration-no-account = Такого підключення API немає

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } роль · { $changed }
    [few] { $count } ролі · { $changed }
    [many] { $count } ролей · { $changed }
   *[other] { $count } ролей · { $changed }
}
orchestration-value-built-in = вбудовані налаштування
orchestration-value-changed = змінено
orchestration-needs-update = Потрібне оновлення
orchestration-old-hub = Потрібен сервер Gasho (gasho-hub), який може зберігати ці налаштування. Оновіть gasho-hub, щоб змінювати їх тут.
orchestration-old-daemon = На жодному робочому сервері немає gasho-daemon, який підтримує ці налаштування. Оновіть gasho-daemon, щоб змінювати їх тут.
orchestration-not-saved-yet = Те, що показано тут, ще не збережено. Інші ваші пристрої та gasho-daemon поки що використовують попередні налаштування.
orchestration-not-kept = Не вдалося зберегти: { $why }
orchestration-discard = Відкинути зміни
orchestration-save-again = Зберегти ще раз
orchestration-reset = Скинути до типових
orchestration-reset-ask = Видалити всі налаштування оркестрації й повернути вбудовані? Додані ролі та змінені описи сильних сторін моделей теж буде видалено.
orchestration-reset-confirm = Повернути вбудовані налаштування

## Its orchestrator

orchestration-commander = Оркестратор
orchestration-commander-about = Модель, яку спершу вибрано, коли на екрані запуску ввімкнено перемикач «Оркестрація»
orchestration-commander-none = Не задано (вибирати на екрані запуску)
orchestration-own-model = Типова модель
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (підключення API)
orchestration-api-of = Підключення API для { $agent }

## Its roles

orchestration-roles = Моделі для ролей
orchestration-roles-about = Ролі — це види роботи, яку доручає оркестратор. Роль дістається першому доступному кандидату в списку, рахуючи згори. Однаково на всіх пристроях.
orchestration-role = Роль
orchestration-role-model = Модель
orchestration-role-and-model = Роль і модель
orchestration-role-own = Власна
orchestration-role-changed = Змінено
orchestration-role-no-model = Зараз немає доступних моделей
orchestration-role-others = і ще { $count }
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon читає список моделей { $agent }, коли вперше доручає йому роботу
orchestration-unread-short = Поки невідомо, чи доступна
orchestration-role-reset = Скинути цю роль
orchestration-role-delete = Видалити цю роль
orchestration-candidate-add = Додати модель…
orchestration-candidate-remove = Вилучити з кандидатів
orchestration-role-new = Додати роль
orchestration-role-new-name = Назва ролі (наприклад, «Переклад»)
orchestration-role-new-model = Модель…
orchestration-role-new-add = Додати
orchestration-role-no-name = Введіть назву ролі.
orchestration-role-there = Роль «{ $name }» уже є.
orchestration-role-pick-model = Виберіть модель для ролі.
orchestration-role-too-many = Змінених і доданих ролей разом може бути щонайбільше { $max }.

## The Effort of a role

orchestration-effort-recommended = Рекомендований
orchestration-effort-recommended-of = Рекомендований ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Фіксований
orchestration-effort-as-role = Як у ролі
orchestration-effort-fixed-about = Завжди використовується цей рівень, хоч би що вирішив оркестратор, або найближчий, якщо модель його не має.
orchestration-effort-about = Оркестратор вибирає рівень за складністю роботи.
orchestration-effort-usual-about = Зазвичай { $usual }. Оркестратор може змінити рівень відповідно до роботи.
orchestration-effort-range-about = Зазвичай { $usual }, а для складної роботи — { $hard }. Оркестратор може змінити рівень.

## What the models are good at

orchestration-models = Сильні сторони моделей
orchestration-models-about = Оркестратор читає це, коли вибирає модель для роботи. Однаково на всіх пристроях.
orchestration-models-others = Інші моделі ({ $count })
orchestration-models-none = Ще нічого не вказано
orchestration-tags = Сильні сторони (через кому)
orchestration-tags-example = Наприклад: швидкість, дослідження
orchestration-tags-too-many = Сильних сторін може бути щонайбільше { $max }.
orchestration-tag-too-long = Кожна сильна сторона може містити до { $max } символів.
orchestration-note = Нотатки
orchestration-note-example = Наприклад: добре робить рев’ю коду на Rust
orchestration-model-reset = Повернути вбудоване
orchestration-model-clear = Очистити

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Коли ліміт майже вичерпано
orchestration-limits-about = Яку частку ліміту можна використати, перш ніж робота перейде до іншої моделі, щоб не зупинитися. Доручена робота перемикається автоматично, а для оркестратора спершу потрібне ваше підтвердження. Однаково на всіх пристроях.
orchestration-limits-worker = Доручена робота
orchestration-limits-worker-about = Коли цю частку використано, робота автоматично переходить до наступного кандидата на цю роль
orchestration-limits-commander-about = Коли цю частку використано, у розмові з’являється запитання, чи передати оркестрацію іншій моделі
orchestration-limits-default = { $share }% (типово)
