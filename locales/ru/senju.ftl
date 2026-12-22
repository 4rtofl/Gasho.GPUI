# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Просмотр
senju-level-operate = Управление
senju-level-use = Использование
senju-level-view-note = Делает снимки экрана и увеличивает их
senju-level-operate-note = Нажимает, печатает, прокручивает и т. д. (просмотр тоже входит)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Доступ к экрану
senju-ask-view = Просмотр экрана { $device }
senju-ask-operate = Управление экраном { $device }
senju-ask-use = Использование экрана { $device }
senju-ask-operate-note = Управление включает просмотр.
senju-ask-held = Сейчас экраном управляет «{ $session }». Если передать управление этому сеансу, тот его потеряет.
senju-answer-once = Только один раз
senju-answer-once-tip = Разрешает только в этот раз
senju-answer-session = На этот сеанс
senju-answer-session-view-tip = Просмотр экрана до конца этого сеанса
senju-answer-session-operate-tip = Управление экраном до конца этого сеанса
senju-answer-session-use-tip = Использование экрана до конца этого сеанса
senju-answer-move = Передать этому сеансу
senju-answer-move-tip = Передаёт управление этому сеансу
senju-ask-refuse = Отклонить
senju-ask-refuse-tip = Отклоняет и больше не спрашивает в этом сеансе. { $agent } получит написанный вами текст.

## What a session is allowed, on its card on the home

senju-revoke = Отозвать
senju-grant = Дать доступ к экрану
senju-not-revoked = Не удалось отозвать.
senju-connection-lost = Соединение прервалось, поэтому результат неизвестен.

## The dialog that allows a session a screen

senju-grant-heading = Дать доступ к экрану
senju-grant-note = Этот сеанс до своего завершения сможет использовать экран выбранного устройства. Разрешение можно в любой момент отозвать на карточке сеанса.
senju-grant-device = Устройство
senju-grant-no-device = Нет устройств с Senju.
senju-grant-device-off = На устройстве выбрано «{ $policy }»
senju-grant-level = Что можно делать
senju-grant-moves = Сейчас экраном управляет «{ $session }». Если разрешить, управление перейдёт к этому сеансу.
senju-grant-confirm = Разрешить
senju-grant-move = Забрать у { $session }
senju-not-granted = Не удалось разрешить.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Остановлено
senju-needs-human = Нужны ваши действия на устройстве
senju-stopped-note = Включён стоп-переключатель. Все вызовы инструментов экрана отклоняются, а выданные разрешения сняты.
senju-operator = Управляет сеанс: { $session }
senju-policy-heading = Что разрешено сеансам
senju-policy-off = Не разрешать
senju-policy-off-note = Ни один сеанс не может использовать экран и не спрашивает об этом
senju-policy-ask = Всегда спрашивать
senju-policy-ask-note = Спрашивает в каждом сеансе — и для просмотра, и для управления
senju-policy-view = Разрешить просмотр
senju-policy-view-note = Просмотр разрешён без запроса, для управления нужен запрос
senju-policy-operate = Разрешить управление
senju-policy-operate-note = И просмотр, и управление разрешены без запроса
