# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Se puede actualizar Gasho App
machines-can-update-both =
    { $count ->
        [one] Se pueden actualizar Gasho App y { $count } equipo
       *[other] Se pueden actualizar Gasho App y { $count } equipos
    }
machines-can-update =
    { $count ->
        [one] Se puede actualizar { $count } equipo
       *[other] Se pueden actualizar { $count } equipos
    }
machines-update-all = Actualizar todo
machines-checking = Buscando las versiones más recientes
machines-all-latest = Todo está actualizado
machines-updating = Actualizando
machines-restarting = Reiniciando
machines-coming = Instalando Daemon

## The page of a machine

machines-not-reached = Si la alimentación y la red están bien, reinicia Daemon.
machines-restart = Reiniciar Daemon
machines-software = Software
machines-screen = Control de la pantalla
machines-connection = Conexión y versiones
machines-edit = Editar
machines-unregister-title = ¿Anular el registro de “{ $name }”?

## The devices that are no machine

machines-devices = Otros dispositivos
machines-device-add = Añadir un dispositivo
machines-devices-none = No hay dispositivos registrados.
machines-device-add-title = Añadir un dispositivo
machines-device-add-note = Abre Gasho en el dispositivo nuevo y escribe la dirección del servidor de retransmisión y este código.
machines-device-address = Dirección
machines-device-code = Código de registro

## Updating (src/ui/trial/update_together.rs)

machines-update-to = ¿Actualizar a { $version }?
machines-update-one = ¿Actualizar { $name } a { $version }?
machines-update-one-close = ¿Actualizar { $name } a { $version }?
machines-update-lock = No podrás usar Gasho hasta que termine (1–2 minutos).
machines-update-goes-on = Las sesiones siguen en marcha.
machines-update-app-last = Al final se reabre Gasho App.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = equipos máquinas actualizar actualización Gasho App Daemon Senju agentes iniciar sesión código de registro
