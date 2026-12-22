# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Dispositivos
devices-machines = Servidores de trabajo
devices-browsers = Navegadores
devices-add-machine = Registrar un servidor de trabajo
devices-add-browser = Registrar un navegador
devices-shown-once-connected = Se mostrará cuando haya conexión con el servidor de Gasho.
devices-no-machines = Aún no hay servidores de trabajo
devices-no-senju = Aún no hay ningún Senju

## The sentence at the top, and what it offers

devices-see-changes = Ver cambios
devices-update-all = Actualizar todo ({ $count })
devices-updating-all = Actualizando ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Actualizando a { $version }
devices-lost-machine = No se puede conectar con { $name }
devices-lost-machine-latin = No se puede conectar con { $name }
devices-lost-machine-since = Se reinició hace más de 2 minutos
devices-lost-hub = No se puede conectar con el servidor de Gasho
devices-lost-hub-since = Se reinició hace más de 2 minutos
devices-offline = Sin conexión con el servidor de Gasho
devices-offline-note = El estado actual se mostrará cuando vuelva la conexión
devices-some-not-updated = Algunos no se pudieron actualizar
devices-some-not-updated-to = Algunos no se pudieron actualizar a { $version }
devices-still-previous = { $count ->
    [one] { $count } sigue en la versión anterior
   *[other] { $count } siguen en la versión anterior
}
devices-not-logged-in = No has iniciado sesión en { $agent }
devices-not-logged-in-note = No se puede usar { $agent } en { $machine }
devices-db-failing = El servidor de Gasho no puede escribir en su base de datos
devices-db-failing-note = Mientras tanto, no se registran eventos, notificaciones ni acciones
devices-checking = Buscando las versiones más recientes
devices-update-out = { $version } está disponible
devices-can-update = Puedes actualizar: { $names }
devices-update-by-command = Actualiza con un comando en el propio equipo: { $names }
devices-machine-count = { $count ->
    [one] { $count } servidor de trabajo
   *[other] { $count } servidores de trabajo
}
devices-updated-to = Actualizado a { $version }
devices-does-not-check = Este servidor de Gasho no busca las versiones más recientes
devices-check-failed = No se pudieron buscar las versiones más recientes
devices-latest-unknown = Aún no se conocen las versiones más recientes
devices-all-latest = Todo está actualizado
devices-checked = Comprobado { $ago }
devices-check-now = Comprobar ahora

## The steps of an update

devices-step-install = Instalando la nueva versión
devices-step-check = Comprobando que se puede iniciar
devices-step-wait = Esperando a que se envíen los prompts en cola
devices-step-restart = Cambiando de versión y reiniciando
devices-step-trial = Probando la nueva versión
devices-step-unknown = En curso
devices-hub-step-check = Comprobando que se puede iniciar y abrir la base de datos
devices-hub-step-drain = Esperando a que terminen los comandos en curso
devices-hub-step-restart = Cambiando de versión y reiniciando
devices-hub-step-trial = Probando la nueva versión (alrededor de 1 minuto; si no se inicia, se vuelve automáticamente a la anterior)
devices-trial = Probando la nueva versión (si no se inicia, se vuelve automáticamente a la anterior)
devices-trial-for = Probando la nueva versión (alrededor de { $length }; si no se inicia, se vuelve automáticamente a la anterior)
devices-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}
devices-seconds = { $count ->
    [one] { $count } segundo
   *[other] { $count } segundos
}

## The cards

devices-hub-version-unknown = gasho-hub · versión desconocida
devices-version-unknown = versión desconocida
devices-not-connected-yet = Aún no se ha conectado
devices-this-device = Este dispositivo
devices-last-seen = Última conexión
devices-queued = En cola

## What a card says when something is to be done about it

