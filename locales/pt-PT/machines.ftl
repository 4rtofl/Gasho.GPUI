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
