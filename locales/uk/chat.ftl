# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Новий чат
chat-today = Сьогодні
chat-yesterday = Вчора
chat-earlier = Раніше
chat-none = Чатів ще немає.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Вбудований екран Just Chat недоступний.
chat-connecting = Очікування з’єднання із сервером Gasho…
chat-missing = Чат не знайдено. Його видалено, або його робочий сервер офлайн.

## The first screen of a new chat

chat-start-with = Почати чат із { $agent }
chat-starting = Запуск…
chat-runs-on = Працює на { $server } ·{ " " }
chat-change-server = Змінити в налаштуваннях

## The chat open

chat-saving-name = Збереження…
chat-rename-tip = Перейменувати
chat-delete-ends = Сеанс теж буде завершено.
chat-offline = { $server } офлайн. Коли з’єднання відновиться, розмову можна буде продовжити.
chat-not-started = Сеанс цього чату ще не запущено.
chat-start = Запустити
chat-not-reopened = Не вдалося знову відкрити розмову цього чату.
chat-open-again = Повторити
chat-start-another = Почати новий чат
chat-waiting-session = Очікування сеансу…
chat-reopening = Відкриття розмови…
chat-keep-session = Зберегти сеанс у списку

## Why no chat can be started

chat-server-outdated = gasho-daemon на { $server } не може запускати чати. Оновіть gasho-daemon.
chat-server-part-stopped = Just Chat не працює на { $server }.
chat-open-plugins = Відкрити «Плагіни»
chat-server-cannot = На цьому робочому сервері не можна запускати чати.
chat-no-server = Жоден робочий сервер не може запустити чат. Оновіть gasho-daemon до версії, яка підтримує чати.
chat-daemon-cannot = Цей gasho-daemon не може запускати чати.
chat-part-stopped = Частина Just Chat для gasho-daemon не працює.
chat-agent-outdated = gasho-daemon на цьому робочому сервері не може запустити цього агента.
chat-agent-not-installed = Не встановлено на цьому робочому сервері.
chat-agent-logged-out = Потрібно ввійти.
chat-agent-cannot = Не можна запустити на цьому робочому сервері.
chat-agent-no-chats = gasho-daemon на цьому робочому сервері не підтримує чати з цим агентом.

## What went wrong

chat-unknown-reason = Причина невідома.
chat-no-session-id = Не отримано ID сеансу.
chat-session-missing = Відновлений сеанс не знайдено.
chat-session-ended = Сеанс чату завершено.
chat-session-not-ended = Не вдалося завершити сеанс: { $error }
chat-session-not-kept = Не вдалося зберегти сеанс у списку чатів: { $error }
chat-launched-not-kept = Сеанс запущено, але зберегти його в списку чатів не вдалося: { $error }
chat-resumed-not-kept = Розмову відновлено, але зберегти її в списку чатів не вдалося: { $error }
chat-setting-not-kept = Не вдалося зберегти: { $why }
chat-value-not-saved = Не вдалося зберегти значення.
chat-answer-unread = Не вдалося прочитати відповідь Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Створити чат
chat-log-attach = Зберегти сеанс чату
chat-log-rename = Перейменувати чат
chat-log-delete = Видалити чат

## Just Chat's settings

chat-settings-server = Робочий сервер
chat-settings-server-note = Нові чати запускаються на цьому робочому сервері. Наявні чати й далі працюють на тих робочих серверах, де їх створено.
chat-settings-offline = { $server } (офлайн)
