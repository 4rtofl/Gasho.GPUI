# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = A Gasho App pode ser atualizada
machines-can-update-both =
    { $count ->
        [one] A Gasho App e { $count } máquina podem ser atualizadas
       *[other] A Gasho App e { $count } máquinas podem ser atualizadas
    }
machines-can-update =
    { $count ->
        [one] { $count } máquina pode ser atualizada
       *[other] { $count } máquinas podem ser atualizadas
    }
machines-update-all = Atualizar tudo
machines-checking = A procurar as versões mais recentes
machines-all-latest = Está tudo atualizado
machines-updating = A atualizar
machines-restarting = A reiniciar
machines-coming = A instalar o Daemon

## The page of a machine

machines-not-reached = Se a energia e a rede estiverem a funcionar, reinicie o Daemon.
machines-restart = Reiniciar o Daemon
machines-software = Software
machines-screen = Controlo do ecrã
machines-connection = Ligação e versões
machines-edit = Editar
machines-unregister-title = Anular o registo de “{ $name }”?

## The devices that are no machine

machines-devices = Outros dispositivos
machines-device-add = Adicionar um dispositivo
machines-devices-none = Não há dispositivos registados.
machines-device-add-title = Adicionar um dispositivo
machines-device-add-note = Abra o Gasho no novo dispositivo e introduza o endereço do servidor de retransmissão e este código.
machines-device-address = Endereço
machines-device-code = Código de registo

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Atualizar para { $version }?
machines-update-one = Atualizar { $name } para { $version }?
machines-update-one-close = Atualizar { $name } para { $version }?
machines-update-lock = Até terminar (1 a 2 minutos), não é possível utilizar o Gasho.
machines-update-goes-on = As sessões continuam a funcionar.
machines-update-app-last = Por último, a Gasho App é reaberta.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = máquinas atualizar atualização Gasho App Daemon Senju agentes iniciar sessão código de registo
machines-shown-once-connected = Aparece quando houver ligação ao servidor de retransmissão.
machines-none = Ainda não há máquinas
machines-count = { $count ->
    [one] { $count } máquina
   *[other] { $count } máquinas
}
machines-lost-relay = Não é possível contactar o servidor de retransmissão
machines-offline = Sem ligação ao servidor de retransmissão
machines-db-failing = O servidor de retransmissão não consegue escrever na base de dados
machines-does-not-check = Este servidor de retransmissão não procura as versões mais recentes
machines-lost-note = Foi reiniciada há mais de 2 minutos e continua sem ligação. Consulte o log da máquina.
machines-lost-relay-note = Foi reiniciado há mais de 2 minutos e continua sem ligação. Consulte o log na máquina do servidor de retransmissão.
machines-db-failed = Não é possível escrever na base de dados (hub.db) há { $elapsed } (última falha: { $ago }). Os ecrãs continuam a atualizar-se e a funcionar, mas, entretanto, os eventos, as notificações e as ações não são registados. Na máquina do servidor de retransmissão, verifique o espaço livre no disco e se é possível escrever em hub.db.
machines-agy-needs-relay = Para o usar, atualize o servidor de retransmissão para a versão { $version } ou posterior
machines-update-relay-title = Atualizar o servidor de retransmissão para { $version }?
machines-revert-relay-title = Reverter o servidor de retransmissão para { $version }?
machines-restart-note = As sessões continuam a funcionar. Durante o reinício (cerca de 10 segundos), o Gasho não recebe nada desta máquina.

machines-gassho-on = Modo Gassho ativado
machines-gassho-turn-off = Desativar
machines-gassho-switched-on = O modo Gassho está ativado. 🙏 será o único emoji nas respostas.
machines-gassho-switched-off = O modo Gassho está desativado.
machines-gassho-not-saved = Não foi possível guardar a definição do modo Gassho. { $error }
