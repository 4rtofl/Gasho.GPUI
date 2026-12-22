# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Dispositivos
devices-machines = Servidores de trabalho
devices-browsers = Browsers
devices-add-machine = Registar um servidor de trabalho
devices-add-browser = Registar um browser
devices-shown-once-connected = Aparece quando houver ligação ao servidor Gasho.
devices-no-machines = Ainda não há servidores de trabalho
devices-no-senju = Ainda não há nenhum Senju

## The sentence at the top, and what it offers

devices-see-changes = Ver alterações
devices-update-all = Atualizar tudo ({ $count })
devices-updating-all = A atualizar ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = A atualizar para { $version }
devices-lost-machine = Não é possível contactar { $name }
devices-lost-machine-latin = Não é possível contactar { $name }
devices-lost-machine-since = Foi reiniciado há mais de 2 minutos
devices-lost-hub = Não é possível contactar o servidor Gasho
devices-lost-hub-since = Foi reiniciado há mais de 2 minutos
devices-offline = Sem ligação ao servidor Gasho
devices-offline-note = O estado atual aparece quando a ligação for restabelecida
devices-some-not-updated = Não foi possível atualizar tudo
devices-some-not-updated-to = Não foi possível atualizar tudo para { $version }
devices-still-previous = { $count ->
    [one] { $count } continua na versão anterior
   *[other] { $count } continuam na versão anterior
}
devices-not-logged-in = Sem login no { $agent }
devices-not-logged-in-note = Não é possível usar o { $agent } em { $machine }
devices-db-failing = O servidor Gasho não consegue escrever na base de dados
devices-db-failing-note = Entretanto, os eventos, as notificações e as ações não são registados
devices-checking = A procurar as versões mais recentes
devices-update-out = { $version } está disponível
devices-can-update = Atualização disponível: { $names }
devices-update-by-command = Atualize com um comando na própria máquina: { $names }
devices-machine-count = { $count ->
    [one] { $count } servidor de trabalho
   *[other] { $count } servidores de trabalho
}
devices-updated-to = Atualizado para { $version }
devices-does-not-check = Este servidor Gasho não procura as versões mais recentes
devices-check-failed = Não foi possível procurar as versões mais recentes
devices-latest-unknown = As versões mais recentes ainda não são conhecidas
devices-all-latest = Está tudo atualizado
devices-checked = Verificado { $ago }
devices-check-now = Verificar agora

## The steps of an update

devices-step-install = A instalar a nova versão
devices-step-check = A verificar se consegue iniciar
devices-step-wait = À espera do envio dos prompts em fila
devices-step-restart = A mudar de versão e a reiniciar
devices-step-trial = A testar a nova versão
devices-step-unknown = Em curso
devices-hub-step-check = A verificar se consegue iniciar e abrir a base de dados
devices-hub-step-drain = À espera de que os comandos em curso terminem
devices-hub-step-restart = A mudar de versão e a reiniciar
devices-hub-step-trial = A testar a nova versão (cerca de 1 minuto; se não iniciar, a versão anterior é reposta automaticamente)
devices-trial = A testar a nova versão (se não iniciar, a versão anterior é reposta automaticamente)
devices-trial-for = A testar a nova versão (cerca de { $length }; se não iniciar, a versão anterior é reposta automaticamente)
devices-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}
devices-seconds = { $count ->
    [one] { $count } segundo
   *[other] { $count } segundos
}

## The cards

devices-hub-version-unknown = gasho-hub · versão desconhecida
devices-version-unknown = versão desconhecida
devices-not-connected-yet = Ainda sem ligação
devices-this-device = Este dispositivo
devices-last-seen = Última ligação
devices-queued = Em fila

## What a card says when something is to be done about it

devices-lost-machine-note = Foi reiniciado há mais de 2 minutos e continua sem ligação. Consulte o log do servidor de trabalho.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Foi reiniciado há mais de 2 minutos e continua sem ligação. Consulte o log na máquina do servidor Gasho.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Esta versão não pode ser atualizada a partir do Gasho. Atualize-a uma vez com este comando e, daí em diante, o Gasho já a pode atualizar.
devices-machine-install-to = Esta versão não pode ser atualizada para { $version } a partir do Gasho. Atualize-a uma vez com este comando e, daí em diante, o Gasho já a pode atualizar.
devices-hub-install = Esta versão não pode ser atualizada a partir do Gasho. Execute este comando uma vez e, daí em diante, o Gasho já a pode atualizar.
devices-cannot-update = Não pode ser atualizado a partir do Gasho.
devices-update-failed = Não foi possível atualizar para { $version } ({ $ago }). Nada foi alterado.
devices-rolled-back = A versão { $from } não iniciou, por isso a versão { $to } foi reposta automaticamente ({ $ago }).
devices-db-failed = Não é possível escrever na base de dados (hub.db) há { $elapsed } (última falha: { $ago }). Os ecrãs continuam a atualizar-se e a funcionar, mas, entretanto, os eventos, as notificações e as ações não são registados. Na máquina do servidor Gasho, verifique o espaço livre no disco e se é possível escrever em hub.db.
devices-codex-old = Anterior a { $version }, a versão testada com o Gasho
devices-agy-missing = Não foi possível encontrar o agy (coloque-o no PATH ou indique-o em GASHO_AGY_BIN)
devices-agy-needs-hub = Para o usar, atualize o servidor Gasho para a versão { $version } ou posterior

## The menu of a card

