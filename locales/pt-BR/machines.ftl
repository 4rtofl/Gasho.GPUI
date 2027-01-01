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
