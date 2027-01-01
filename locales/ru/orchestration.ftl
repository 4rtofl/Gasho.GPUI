# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Оркестрация

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Этот сеанс станет оркестратором: он будет поручать работу сеансам других агентов и моделей и сводить их результаты воедино.
orchestration-commander-model = Модель оркестратора
orchestration-launch = Запустить с оркестрацией…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } в { $agent }
orchestration-limit-of-account = { $limit } в { $agent } ({ $account })
orchestration-limit-of-model = Лимит { $model }
orchestration-reached = { $limit } исчерпан.
orchestration-used = { $limit } использован на { $percent }%.
orchestration-near = { $limit } почти исчерпан.
orchestration-as-reached = { $limit } был исчерпан
orchestration-as-used = { $limit } был использован на { $percent }%
orchestration-as-near = { $limit } был почти исчерпан
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Он уже сброшен.
orchestration-stays-once-usable = Эту беседу можно будет продолжить, когда доступ восстановится
orchestration-stays-after-reset = Эту беседу можно будет продолжить после сброса лимита
orchestration-stays = Можно и дальше работать в этой беседе
orchestration-not-switched = «Не переключать»: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Передача оркестрации
orchestration-handoff-about = Кнопка «Передать» делает выбранную модель новым оркестратором. Модель получает сведения о ходе шагов и текущую работу и продолжает её. Эта беседа сохраняется.
orchestration-handoff-none = Сейчас нет модели, которой можно передать оркестрацию: каждая либо недоступна, либо почти исчерпала свой лимит. Эта беседа сохраняется.
orchestration-handoff-best = Рекомендуется
orchestration-handoff-keep = Не переключать
orchestration-handoff-go = Передать
orchestration-handoff-going = Передача…
orchestration-handoff-failed = Не получилось. Попробуйте ещё раз.
orchestration-handoff-notice = Передача из сеанса «{ $session }»: { $says }
orchestration-rerouted = Переключено с { $from } на { $to }
orchestration-trust = Доверие к папке
orchestration-trust-asks = Доверять этой папке и запустить «{ $name }»?
orchestration-trust-about = Если отметить папку как доверенную, Claude Code сможет читать и изменять в ней файлы и выполнять команды. Настройки и хуки из папки могут срабатывать без вашего подтверждения. Claude Code запомнит ваш выбор и больше не будет спрашивать.
orchestration-trust-changed = Предупреждения от Claude Code изменились, поэтому папка пока не отмечена как доверенная. Проверьте новые предупреждения и ответьте ещё раз.
orchestration-trust-refusing = «Не доверять»: задача не запустится, и оркестратор узнает об этом
orchestration-trust-refuse = Не доверять
orchestration-trust-go = Доверять и запустить
orchestration-trust-going = Запуск…
orchestration-trust-notice = Доверие к папке для «{ $name }»: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } не установлен
orchestration-logged-out = Не выполнен вход в { $agent }
orchestration-untold = Не удалось проверить состояние { $agent }
orchestration-no-account = Такого API-подключения нет

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } роль · { $changed }
    [few] { $count } роли · { $changed }
    [many] { $count } ролей · { $changed }
   *[other] { $count } ролей · { $changed }
}
orchestration-value-built-in = встроенные настройки
orchestration-value-changed = изменено
orchestration-needs-update = Требуется обновление
orchestration-old-hub = Нужен сервер Gasho (gasho-hub), который умеет хранить эти настройки. Обновите gasho-hub, чтобы менять их здесь.
orchestration-old-daemon = Ни на одном рабочем сервере нет gasho-daemon, который поддерживает эти настройки. Обновите gasho-daemon, чтобы менять их здесь.
orchestration-not-saved-yet = То, что показано здесь, ещё не сохранено. Другие ваши устройства и gasho-daemon пока используют прежние настройки.
orchestration-not-kept = Не удалось сохранить: { $why }
orchestration-discard = Отбросить изменения
orchestration-save-again = Сохранить ещё раз
orchestration-reset = Сбросить настройки
orchestration-reset-ask = Удалить все настройки оркестрации и вернуть встроенные? Добавленные роли и изменённые описания сильных сторон моделей тоже будут удалены.
orchestration-reset-confirm = Вернуть встроенные настройки

