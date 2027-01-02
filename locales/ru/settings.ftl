# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Настройки
settings-none-found = Подходящих настроек нет.
settings-agents-heading = По умолчанию для новых сеансов
settings-agents = Агенты

## 一般

settings-general = Общие
settings-general-value-on = Отправка по Ctrl+Enter: вкл.
settings-general-value-off = Отправка по Ctrl+Enter: выкл.
settings-general-words = отправка отправлять по Ctrl+Enter новая строка перенос Enter

settings-ctrl-enter-send = Отправлять по Ctrl+Enter
settings-ctrl-enter-send-description = Если включено, Enter в поле ввода начинает новую строку, а Ctrl+Enter (⌘+Enter в macOS) отправляет. Если выключено, Enter отправляет, а Shift+Enter начинает новую строку. Действует только на этом устройстве.
settings-ctrl-enter-send-not-saved = Не удалось сохранить способ отправки. { $error }

## 表示

settings-display = Отображение
settings-display-value = Текст беседы { $size }px
settings-display-words = текст беседы размер шрифт образец сбросить по умолчанию

settings-theme = Тема
settings-theme-description = Цвета всего экрана. Пока вы не выберете тему, используются цвета включённого плагина темы. Действует только на этом устройстве.
settings-theme-gasho = Gasho (по умолчанию)
settings-theme-light = Светлая
settings-theme-not-saved = Не удалось сохранить тему. { $error }
settings-theme-plugin-note = Тему можно выбрать в настройках, в разделе «Отображение».
settings-theme-words = тема цветовая схема цвета оформление

settings-island-header = Показывать верхнюю панель как Dynamic Island
settings-island-header-description = Верхняя панель на экране сеанса парит над беседой как Dynamic Island. Обычно она свёрнута и раскрывается при наведении указателя. Действует только на этом устройстве.
settings-island-header-not-saved = Не удалось сохранить настройку верхней панели. { $error }

settings-text-size = Размер текста беседы
settings-text-size-description = Текст беседы на экране сеанса. Поле ввода не меняется. Действует только на этом устройстве.
settings-text-size-description-plugins = Текст беседы на экране сеанса и текст на экранах плагинов. Поле ввода и кнопки не меняются. Действует только на этом устройстве.
settings-text-size-standard = { " " }(по умолчанию)
settings-text-size-reset = Сбросить
settings-text-size-smaller = Меньше
settings-text-size-larger = Больше
settings-text-size-sample = Образец
settings-text-size-not-saved = Не удалось сохранить размер текста. { $error }

