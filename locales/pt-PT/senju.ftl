# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Ver
senju-level-operate = Controlar
senju-level-use = Usar
senju-level-view-note = Faz capturas de ecrã e amplia-as
senju-level-operate-note = Clica, escreve, faz scroll, etc. (inclui ver)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Permissão de ecrã
senju-ask-view = Ver o ecrã de { $device }
senju-ask-operate = Controlar o ecrã de { $device }
senju-ask-use = Usar o ecrã de { $device }
senju-ask-operate-note = Controlar inclui ver.
senju-ask-held = “{ $session }” tem agora o controlo. Se transferir o controlo para esta sessão, a outra perde-o.
senju-answer-once = Só desta vez
senju-answer-once-tip = Permite apenas desta vez
senju-answer-session = Durante esta sessão
senju-answer-session-view-tip = Ver o ecrã até ao fim desta sessão
senju-answer-session-operate-tip = Controlar o ecrã até ao fim desta sessão
senju-answer-session-use-tip = Usar o ecrã até ao fim desta sessão
senju-answer-move = Transferir para esta sessão
senju-answer-move-tip = Transfere o controlo para esta sessão
senju-ask-refuse = Recusar
senju-ask-refuse-tip = Recusa e não volta a perguntar nesta sessão. O { $agent } recebe o que escrever ao recusar.

## What a session is allowed, on its card on the home

senju-revoke = Revogar
senju-grant = Permitir um ecrã
senju-not-revoked = Não foi possível revogar.
senju-connection-lost = A ligação foi perdida, por isso o resultado é desconhecido.

## The dialog that allows a session a screen

senju-grant-heading = Permitir um ecrã
senju-grant-note = Permite que esta sessão use o ecrã do dispositivo que escolher até a sessão terminar. Pode revogar a permissão em qualquer altura no cartão da sessão.
senju-grant-device = Dispositivo
senju-grant-no-device = Não há dispositivos com o Senju.
senju-grant-device-off = O dispositivo está definido como “{ $policy }”
senju-grant-level = O que a sessão pode fazer
senju-grant-moves = “{ $session }” tem agora o controlo. Se permitir, o controlo passa para esta sessão.
senju-grant-confirm = Permitir
senju-grant-move = Transferir de { $session }
senju-not-granted = Não foi possível permitir.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Parado
senju-needs-human = Requer ação no dispositivo
senju-stopped-note = O interruptor de paragem está ligado. Todas as chamadas às ferramentas de ecrã são recusadas e as permissões dadas deixaram de ser válidas.
senju-operator = Sessão com o controlo: { $session }
senju-policy-heading = O que as sessões podem fazer
senju-policy-off = Não permitir
senju-policy-off-note = Nenhuma sessão o pode usar, nem pedir para o usar
senju-policy-ask = Perguntar sempre
senju-policy-ask-note = Pergunta em cada sessão, tanto para ver como para controlar
senju-policy-view = Permitir ver
senju-policy-view-note = Permite ver sem perguntar e pergunta para controlar
senju-policy-operate = Permitir controlar
senju-policy-operate-note = Permite ver e controlar sem perguntar
