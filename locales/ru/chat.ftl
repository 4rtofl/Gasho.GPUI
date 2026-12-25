# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Новый чат
chat-today = Сегодня
chat-yesterday = Вчера
chat-earlier = Ранее
chat-none = Чатов пока нет.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Встроенный экран Just Chat недоступен.
chat-connecting = Ожидание подключения к серверу Gasho…
chat-missing = Этот чат не найден. Он удалён, или его рабочий сервер не в сети.

## The first screen of a new chat

chat-start-with = Чат с { $agent }
chat-starting = Запуск…
chat-runs-on = Работает на { $server } ·{ " " }
chat-change-server = Изменить в настройках

## The chat open

chat-saving-name = Сохранение…
chat-rename-tip = Переименовать
chat-delete-ends = Сеанс тоже завершится.
chat-offline = { $server } не в сети. Когда подключение восстановится, беседу можно будет продолжить.
chat-not-started = Сеанс этого чата ещё не запущен.
chat-start = Запустить
chat-not-reopened = Не удалось снова открыть беседу этого чата.
chat-open-again = Повторить
chat-start-another = Начать новый чат
chat-waiting-session = Ожидание сеанса…
chat-reopening = Открытие беседы…
chat-keep-session = Сохранить сеанс в списке

## Why no chat can be started

chat-server-outdated = gasho-daemon на { $server } не может запускать чаты. Обновите gasho-daemon.
chat-server-part-stopped = На { $server } не работает Just Chat.
chat-open-plugins = Открыть «Плагины»
chat-server-cannot = На этом рабочем сервере нельзя запускать чаты.
chat-no-server = Нет рабочего сервера, на котором можно запустить чат. Обновите gasho-daemon до версии с поддержкой чатов.
chat-daemon-cannot = Этот gasho-daemon не может запускать чаты.
chat-part-stopped = Часть Just Chat в gasho-daemon не работает.
chat-agent-outdated = gasho-daemon на этом рабочем сервере не может запустить этого агента.
chat-agent-not-installed = Не установлен на этом рабочем сервере.
chat-agent-logged-out = Нужно войти в аккаунт.
chat-agent-cannot = Нельзя запустить на этом рабочем сервере.
chat-agent-no-chats = gasho-daemon на этом рабочем сервере не поддерживает чаты с этим агентом.

## What went wrong

chat-unknown-reason = Причина неизвестна.
chat-no-session-id = Не получен ID сеанса.
chat-session-missing = Возобновлённый сеанс не найден.
chat-session-ended = Сеанс чата завершён.
chat-session-not-ended = Не удалось завершить сеанс: { $error }
chat-session-not-kept = Не удалось сохранить сеанс в списке чатов: { $error }
chat-launched-not-kept = Сеанс запущен, но сохранить его в списке чатов не удалось: { $error }
chat-resumed-not-kept = Беседа возобновлена, но сохранить её в списке чатов не удалось: { $error }
chat-setting-not-kept = Не удалось сохранить: { $why }
chat-value-not-saved = Не удалось сохранить значение.
chat-answer-unread = Не удалось прочитать ответ Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Создать чат
chat-log-attach = Сохранить сеанс чата
chat-log-rename = Переименовать чат
chat-log-delete = Удалить чат

## Just Chat's settings

chat-settings-server = Рабочий сервер
chat-settings-server-note = Новые чаты запускаются на этом рабочем сервере. Существующие продолжают работать на том, где были созданы.
chat-settings-offline = { $server } (не в сети)