settings-sample-request = Кнопка входа иногда не нажимается. Найди причину и исправь
settings-sample-cause = Причина была в условии, которое отключает кнопку. Адрес почты с **пробелами** в начале или в конце считался неверным.
settings-sample-trimmed = Теперь пробелы в начале и в конце адреса убираются до проверки
settings-sample-tested = Добавлен тест для `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Подробнее: { $title }

## 通知

settings-notifications = Уведомления
settings-notifications-on = { $count ->
    [one] Вкл. · { $count } вид
    [few] Вкл. · { $count } вида
    [many] Вкл. · { $count } видов
   *[other] Вкл. · { $count } видов
}
settings-notifications-off = Выкл.
settings-notifications-words = колокольчик уведомления на рабочем столе уведомлять на этом устройстве уведомления на главной готово ждёт вас готов к вводу ошибка

settings-notify = Уведомлять на этом устройстве
settings-notify-description = Пока Gasho работает, системные уведомления показывают только имя сеанса и вид уведомления, но не содержимое беседы. Пока Gasho на переднем плане, это устройство не получает уведомлений. Действует только на этом устройстве.
settings-notify-choose = Включите, чтобы выбрать, о чём уведомлять.
settings-notify-not-saved = Не удалось сохранить настройки уведомлений. { $error }
settings-notify-not-shown = Не удалось показать уведомление на этом устройстве: { $why }

settings-home-notify = Уведомления на главной
settings-home-notify-description = Виды уведомлений в списке на главной, в числе рядом с пунктом «Главная» и на колокольчиках в боковой панели и на вкладках. Уведомления отключённых видов тоже сохраняются. Какие из них приходят на это устройство, определяет настройка «Уведомлять на этом устройстве». Одинаково на всех устройствах.

settings-notify-done = Готово
settings-notify-done-note = Когда агент закончит ответ
settings-notify-permission = Ждёт вас
settings-notify-permission-note = Когда ответа ждёт запрос разрешения, вопрос или план
settings-notify-idle = Готов к вводу
settings-notify-idle-note = Когда после ответа какое-то время нет ввода
settings-notify-error = Ошибка
settings-notify-error-note = Когда сеанс останавливается из-за ошибки

## The agents' defaults

settings-agent-default = { $agent }: по умолчанию
settings-no-effort = Без Effort
settings-claude-words = агент по умолчанию модель по умолчанию Effort по умолчанию Opus Fable Sonnet Haiku
settings-agent-words = агент по умолчанию модель Effort
settings-qwen-words = агент по умолчанию модель Effort без размышлений
settings-defaults-words = агент по умолчанию модель Effort цены

settings-default-agent = Агент по умолчанию
settings-default-agent-claude = «+» запускает Claude Code. Выключается, если сделать агентом по умолчанию другого. Одинаково на всех устройствах.
settings-default-agent-other = «+» запускает { $agent }, а на рабочем сервере, где { $agent } недоступен, — Claude Code. Выключите, чтобы вернуться к Claude Code. Одинаково на всех устройствах.
settings-defaults-agent = Агент по умолчанию
settings-defaults-agent-description = Агент, которого запускает «+». На рабочем сервере, где выбранный агент недоступен, запускается Claude Code. Одинаково на всех устройствах.
settings-defaults-claude-description = Модель и Effort для новых сеансов Claude Code, запущенных в приложении, плагином или через gasho-daemon session launch. Если у модели нет такого Effort, сеанс запустится с ближайшим из доступных. После запуска модель и Effort сеанса можно сменить в поле ввода. Не действует, когда сеанс открывают снова или создают его форк. Одинаково на всех устройствах.
settings-defaults-pick-model = Выбор модели
settings-defaults-models = Модели { $agent }
settings-defaults-price = Ввод ${ $input } · вывод ${ $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Модель для новых сеансов Claude Code, запущенных в приложении, плагином или через gasho-daemon session launch. После запуска модель сеанса можно сменить в поле ввода. Не действует, когда сеанс открывают снова или создают его форк. Одинаково на всех устройствах.
settings-claude-effort-description = Effort для новых сеансов Claude Code. Если у модели такого нет, сеанс запустится с ближайшим из доступных. Не действует, когда сеанс открывают снова или создают его форк. Одинаково на всех устройствах.
settings-agent-model-description = Модель и Effort для новых сеансов { $agent }, запущенных в приложении, плагином или через gasho-daemon session launch. Если модели или Effort нет в { $agent } на рабочем сервере, сеанс запустится без них, и об этом будет сообщение на экране. Не действует, когда сеанс открывают снова или создают его форк. Одинаково на всех устройствах.
settings-agent-model-description-near = Модель и Effort для новых сеансов { $agent }, запущенных в приложении, плагином или через gasho-daemon session launch. Если в { $agent } на рабочем сервере нет этой модели, сеанс запустится без неё. Если у модели нет такого Effort, используется ближайший. В обоих случаях об этом будет сообщение на экране. Не действует, когда сеанс открывают снова или создают его форк. Одинаково на всех устройствах.

settings-model-own = Как настроено в { $agent } на рабочем сервере
settings-model-not-listed = Нет в списке
settings-model-not-anywhere = Нет в списке ни на одном рабочем сервере
settings-model-not-on-pro = Недоступно на тарифе Pro
settings-more-models = Другие модели
settings-no-fable-on-pro = На рабочем сервере с тарифом Pro нельзя использовать Fable. Даже если Fable — модель по умолчанию, сеансы там запускаются с моделью Claude Code по умолчанию.
settings-no-models-yet = Откройте сеанс { $agent }, и здесь можно будет выбрать модель из списка { $agent }.

settings-claude-effort-own = Запускается как настроено в Claude Code на рабочем сервере (effortLevel).
settings-agent-effort-own = Запускается как настроено в { $agent }.
settings-model-without-effort = У { $model } нет уровней Effort.
settings-effort-none = Без размышлений
settings-effort-none-note = Отвечает без размышлений
settings-effort-minimal-note = Отвечает почти без размышлений
settings-effort-ultra-note = Думает дольше всего и сам делит работу на части

settings-default-model-gone = Модели по умолчанию «{ $model }» нет в списке { $agent } ни на одном рабочем сервере. Сеансы запускаются с собственной моделью { $agent } по умолчанию.
settings-default-effort-without = У { $model } нет уровней Effort. Сеансы запускаются без Effort по умолчанию «{ $effort }».
settings-default-effort-near = У { $model } нет Effort по умолчанию «{ $effort }». Сеансы запускаются с ближайшим доступным.
settings-default-effort-not-on-model = Effort по умолчанию «{ $effort }» нельзя использовать с { $model }. Сеансы запускаются с собственным Effort { $agent } по умолчанию.
settings-default-effort-not-on-any = Effort по умолчанию «{ $effort }» нельзя использовать ни с одной моделью { $agent }. Сеансы запускаются с собственным Effort { $agent } по умолчанию.

## サイドバー

settings-sidebar = Боковая панель
settings-sidebar-value-no-headings = Нет разделов worktree
settings-sidebar-value-headings = { $count ->
    [one] { $count } раздел worktree
    [few] { $count } раздела worktree
    [many] { $count } разделов worktree
   *[other] { $count } разделов worktree
}
settings-sidebar-value-items = { $count ->
    [one] { $count } пункт · скрыто: { $hidden }
    [few] { $count } пункта · скрыто: { $hidden }
    [many] { $count } пунктов · скрыто: { $hidden }
   *[other] { $count } пунктов · скрыто: { $hidden }
}
settings-sidebar-words = разделы worktree свои статусы пункты боковой панели изменить порядок ещё инструменты вернуть исходный порядок

settings-item-look = Вид пунктов боковой панели
settings-item-look-description = Как показывать пункты в верхней части боковой панели, от «Главная» до «Настройки». Действует только на этом устройстве.
settings-item-look-names = С названиями
settings-item-look-standard = (по умолчанию)
settings-item-look-tiles = Только значки
settings-item-look-not-saved = Не удалось сохранить вид пунктов боковой панели. { $error }
settings-item-look-words = вид пунктов боковой панели с названиями только значки плитки

settings-items = Пункты боковой панели
settings-items-description = Меняйте порядок перетаскиванием или кнопками ↑↓. Выключите пункт, добавленный плагином, чтобы скрыть его из боковой панели; его можно будет открыть через «Ещё инструменты» над пунктом «Настройки». Одинаково на всех устройствах.
settings-items-reset = Вернуть исходный порядок
settings-items-drag = Перетащите, чтобы изменить порядок
settings-items-show = Показывать «{ $item }» в боковой панели
settings-items-of-gasho = Часть Gasho
settings-items-of-plugin = Плагин { $plugin }
settings-items-of-plugin-hidden = Плагин { $plugin } · В «Ещё инструменты»
settings-items-more = Ещё инструменты
settings-items-more-holds = { $count ->
    [one] Содержит { $count } скрытый пункт. Всегда над пунктом «Настройки»
    [few] Содержит { $count } скрытых пункта. Всегда над пунктом «Настройки»
    [many] Содержит { $count } скрытых пунктов. Всегда над пунктом «Настройки»
   *[other] Содержит { $count } скрытых пунктов. Всегда над пунктом «Настройки»
}
settings-items-more-empty = Появляется, только если есть скрытые пункты
settings-items-last = Всегда в конце

settings-headings = Разделы worktree
settings-headings-description = Разделы для группировки worktree «Свои статусы» в боковой панели. Чтобы увидеть их в этом порядке, откройте меню ▤ списка worktree в боковой панели и выберите группировку «Свои статусы». Перетащите worktree на раздел, чтобы поместить его туда. Worktree без раздела и те, чей раздел удалён, собраны в конце, в разделе «Другое». Разделы и worktree в них одинаковы на всех устройствах.
settings-headings-count = { $count ->
    [one] { $count } раздел
    [few] { $count } раздела
    [many] { $count } разделов
   *[other] { $count } разделов
}
settings-headings-none = Разделов пока нет. Все worktree собраны в разделе «Другое».
settings-headings-add = Добавить раздел
settings-headings-delete = Удалить
settings-headings-too-long = Название раздела может содержать не больше { $max } символов.
settings-move-up = Переместить вверх
settings-move-down = Переместить вниз

## プラグイン

settings-plugins = Плагины
settings-plugins-words = настройки плагинов
settings-orchestration-words = оркестратор роли модели для ролей кандидаты Effort добавить роль лимит на исходе лимиты сильные стороны моделей сбросить настройки

## バージョン

settings-versions = Версии
settings-versions-words = версии gasho-hub gasho-daemon gasho-gpui API плагинов копировать обновить
settings-versions-hub = Сервер Gasho (gasho-hub)
settings-versions-build = Сборка приложения
settings-versions-plugin-api = API плагинов
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = API плагинов { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Копировать версии
settings-versions-copied = Скопировано
settings-versions-update = Обновить до { $version }
settings-versions-newer = Вышла версия { $version }
settings-versions-open-updates = Открыть обновления на экране «Устройства»

## ログ

settings-logs = Журналы
settings-logs-words = лог журнал запись ошибка предупреждение экспорт
settings-logs-source = Чей журнал показать
settings-logs-level = Уровень
settings-logs-level-all = Все уровни
settings-logs-level-info = Сведения и выше
settings-logs-level-warn = Предупреждения и выше
settings-logs-level-error = Только ошибки
settings-logs-since = Первый день
settings-logs-since-all = С самого начала
settings-logs-since-day = С: { $day }
settings-logs-until = Последний день
settings-logs-until-all = До самых новых
settings-logs-until-day = По: { $day }
settings-logs-search = Фильтр по словам
settings-logs-refresh = Обновить
settings-logs-export = Экспортировать
settings-logs-offline = Не удаётся прочитать журнал: нет связи.
settings-logs-outdated = Чтобы прочитать журнал, обновите: { $programs }
settings-logs-off = Ведение журнала отключено в настройках.
settings-logs-unreadable = Не удалось прочитать журнал.
settings-logs-no-answer = Ответ не пришёл.
settings-logs-none = Подходящих строк нет.
settings-logs-empty = Журналов пока нет.
settings-logs-end = Более старых записей нет.
settings-logs-searched = Подходящих строк пока не нашлось.
settings-logs-search-on = Искать дальше
settings-logs-skipped = Строки, которые не удалось прочитать: { $count }
settings-logs-saved = Сохранено: { $file }
settings-logs-not-saved = Не удалось сохранить: { $error }

## モニタ

settings-monitor = Монитор
settings-monitor-words = оборудование монитор CPU GPU процессор память диск сеть нагрузка загрузка
settings-monitor-every = Обновляется каждые 2 секунды
settings-monitor-outdated = Обновите gasho-daemon и сервер Gasho, чтобы увидеть значения.
settings-monitor-outdated-direct = Обновите gasho-daemon, чтобы увидеть значения.
settings-monitor-behind = Пока окно находится позади другого, обновление приостановлено.
settings-monitor-stopped = Обновление остановилось.
settings-monitor-cores = { $count ->
    [one] { $count } ядро
    [few] { $count } ядра
    [many] { $count } ядер
   *[other] { $count } ядер
}
settings-monitor-load = Нагрузка { $load }
settings-monitor-disk = Диск
settings-monitor-network = Сеть
settings-monitor-read = Чтение { $speed }
settings-monitor-written = Запись { $speed }
settings-monitor-received = Получено { $speed }
settings-monitor-sent = Отправлено { $speed }
settings-monitor-speed = { $amount }/с
settings-monitor-highest = Максимум { $speed }
settings-monitor-graph = Последние 5 минут: { $values }
settings-monitor-range = от { $low } до { $high }
settings-monitor-gpus-unreadable = Не удаётся прочитать значения GPU
settings-monitor-no-gpu = Нет GPU
settings-monitor-gpu-driver = Не удаётся прочитать загрузку: nvidia-smi недоступен
settings-monitor-gpu-permission = Не удаётся прочитать загрузку: нет прав
settings-monitor-gpu-unsupported = Загрузку этого GPU прочитать нельзя
settings-monitor-unreadable = Не удаётся прочитать
settings-monitor-disk-space-unreadable = Не удаётся прочитать занятое место
settings-monitor-disk-speed-unreadable = Не удаётся прочитать скорость чтения и записи

## Errors

settings-file-missing = Файл настроек не найден.
settings-not-saved = Не удалось сохранить: { $error }
settings-refused = Сервер Gasho отклонил запрос.
settings-no-answer = Ответ не пришёл.
