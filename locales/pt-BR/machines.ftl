# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = O Gasho App pode ser atualizado
machines-can-update-both =
    { $count ->
        [one] O Gasho App e { $count } máquina podem ser atualizados
       *[other] O Gasho App e { $count } máquinas podem ser atualizados
    }
machines-can-update =
    { $count ->
        [one] { $count } máquina pode ser atualizada
       *[other] { $count } máquinas podem ser atualizadas
    }
machines-update-all = Atualizar tudo
machines-checking = Verificando as versões mais recentes
machines-all-latest = Tudo está atualizado
machines-updating = Atualizando
machines-restarting = Reiniciando
machines-coming = Instalando o Daemon

## The page of a machine

machines-not-reached = Se a energia e a rede estiverem funcionando, reinicie o Daemon.
machines-restart = Reiniciar o Daemon
machines-software = Software
machines-screen = Controle da tela
machines-connection = Conexão e versões
machines-edit = Editar
machines-unregister-title = Remover o registro de “{ $name }”?

## The devices that are no machine

machines-devices = Outros dispositivos
machines-device-add = Adicionar um dispositivo
machines-devices-none = Nenhum dispositivo registrado.
machines-device-add-title = Adicionar um dispositivo
machines-device-add-note = Abra o Gasho no novo dispositivo e digite o endereço do servidor de retransmissão e este código.
machines-device-address = Endereço
machines-device-code = Código de registro

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Atualizar para { $version }?
machines-update-one = Atualizar { $name } para { $version }?
machines-update-one-close = Atualizar { $name } para { $version }?
machines-update-lock = Até terminar (1 a 2 minutos), não é possível usar o Gasho.
machines-update-goes-on = As sessões continuam em execução.
machines-update-app-last = Por último, o Gasho App é reaberto.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = máquinas atualizar atualização Gasho App Daemon Senju agentes entrar login código de registro
machines-shown-once-connected = Aparecerá quando houver conexão com o servidor de retransmissão.
machines-none = Nenhuma máquina ainda
machines-count = { $count ->
    [one] { $count } máquina
   *[other] { $count } máquinas
}
machines-lost-relay = Não é possível acessar o servidor de retransmissão
machines-offline = Sem conexão com o servidor de retransmissão
machines-db-failing = O servidor de retransmissão não consegue gravar no banco de dados
machines-does-not-check = Este servidor de retransmissão não verifica as versões mais recentes
machines-lost-note = Ela reiniciou há mais de 2 minutos e ainda não é possível acessá-la. Confira o log da máquina.
machines-lost-relay-note = Ele reiniciou há mais de 2 minutos e ainda não é possível acessá-lo. Confira o log na máquina do servidor de retransmissão.
machines-db-failed = Não é possível gravar no banco de dados (hub.db) há { $elapsed } (última falha: { $ago }). As telas continuam sendo atualizadas e funcionando, mas, enquanto isso, eventos, notificações e ações não são registrados. Na máquina do servidor de retransmissão, confira o espaço livre em disco e se é possível gravar no hub.db.
machines-agy-needs-relay = Para usá-lo, atualize o servidor de retransmissão para { $version } ou posterior
machines-update-relay-title = Atualizar o servidor de retransmissão para { $version }?
machines-revert-relay-title = Reverter o servidor de retransmissão para { $version }?
machines-restart-note = As sessões continuam em execução. Durante a reinicialização (cerca de 10 segundos), o Gasho não recebe informações desta máquina.

machines-gassho-on = Modo Gassho ativado
machines-gassho-turn-off = Desativar
machines-gassho-switched-on = O modo Gassho está ativado. 🙏 será o único emoji nas respostas.
machines-gassho-switched-off = O modo Gassho está desativado.
machines-gassho-not-saved = Não foi possível salvar a configuração do modo Gassho. { $error }