## Its orchestrator

orchestration-commander = Оркестратор
orchestration-commander-about = Модель, которая выбрана изначально, когда на экране запуска включена «Оркестрация»
orchestration-commander-none = Не задана (выбирать на экране запуска)
orchestration-own-model = Модель по умолчанию
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (API-подключение)
orchestration-api-of = API-подключение для { $agent }

## Its roles

orchestration-roles = Модели для ролей
orchestration-roles-about = Роли — это виды работы, которую поручает оркестратор. Роль достаётся первому доступному кандидату в списке, считая сверху. Одинаково на всех устройствах.
orchestration-role = Роль
orchestration-role-model = Модель
orchestration-role-and-model = Роль и модель
orchestration-role-own = Своя
orchestration-role-changed = Изменено
orchestration-role-no-model = Сейчас нет доступных моделей
orchestration-role-others = и ещё { $count }
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon читает список моделей { $agent }, когда впервые поручает ему работу
orchestration-unread-short = Пока неизвестно, доступна ли
orchestration-role-reset = Сбросить эту роль
orchestration-role-delete = Удалить эту роль
orchestration-candidate-add = Добавить модель…
orchestration-candidate-remove = Убрать из кандидатов
orchestration-role-new = Добавить роль
orchestration-role-new-name = Название роли (например, «Перевод»)
orchestration-role-new-model = Модель…
orchestration-role-new-add = Добавить
orchestration-role-no-name = Введите название роли.
orchestration-role-there = Роль «{ $name }» уже есть.
orchestration-role-pick-model = Выберите модель для роли.
orchestration-role-too-many = Изменённых и добавленных ролей в сумме может быть не больше { $max }.

## The Effort of a role

orchestration-effort-recommended = Рекомендуемый
orchestration-effort-recommended-of = Рекомендуемый ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Фиксированный
orchestration-effort-as-role = Как у роли
orchestration-effort-fixed-about = Всегда используется этот уровень, что бы ни решил оркестратор, или ближайший, если у модели такого нет.
orchestration-effort-about = Оркестратор выбирает уровень по сложности работы.
orchestration-effort-usual-about = Обычно { $usual }. Оркестратор может изменить уровень под конкретную работу.
orchestration-effort-range-about = Обычно { $usual }, а для сложной работы — { $hard }. Оркестратор может изменить уровень.

## What the models are good at

orchestration-models = Сильные стороны моделей
orchestration-models-about = Оркестратор читает это, когда выбирает модель для работы. Одинаково на всех устройствах.
orchestration-models-others = Другие модели ({ $count })
orchestration-models-none = Пока ничего не указано
orchestration-tags = Сильные стороны (через запятую)
orchestration-tags-example = Например: скорость, исследования
orchestration-tags-too-many = Сильных сторон может быть не больше { $max }.
orchestration-tag-too-long = Каждая сильная сторона может содержать не больше { $max } символов.
orchestration-note = Заметки
orchestration-note-example = Например: хорошо делает ревью кода на Rust
orchestration-model-reset = Вернуть встроенное
orchestration-model-clear = Очистить

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Когда лимит на исходе
orchestration-limits-about = Какую долю лимита можно израсходовать, прежде чем работа перейдёт к другой модели, чтобы не остановиться. Порученная работа переключается автоматически, а для оркестратора сначала запрашивается ваше подтверждение. Одинаково на всех устройствах.
orchestration-limits-worker = Порученная работа
orchestration-limits-worker-about = Когда израсходована эта доля, работа автоматически переходит к следующему кандидату на эту роль
orchestration-limits-commander-about = Когда израсходована эта доля, в беседе появляется вопрос, передать ли оркестрацию другой модели
orchestration-limits-default = { $share }% (по умолчанию)
