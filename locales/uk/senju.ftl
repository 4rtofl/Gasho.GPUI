# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Перегляд
senju-level-operate = Керування
senju-level-use = Використання
senju-level-view-note = Робить знімки екрана й збільшує їх
senju-level-operate-note = Клацає, вводить текст, прокручує тощо (разом із переглядом)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Дозвіл на доступ до екрана
senju-ask-view = Переглядати екран { $device }
senju-ask-operate = Керувати екраном { $device }
senju-ask-use = Використовувати екран { $device }
senju-ask-operate-note = Керування включає й перегляд.
senju-ask-held = Зараз керує «{ $session }». Якщо передати керування цьому сеансу, той його втратить.
senju-answer-once = Лише цього разу
senju-answer-once-tip = Дозволяє лише цей один раз
senju-answer-session = На цей сеанс
senju-answer-session-view-tip = Переглядати екран до кінця цього сеансу
senju-answer-session-operate-tip = Керувати екраном до кінця цього сеансу
senju-answer-session-use-tip = Використовувати екран до кінця цього сеансу
senju-answer-move = Передати цьому сеансу
senju-answer-move-tip = Передає керування цьому сеансу
senju-ask-refuse = Відхилити
senju-ask-refuse-tip = Відхиляє й більше не питає в цьому сеансі. { $agent } отримає те, що ви напишете разом із відмовою.

## What a session is allowed, on its card on the home

senju-revoke = Відкликати
senju-grant = Доступ до екрана
senju-not-revoked = Не вдалося відкликати.
senju-connection-lost = З’єднання втрачено, тож результат невідомий.

## The dialog that allows a session a screen

senju-grant-heading = Доступ до екрана
senju-grant-note = Дає цьому сеансу змогу користуватися екраном вибраного пристрою до кінця сеансу. Відкликати доступ можна будь-коли на картці сеансу.
senju-grant-device = Пристрій
senju-grant-no-device = Немає пристроїв із Senju.
senju-grant-device-off = Для пристрою вибрано «{ $policy }»
senju-grant-level = Що дозволити
senju-grant-moves = Зараз керує «{ $session }». Якщо дозволити, керування перейде до цього сеансу.
senju-grant-confirm = Дозволити
senju-grant-move = Передати від { $session }
senju-not-granted = Не вдалося дозволити.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Зупинено
senju-needs-human = Потрібні ваші дії на пристрої
senju-stopped-note = Увімкнено перемикач зупинки. Усі виклики інструментів екрана відхиляються, а надані дозволи скасовано.
senju-operator = Керує сеанс: { $session }
senju-policy-heading = Що дозволено сеансам
senju-policy-off = Не дозволяти
senju-policy-off-note = Жоден сеанс не може користуватися екраном і не питає про це
senju-policy-ask = Завжди питати
senju-policy-ask-note = Питає в кожному сеансі — і про перегляд, і про керування
senju-policy-view = Дозволяти перегляд
senju-policy-view-note = Дозволяє перегляд без запиту, а про керування питає
senju-policy-operate = Дозволяти керування
senju-policy-operate-note = Дозволяє і перегляд, і керування без запиту
