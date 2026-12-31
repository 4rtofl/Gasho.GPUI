# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Servidor Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] { $count } servidor de trabalho
   *[other] { $count } servidores de trabalho
}
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } está disponível
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Atualização disponível: { $names }
# …or does not.
together-summary-can-close = Atualização disponível: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count ->
    [one] Atualizar { $count } item para { $version }?
   *[other] Atualizar { $count } itens para { $version }?
}
# Where they do not all go to one version.
together-ask-all = { $count ->
    [one] Atualizar { $count } item?
   *[other] Atualizar { $count } itens?
}
together-ask-together = É tudo atualizado ao mesmo tempo. Até terminar (1 a 2 minutos), não é possível utilizar o Gasho. As sessões continuam a funcionar.
together-ask-back = O que não iniciar corretamente volta automaticamente à versão anterior.
# Only when this app is one of them.
together-ask-app-last = Por último, esta app é reaberta. Se houver texto por enviar, a app pergunta primeiro.
# The last line of the dialog of one card's update.
together-ask-lock = Até terminar, não é possível utilizar o Gasho.
together-ask-senju = Atualizar o gasho-senju em “{ $name }” para { $version }?
together-ask-senju-does = Instala a versão { $version }, muda para ela e reinicia o gasho-senju. Se algo falhar, nada é alterado.
together-ask-senju-meanwhile = Durante o reinício (alguns segundos), as sessões não podem controlar este Senju.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] Há { $count } prompt à espera de ser enviado. A mudança é feita depois do envio. Se ainda estiver à espera passados 5 minutos, a atualização deste servidor de trabalho é cancelada.
   *[other] Há { $count } prompts à espera de ser enviados. A mudança é feita depois do envio. Se algum ainda estiver à espera passados 5 minutos, a atualização deste servidor de trabalho é cancelada.
}
together-ask-requests = { $count ->
    [one] Há { $count } pedido de permissão à espera. Depois do reinício, não é possível responder-lhe a partir do Gasho, por isso responda no terminal ou na app oficial.
   *[other] Há { $count } pedidos de permissão à espera. Depois do reinício, não é possível responder-lhes a partir do Gasho, por isso responda no terminal ou na app oficial.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Ver as alterações no GitHub
together-ask-run = Atualizar

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] A atualizar { $count } item
   *[other] A atualizar { $count } itens
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = A atualizar: { $name }
# …or does not.
together-lock-title-one-close = A atualizar: { $name }
together-lock-sub = Até terminar, não é possível utilizar o Gasho. As sessões continuam a funcionar.
together-lock-leaving = A reabrir com a versão { $version }…
together-lock-failed = Não foi possível atualizar tudo para { $version }
together-lock-failed-sub = { $count ->
    [one] { $count } continua na versão anterior
   *[other] { $count } continuam na versão anterior
}
together-lock-ready = A versão { $version } está pronta
together-lock-ready-sub = Se reabrir a app, perde o texto que ainda não enviou.
together-lock-ready-sub-files = Se reabrir a app, perde o texto que ainda não enviou e as alterações aos ficheiros que não guardou.
together-lock-done = Atualizado para { $version }
together-lock-later = Mais tarde
together-lock-reopen = Reabrir
together-lock-close = Fechar

## A line of the panel: the step one update is at

together-step-starting = A iniciar a atualização
together-step-install = A instalar a nova versão
together-step-check = A verificar se consegue iniciar
together-step-check-hub = A verificar se consegue iniciar e abrir a base de dados
together-step-wait = À espera do envio dos prompts em fila
together-step-drain = À espera de que os comandos em curso terminem
together-step-restart = A mudar de versão e a reiniciar
together-step-restart-hub = A mudar de versão e a reiniciar
together-step-trial = A testar a nova versão
# A step this version of the app does not know.
together-step-other = Em curso
together-step-download = A descarregar a versão { $version } ({ $percent }%)
together-step-checking = A verificar a versão { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = À espera de que as outras atualizações terminem
together-step-ready = A versão { $version } está pronta
together-step-leaving = A reabrir com a versão { $version }…
together-step-done = Atualizado

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Não foi possível atualizar para { $version } ({ $error }). Nada foi alterado.
together-failed-plain = Não foi possível atualizar para { $version }. Nada foi alterado.
together-rolled-back = A versão { $from } não iniciou, por isso a versão { $to } foi reposta automaticamente.
together-timed-out = A atualização para { $version } não terminou em 10 minutos, por isso o Gasho deixou de esperar.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Não foi possível começar a atualização para { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = A versão { $version } já está disponível. Atualize novamente.
together-not-answered = Não houve resposta.
together-gone = Não foi possível atualizar porque o registo foi anulado.

## A Senju's card

# In its 「…」.
together-senju-update = Atualizar para { $version }
together-senju-cannot = Não pode ser atualizado a partir do Gasho.
