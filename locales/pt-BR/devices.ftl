# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Dispositivos
devices-machines = Servidores de trabalho
devices-browsers = Navegadores
devices-add-machine = Registrar um servidor de trabalho
devices-add-browser = Registrar um navegador
devices-shown-once-connected = Aparecerá quando houver conexão com o servidor Gasho.
devices-no-machines = Nenhum servidor de trabalho ainda
devices-no-senju = Nenhum Senju ainda

## The sentence at the top, and what it offers

devices-see-changes = Ver alterações
devices-update-all = Atualizar tudo ({ $count })
devices-updating-all = Atualizando ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Atualizando para { $version }
devices-lost-machine = Não é possível acessar { $name }
devices-lost-machine-latin = Não é possível acessar { $name }
devices-lost-machine-since = Reiniciou há mais de 2 minutos
devices-lost-hub = Não é possível acessar o servidor Gasho
devices-lost-hub-since = Reiniciou há mais de 2 minutos
devices-offline = Sem conexão com o servidor Gasho
devices-offline-note = O estado atual aparecerá quando a conexão voltar
devices-some-not-updated = Não foi possível atualizar alguns itens
devices-some-not-updated-to = Não foi possível atualizar alguns itens para { $version }
devices-still-previous = { $count ->
    [one] { $count } ainda está na versão anterior
   *[other] { $count } ainda estão na versão anterior
}
devices-not-logged-in = Sem login no { $agent }
devices-not-logged-in-note = Não é possível usar o { $agent } em { $machine }
devices-db-failing = O servidor Gasho não consegue gravar no banco de dados
devices-db-failing-note = Enquanto isso, eventos, notificações e ações não são registrados
devices-checking = Verificando as versões mais recentes
devices-update-out = { $version } está disponível
devices-can-update = Atualização disponível: { $names }
devices-update-by-command = Atualize com um comando na própria máquina: { $names }
devices-machine-count = { $count ->
    [one] { $count } servidor de trabalho
   *[other] { $count } servidores de trabalho
}
devices-updated-to = Atualizado para { $version }
devices-does-not-check = Este servidor Gasho não verifica as versões mais recentes
devices-check-failed = Não foi possível verificar as versões mais recentes
devices-latest-unknown = As versões mais recentes ainda não são conhecidas
devices-all-latest = Tudo está atualizado
devices-checked = Verificado { $ago }
devices-check-now = Verificar agora

## The steps of an update

devices-step-install = Instalando a nova versão
devices-step-check = Verificando se a nova versão inicia
devices-step-wait = Aguardando o envio dos prompts na fila
devices-step-restart = Trocando de versão e reiniciando
devices-step-trial = Testando a nova versão
devices-step-unknown = Em andamento
devices-hub-step-check = Verificando se a nova versão inicia e abre o banco de dados
devices-hub-step-drain = Aguardando o fim dos comandos em andamento
devices-hub-step-restart = Trocando de versão e reiniciando
devices-hub-step-trial = Testando a nova versão (cerca de 1 minuto; se ela não iniciar, a versão anterior volta automaticamente)
devices-trial = Testando a nova versão (se ela não iniciar, a versão anterior volta automaticamente)
devices-trial-for = Testando a nova versão (cerca de { $length }; se ela não iniciar, a versão anterior volta automaticamente)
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
devices-not-connected-yet = Ainda não conectado
devices-this-device = Este dispositivo
devices-last-seen = Última conexão
devices-queued = Na fila

## What a card says when something is to be done about it

devices-lost-machine-note = Ele reiniciou há mais de 2 minutos e ainda não é possível acessá-lo. Confira o log do servidor de trabalho.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Ele reiniciou há mais de 2 minutos e ainda não é possível acessá-lo. Confira o log na máquina do servidor Gasho.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Não é possível atualizar esta versão pelo Gasho. Atualize uma vez com este comando e, a partir daí, o Gasho poderá fazer as atualizações.
devices-machine-install-to = Não é possível atualizar esta versão para { $version } pelo Gasho. Atualize uma vez com este comando e, a partir daí, o Gasho poderá fazer as atualizações.
devices-hub-install = Não é possível atualizar esta versão pelo Gasho. Execute este comando uma vez e, a partir daí, o Gasho poderá fazer as atualizações.
devices-cannot-update = Não é possível atualizar pelo Gasho.
devices-update-failed = Não foi possível atualizar para { $version } ({ $ago }). Nada foi alterado.
devices-rolled-back = { $from } não iniciou, então { $to } voltou automaticamente ({ $ago }).
devices-db-failed = Não é possível gravar no banco de dados (hub.db) há { $elapsed } (última falha: { $ago }). As telas continuam sendo atualizadas e funcionando, mas, enquanto isso, eventos, notificações e ações não são registrados. Na máquina do servidor Gasho, confira o espaço livre em disco e se é possível gravar no hub.db.
devices-codex-old = Mais antigo que { $version }, a versão testada com o Gasho
devices-agy-missing = O agy não foi encontrado (coloque-o no PATH ou aponte GASHO_AGY_BIN para ele)
devices-agy-needs-hub = Para usá-lo, atualize o servidor Gasho para { $version } ou posterior

## The menu of a card