devices-lost-machine-note = Se reinició hace más de 2 minutos y sigue sin conexión. Revisa el log del servidor de trabajo.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Se reinició hace más de 2 minutos y sigue sin conexión. Revisa el log en el equipo del servidor de Gasho.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Esta versión no se puede actualizar desde Gasho. Actualízala una vez con este comando y, a partir de entonces, podrás hacerlo desde Gasho.
devices-machine-install-to = Esta versión no se puede actualizar a { $version } desde Gasho. Actualízala una vez con este comando y, a partir de entonces, podrás hacerlo desde Gasho.
devices-hub-install = Esta versión no se puede actualizar desde Gasho. Ejecuta este comando una vez y, a partir de entonces, podrás hacerlo desde Gasho.
devices-cannot-update = No se puede actualizar desde Gasho.
devices-update-failed = No se pudo actualizar a { $version } ({ $ago }). No se cambió nada.
devices-rolled-back = { $from } no se inició, así que se volvió automáticamente a { $to } ({ $ago }).
devices-db-failed = No se puede escribir en la base de datos (hub.db) desde hace { $elapsed } (último fallo: { $ago }). Las pantallas se siguen actualizando y puedes seguir usándolas, pero mientras tanto no se registran eventos, notificaciones ni acciones. En el equipo del servidor de Gasho, comprueba el espacio libre en disco y si se puede escribir en hub.db.
devices-codex-old = Anterior a { $version }, la versión probada con Gasho
devices-agy-missing = No se encuentra agy (ponlo en el PATH o indica su ubicación en GASHO_AGY_BIN)
devices-agy-needs-hub = Actualiza el servidor de Gasho a { $version } o posterior para usarlo

## The menu of a card

devices-menu-update = Actualizar a { $version }
devices-menu-revert = Revertir a { $version }
devices-unregister = Anular registro

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = ¿Actualizar gasho-daemon en “{ $name }” a { $version }?
devices-revert-machine-title = ¿Revertir gasho-daemon en “{ $name }” a { $version }?
devices-update-hub-title = ¿Actualizar el servidor de Gasho a { $version }?
devices-revert-hub-title = ¿Revertir el servidor de Gasho a { $version }?
devices-update-all-title = { $count ->
    [one] ¿Actualizar { $count } elemento?
   *[other] ¿Actualizar { $count } elementos?
}
devices-update-all-title-to = { $count ->
    [one] ¿Actualizar { $count } elemento a { $version }?
   *[other] ¿Actualizar { $count } elementos a { $version }?
}
devices-update-run = Actualizar
devices-revert-run = Revertir
devices-update-starting = Empezando…
devices-changes-since = Ver en GitHub qué ha cambiado desde { $version }
devices-changes-tip = Ver los cambios en GitHub
devices-machine-switches = Cambia a { $version }, que ya está instalada, y reinicia gasho-daemon.
devices-machine-installs = Instala { $version }, comprueba que se puede iniciar, cambia a ella y reinicia gasho-daemon. Si algo falla, no se cambia nada.
devices-machine-restart = Las sesiones siguen en marcha. Durante el reinicio (unos 10 segundos), Gasho no recibe información de este servidor de trabajo.
devices-machine-goes-back = Si la nueva versión no se inicia bien (se detiene en menos de { $length }), se vuelve automáticamente a la anterior.
devices-inputs-wait = { $count ->
    [one] Hay { $count } prompt en cola para enviarse. El cambio se hace después de enviarlo. Si sigue en cola pasados 5 minutos, se cancela la actualización.
   *[other] Hay { $count } prompts en cola para enviarse. El cambio se hace después de enviarlos. Si alguno sigue en cola pasados 5 minutos, se cancela la actualización.
}
devices-inputs-wait-one = { $count ->
    [one] Hay { $count } prompt en cola para enviarse. El cambio se hace después de enviarlo. Si sigue en cola pasados 5 minutos, se cancela la actualización de este servidor de trabajo.
   *[other] Hay { $count } prompts en cola para enviarse. El cambio se hace después de enviarlos. Si alguno sigue en cola pasados 5 minutos, se cancela la actualización de este servidor de trabajo.
}
devices-requests-wait = { $count ->
    [one] Hay { $count } solicitud de permiso pendiente. Después del reinicio no podrás responderla desde Gasho, así que hazlo en la terminal o en la app oficial.
   *[other] Hay { $count } solicitudes de permiso pendientes. Después del reinicio no podrás responderlas desde Gasho, así que hazlo en la terminal o en la app oficial.
}
devices-hub-switches = Cambia a { $version }, que ya está instalada, y reinicia el servidor de Gasho.
devices-hub-installs = Instala { $version }, comprueba que se puede iniciar y abrir la base de datos (una copia), cambia a ella y reinicia el servidor de Gasho. Si algo falla, no se cambia nada.
devices-hub-drains = Antes de reiniciar, espera a que terminen los comandos en curso (enviar a una sesión, crear una sesión, añadir un plugin, etc.). Mientras tanto no acepta comandos nuevos y, si no han terminado pasados 2 minutos, cancela la actualización.
devices-hub-restart = Durante el reinicio (unos segundos), no podrás conectarte a Gasho. Las sesiones siguen en marcha en los servidores de trabajo.
devices-hub-goes-back = Si la nueva versión no se inicia bien (se detiene en menos de 1 minuto), se vuelve automáticamente a la anterior.
devices-hub-reloads = Las páginas abiertas se recargan con las pantallas nuevas cuando vuelve la conexión. Si una página tiene un borrador sin enviar en el campo de mensaje, pregunta antes de recargarse.
devices-update-all-note = Se actualizan de arriba abajo. Las sesiones siguen en marcha. Si sales de esta pantalla, los elementos que falten no se actualizan.

