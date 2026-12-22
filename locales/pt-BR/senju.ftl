# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Ver
senju-level-operate = Controlar
senju-level-use = Usar
senju-level-view-note = Faz capturas de tela e amplia partes delas
senju-level-operate-note = Clica, digita, rola a tela etc. (inclui ver)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Permissão de tela
senju-ask-view = Ver a tela de { $device }
senju-ask-operate = Controlar a tela de { $device }
senju-ask-use = Usar a tela de { $device }
senju-ask-operate-note = Controlar inclui ver.
senju-ask-held = “{ $session }” está no controle agora. Se você passar o controle para esta sessão, a outra deixa de tê-lo.
senju-answer-once = Só desta vez
senju-answer-once-tip = Permite só desta vez
senju-answer-session = Durante esta sessão
senju-answer-session-view-tip = Ver a tela até o fim desta sessão
senju-answer-session-operate-tip = Controlar a tela até o fim desta sessão
senju-answer-session-use-tip = Usar a tela até o fim desta sessão
senju-answer-move = Passar para esta sessão
senju-answer-move-tip = Passa o controle para esta sessão
senju-ask-refuse = Negar
senju-ask-refuse-tip = Nega e não pergunta de novo nesta sessão. O { $agent } recebe o que você escrever junto.

## What a session is allowed, on its card on the home

senju-revoke = Revogar
senju-grant = Permitir uso da tela
senju-not-revoked = Não foi possível revogar.
senju-connection-lost = A conexão caiu, então o resultado é desconhecido.

## The dialog that allows a session a screen

senju-grant-heading = Permitir uso da tela
senju-grant-note = Permite que esta sessão use a tela do dispositivo escolhido até o fim da sessão. Você pode revogar isso a qualquer momento no cartão da sessão.
senju-grant-device = Dispositivo
senju-grant-no-device = Não há dispositivos com o Senju.
senju-grant-device-off = O dispositivo está configurado como “{ $policy }”
senju-grant-level = O que ela pode fazer
senju-grant-moves = “{ $session }” está no controle agora. Se você permitir, o controle passa para esta sessão.
senju-grant-confirm = Permitir
senju-grant-move = Passar de { $session }
senju-not-granted = Não foi possível permitir.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Parado
senju-needs-human = Precisa de você no dispositivo
senju-stopped-note = O botão de parada está acionado. Todas as chamadas às ferramentas de tela são recusadas, e as permissões concedidas não valem mais.
senju-operator = Sessão no controle: { $session }
senju-policy-heading = O que as sessões podem fazer
senju-policy-off = Não permitir
senju-policy-off-note = Nenhuma sessão pode usá-lo nem pedir para usá-lo
senju-policy-ask = Sempre perguntar
senju-policy-ask-note = Pergunta em cada sessão, tanto para ver quanto para controlar
senju-policy-view = Permitir ver
senju-policy-view-note = Permite ver sem perguntar e pergunta para controlar
senju-policy-operate = Permitir controlar
senju-policy-operate-note = Permite ver e controlar sem perguntar