devices-menu-update = Atualizar para { $version }
devices-menu-revert = Reverter para { $version }
devices-unregister = Remover registro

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
devices-update-starting = Iniciando…
devices-changes-since = Ver no GitHub o que mudou desde { $version }
devices-changes-tip = Ver as alterações no GitHub
devices-machine-switches = Troca para { $version }, que já está instalada, e reinicia o gasho-daemon.
devices-machine-installs = Instala { $version }, verifica se ela consegue iniciar, troca para ela e reinicia o gasho-daemon. Se isso não funcionar, nada será alterado.
devices-machine-restart = As sessões continuam em execução. Durante a reinicialização (cerca de 10 segundos), o Gasho não recebe informações deste servidor de trabalho.
devices-machine-goes-back = Se a nova versão não iniciar corretamente (parar em menos de { $length }), a versão anterior volta automaticamente.
devices-inputs-wait = { $count ->
    [one] { $count } prompt está na fila para envio. A troca acontece depois que ele for enviado. Se ele ainda estiver na fila após 5 minutos, a atualização será cancelada.
   *[other] { $count } prompts estão na fila para envio. A troca acontece depois que eles forem enviados. Se ainda houver algum na fila após 5 minutos, a atualização será cancelada.
}
devices-inputs-wait-one = { $count ->
    [one] { $count } prompt está na fila para envio. A troca acontece depois que ele for enviado. Se ele ainda estiver na fila após 5 minutos, a atualização deste servidor de trabalho será cancelada.
   *[other] { $count } prompts estão na fila para envio. A troca acontece depois que eles forem enviados. Se ainda houver algum na fila após 5 minutos, a atualização deste servidor de trabalho será cancelada.
}
devices-requests-wait = { $count ->
    [one] { $count } solicitação de permissão está aguardando você. Depois da reinicialização, não será possível respondê-la pelo Gasho, então responda no terminal ou no app oficial.
   *[other] { $count } solicitações de permissão estão aguardando você. Depois da reinicialização, não será possível respondê-las pelo Gasho, então responda no terminal ou no app oficial.
}
devices-hub-switches = Troca para { $version }, que já está instalada, e reinicia o servidor Gasho.
devices-hub-installs = Instala { $version }, verifica se ela consegue iniciar e abrir o banco de dados (uma cópia dele), troca para ela e reinicia o servidor Gasho. Se isso não funcionar, nada será alterado.
devices-hub-drains = Antes de reiniciar, aguarda o fim dos comandos em andamento (enviar para uma sessão, iniciar uma sessão, adicionar um plugin etc.). Enquanto isso, não aceita novos comandos e, se os que estão em andamento não terminarem em 2 minutos, cancela a atualização.
devices-hub-restart = Durante a reinicialização (alguns segundos), não é possível se conectar ao Gasho. As sessões continuam em execução nos servidores de trabalho.
devices-hub-goes-back = Se a nova versão não iniciar corretamente (parar em menos de 1 minuto), a versão anterior volta automaticamente.
devices-hub-reloads = As páginas abertas são recarregadas com as novas telas quando se conectam de novo. Uma página com um rascunho na caixa de mensagem pergunta antes de recarregar.
devices-update-all-note = Os itens são atualizados de cima para baixo. As sessões continuam em execução. Se você sair desta tela, os que faltam não serão atualizados.

## Why an update did not go

devices-already-starting = A atualização já está sendo iniciada
devices-start-unconfirmed = Não foi possível confirmar se a atualização foi iniciada.
devices-start-failed = Não foi possível iniciar a atualização.
devices-start-failed-why = Não foi possível iniciar a atualização
devices-not-started = Não foi possível iniciar a atualização para { $version }. { $why }
devices-gave-up = A atualização para { $version } não terminou em 10 minutos, então os demais itens continuaram sem esperar por ela.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Altera o nome mostrado na lista de dispositivos e na barra lateral. O mesmo nome aparece em todos os dispositivos.
devices-rename-note = Altera o nome mostrado na lista de dispositivos. O mesmo nome aparece em todos os dispositivos.
devices-unregistering = Removendo…
devices-unregister-this-title = Remover o registro deste dispositivo?
devices-unregister-this-note = Este é o dispositivo que você está usando agora (“{ $name }”). Ao remover o registro, você voltará para a tela de registro e não poderá usar o Gasho aqui até registrar o dispositivo de novo.
devices-unregister-title = Remover o registro do { $device }?
devices-unregister-note = Não será possível usá-lo até que ele seja registrado de novo.
devices-named = { $kind } “{ $name }”
devices-kind-machine = servidor de trabalho
devices-kind-browser = navegador

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Registrar um dispositivo
devices-tab-browser = Navegador
devices-tab-machine = Servidor de trabalho
devices-code-new = Obter um código
devices-code-issuing = Obtendo um código…
devices-code-failed = Não foi possível obter um código.
devices-code-left = Restam { $time }
devices-code-expired = Expirado
devices-code-again = Obter um novo código
devices-register-browser = Abra o Gasho no novo dispositivo e digite este código.
devices-register-machine = Execute este comando na máquina que você quer registrar.
devices-register-copy = Copiar o código de registro

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] O Claude Code foi encerrado em { $count } conversa. Você pode reabri-la no Gasho pelas conversas anteriores, à esquerda das abas.
   *[other] O Claude Code foi encerrado em { $count } conversas. Você pode reabri-las no Gasho pelas conversas anteriores, à esquerda das abas.
}
