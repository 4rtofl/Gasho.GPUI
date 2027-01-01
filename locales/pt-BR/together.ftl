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

# The last line of the dialog of one card's update.
together-ask-lock = Até terminar, não é possível usar o Gasho.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } prompt está na fila para envio. A troca acontece depois que ele for enviado. Se ele ainda estiver na fila após 5 minutos, a atualização deste servidor de trabalho será cancelada.
   *[other] { $count } prompts estão na fila para envio. A troca acontece depois que eles forem enviados. Se ainda houver algum na fila após 5 minutos, a atualização deste servidor de trabalho será cancelada.
}
together-ask-requests = { $count ->
    [one] { $count } solicitação de permissão está aguardando você. Depois da reinicialização, não será possível respondê-la pelo Gasho, então responda no terminal ou no app oficial.
   *[other] { $count } solicitações de permissão estão aguardando você. Depois da reinicialização, não será possível respondê-las pelo Gasho, então responda no terminal ou no app oficial.
}
together-ask-run = Atualizar

## The panel over the whole window while the updates run

together-lock-sub = Até terminar, não é possível usar o Gasho. As sessões continuam em execução.
together-lock-leaving = Reabrindo com a versão { $version }…
together-lock-failed = Não foi possível atualizar alguns itens para { $version }
together-lock-failed-sub = { $count ->
    [one] { $count } ainda está na versão anterior
   *[other] { $count } ainda estão na versão anterior
}
together-lock-ready = A versão { $version } está pronta
together-lock-ready-sub = Se você reabrir o app, os textos não enviados serão perdidos.
together-lock-ready-sub-files = Se você reabrir o app, os textos não enviados e as alterações não salvas em arquivos serão perdidos.
together-lock-done = Atualizado para { $version }
together-lock-later = Mais tarde
together-lock-reopen = Reabrir
together-lock-close = Fechar

## A line of the panel: the step one update is at

together-step-starting = Iniciando a atualização
together-step-install = Instalando a nova versão
together-step-check = Verificando se a nova versão inicia
together-step-check-hub = Verificando se a nova versão inicia e abre o banco de dados
together-step-wait = Aguardando o envio dos prompts na fila
together-step-drain = Aguardando o fim dos comandos em andamento
together-step-restart = Trocando de versão e reiniciando
together-step-restart-hub = Trocando de versão e reiniciando
together-step-trial = Testando a nova versão
# A step this version of the app does not know.
together-step-other = Em andamento
together-step-download = Baixando a versão { $version } ({ $percent }%)
together-step-checking = Verificando a versão { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Aguardando o fim das outras atualizações
together-step-ready = A versão { $version } está pronta
together-step-leaving = Reabrindo com a versão { $version }…
together-step-done = Atualizado

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Não foi possível atualizar para { $version } ({ $error }). Nada foi alterado.
together-failed-plain = Não foi possível atualizar para { $version }. Nada foi alterado.
together-rolled-back = { $from } não iniciou, então { $to } voltou automaticamente.
together-timed-out = A atualização para { $version } não terminou em 10 minutos, então o Gasho parou de esperar.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Não foi possível iniciar a atualização para { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = { $version } já está disponível. Atualize de novo.
together-not-answered = Não houve resposta.
together-gone = Não foi possível atualizar porque o registro foi removido.

## A Senju's card

# In its 「…」.
together-senju-update = Atualizar para { $version }
together-senju-cannot = Não é possível atualizar pelo Gasho.