## Why an update did not go

devices-already-starting = La actualización ya está empezando
devices-start-unconfirmed = No se pudo confirmar que la actualización empezara.
devices-start-failed = No se pudo empezar la actualización.
devices-start-failed-why = No se pudo empezar la actualización
devices-not-started = No se pudo empezar la actualización a { $version }. { $why }
devices-gave-up = La actualización a { $version } no terminó en 10 minutos, así que se siguió con los demás sin esperarla.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Cambia el nombre que se muestra en la lista de dispositivos y en la barra lateral. Todos los dispositivos muestran el mismo nombre.
devices-rename-note = Cambia el nombre que se muestra en la lista de dispositivos. Todos los dispositivos muestran el mismo nombre.
devices-unregistering = Anulando…
devices-unregister-this-title = ¿Anular el registro de este dispositivo?
devices-unregister-this-note = Es el dispositivo que estás usando ahora (“{ $name }”). Al anular su registro, vuelves a la pantalla de registro y no podrás usar Gasho aquí hasta que lo registres de nuevo.
devices-unregister-title = ¿Anular este registro: { $device }?
devices-unregister-note = No se podrá volver a usar hasta que se registre de nuevo.
devices-named = { $kind } “{ $name }”
devices-kind-machine = servidor de trabajo
devices-kind-browser = navegador

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Registrar un dispositivo
devices-tab-browser = Navegador
devices-tab-machine = Servidor de trabajo
devices-code-new = Obtener un código
devices-code-issuing = Obteniendo un código…
devices-code-failed = No se pudo obtener un código.
devices-code-left = Quedan { $time }
devices-code-expired = Caducado
devices-code-again = Obtener otro código
devices-register-browser = Abre Gasho en el dispositivo nuevo y escribe este código.
devices-register-machine = Ejecuta este comando en el equipo que quieres registrar.
devices-register-copy = Copiar código de registro

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Se cerró Claude Code en { $count } conversación. Puedes reabrirla en Gasho desde las conversaciones anteriores, a la izquierda de las pestañas.
   *[other] Se cerró Claude Code en { $count } conversaciones. Puedes reabrirlas en Gasho desde las conversaciones anteriores, a la izquierda de las pestañas.
}