devices-menu-update = Atualizar para { $version }
devices-menu-revert = Reverter para { $version }
devices-unregister = Anular registo

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Atualizar o gasho-daemon em “{ $name }” para { $version }?
devices-revert-machine-title = Reverter o gasho-daemon em “{ $name }” para { $version }?
devices-update-hub-title = Atualizar o servidor Gasho para { $version }?
devices-revert-hub-title = Reverter o servidor Gasho para { $version }?
devices-update-all-title = { $count ->
    [one] Atualizar { $count } item?
   *[other] Atualizar { $count } itens?
}
devices-update-all-title-to = { $count ->
    [one] Atualizar { $count } item para { $version }?
   *[other] Atualizar { $count } itens para { $version }?
}
devices-update-run = Atualizar
devices-revert-run = Reverter
devices-update-starting = A começar…
devices-changes-since = Ver no GitHub o que mudou desde { $version }
devices-changes-tip = Ver as alterações no GitHub
devices-machine-switches = Muda para a versão { $version }, que já está instalada, e reinicia o gasho-daemon.
devices-machine-installs = Instala a versão { $version }, verifica se consegue iniciar, muda para ela e reinicia o gasho-daemon. Se algo falhar, nada é alterado.
devices-machine-restart = As sessões continuam a funcionar. Durante o reinício (cerca de 10 segundos), o Gasho não recebe nada deste servidor de trabalho.
devices-machine-goes-back = Se a nova versão não iniciar corretamente (se parar em menos de { $length }), a versão anterior é reposta automaticamente.
devices-inputs-wait = { $count ->
    [one] Há { $count } prompt à espera de ser enviado. A mudança é feita depois do envio. Se ainda estiver à espera passados 5 minutos, a atualização é cancelada.
   *[other] Há { $count } prompts à espera de ser enviados. A mudança é feita depois do envio. Se algum ainda estiver à espera passados 5 minutos, a atualização é cancelada.
}
devices-inputs-wait-one = { $count ->
    [one] Há { $count } prompt à espera de ser enviado. A mudança é feita depois do envio. Se ainda estiver à espera passados 5 minutos, a atualização deste servidor de trabalho é cancelada.
   *[other] Há { $count } prompts à espera de ser enviados. A mudança é feita depois do envio. Se algum ainda estiver à espera passados 5 minutos, a atualização deste servidor de trabalho é cancelada.
}
devices-requests-wait = { $count ->
    [one] Há { $count } pedido de permissão à espera. Depois do reinício, não é possível responder-lhe a partir do Gasho, por isso responda no terminal ou na app oficial.
   *[other] Há { $count } pedidos de permissão à espera. Depois do reinício, não é possível responder-lhes a partir do Gasho, por isso responda no terminal ou na app oficial.
}
devices-hub-switches = Muda para a versão { $version }, que já está instalada, e reinicia o servidor Gasho.
devices-hub-installs = Instala a versão { $version }, verifica se consegue iniciar e abrir a base de dados (uma cópia dela), muda para ela e reinicia o servidor Gasho. Se algo falhar, nada é alterado.
devices-hub-drains = Antes de reiniciar, espera que os comandos em curso terminem (enviar para uma sessão, iniciar uma nova, adicionar um plugin, etc.). Entretanto, não aceita novos comandos e cancela a atualização se não terminarem em 2 minutos.
devices-hub-restart = Durante o reinício (alguns segundos), não é possível ligar ao Gasho. As sessões continuam a funcionar nos servidores de trabalho.
devices-hub-goes-back = Se a nova versão não iniciar corretamente (se parar em menos de 1 minuto), a versão anterior é reposta automaticamente.
devices-hub-reloads = As páginas abertas recarregam com os novos ecrãs quando a ligação for restabelecida. Uma página com um rascunho por enviar na caixa de mensagem pergunta antes de recarregar.
devices-update-all-note = São atualizados de cima para baixo. As sessões continuam a funcionar. Se sair deste ecrã, os restantes não são atualizados.

## Why an update did not go

devices-already-starting = A atualização já está a começar
devices-start-unconfirmed = Não foi possível confirmar que a atualização começou.
devices-start-failed = Não foi possível começar a atualização.
devices-start-failed-why = Não foi possível começar a atualização
devices-not-started = Não foi possível começar a atualização para { $version }. { $why }
devices-gave-up = A atualização para { $version } não terminou em 10 minutos, por isso as restantes avançaram sem esperar por ela.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Muda o nome mostrado na lista de dispositivos e na barra lateral. Todos os dispositivos mostram o mesmo nome.
devices-rename-note = Muda o nome mostrado na lista de dispositivos. Todos os dispositivos mostram o mesmo nome.
devices-unregistering = A anular o registo…
devices-unregister-this-title = Anular o registo deste dispositivo?
devices-unregister-this-note = Este é o dispositivo que está a usar agora (“{ $name }”). Se anular o registo, volta ao ecrã de registo e não pode usar o Gasho aqui até registar o dispositivo novamente.
devices-unregister-title = Anular o registo do { $device }?
devices-unregister-note = Não pode voltar a ser usado até ser registado novamente.
devices-named = { $kind } “{ $name }”
devices-kind-machine = servidor de trabalho
devices-kind-browser = browser

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Registar um dispositivo
devices-tab-browser = Browser
devices-tab-machine = Servidor de trabalho
devices-code-new = Obter código
devices-code-issuing = A obter o código…
devices-code-failed = Não foi possível obter um código.
devices-code-left = Faltam { $time }
devices-code-expired = Expirado
devices-code-again = Obter novo código
devices-register-browser = Abra o Gasho no novo dispositivo e introduza este código.
devices-register-machine = Execute este comando na máquina que quer registar.
devices-register-copy = Copiar o código de registo

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] O Claude Code foi encerrado em { $count } conversa. Pode reabri-la no Gasho a partir das conversas anteriores, à esquerda dos separadores.
   *[other] O Claude Code foi encerrado em { $count } conversas. Pode reabri-las no Gasho a partir das conversas anteriores, à esquerda dos separadores.
}
