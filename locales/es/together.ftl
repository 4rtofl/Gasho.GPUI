# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Servidor de Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] { $count } servidor de trabajo
   *[other] { $count } servidores de trabajo
}
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } está disponible
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Puedes actualizar: { $names }
# …or does not.
together-summary-can-close = Puedes actualizar: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count ->
    [one] ¿Actualizar { $count } elemento a { $version }?
   *[other] ¿Actualizar { $count } elementos a { $version }?
}
# Where they do not all go to one version.
together-ask-all = { $count ->
    [one] ¿Actualizar { $count } elemento?
   *[other] ¿Actualizar { $count } elementos?
}
together-ask-together = Se actualizan a la vez. No podrás usar Gasho hasta que termine (1–2 minutos). Las sesiones siguen en marcha.
together-ask-back = Lo que no se inicie bien vuelve automáticamente a su versión anterior.
# Only when this app is one of them.
together-ask-app-last = Al final se reabre esta app. Si tienes texto sin enviar, antes se te pregunta.
# The last line of the dialog of one card's update.
together-ask-lock = No podrás usar Gasho hasta que termine.
together-ask-senju = ¿Actualizar gasho-senju en “{ $name }” a { $version }?
together-ask-senju-does = Instala { $version }, cambia a ella y reinicia gasho-senju. Si algo falla, no se cambia nada.
together-ask-senju-meanwhile = Durante el reinicio (unos segundos), las sesiones no pueden controlar este Senju.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] Hay { $count } prompt en cola para enviarse. El cambio se hace después de enviarlo. Si sigue en cola pasados 5 minutos, se cancela la actualización de este servidor de trabajo.
   *[other] Hay { $count } prompts en cola para enviarse. El cambio se hace después de enviarlos. Si alguno sigue en cola pasados 5 minutos, se cancela la actualización de este servidor de trabajo.
}
together-ask-requests = { $count ->
    [one] Hay { $count } solicitud de permiso pendiente. Después del reinicio no podrás responderla desde Gasho, así que hazlo en la terminal o en la app oficial.
   *[other] Hay { $count } solicitudes de permiso pendientes. Después del reinicio no podrás responderlas desde Gasho, así que hazlo en la terminal o en la app oficial.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Ver los cambios en GitHub
together-ask-run = Actualizar

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] Actualizando { $count } elemento
   *[other] Actualizando { $count } elementos
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Actualizando { $name }
# …or does not.
together-lock-title-one-close = Actualizando { $name }
together-lock-sub = No podrás usar Gasho hasta que termine. Las sesiones siguen en marcha.
together-lock-leaving = Reabriendo con { $version }…
together-lock-failed = Algunos no se pudieron actualizar a { $version }
together-lock-failed-sub = { $count ->
    [one] { $count } sigue en la versión anterior
   *[other] { $count } siguen en la versión anterior
}
together-lock-ready = { $version } está lista
together-lock-ready-sub = Si reabres la app, se perderá el texto que no hayas enviado.
together-lock-ready-sub-files = Si reabres la app, se perderán el texto que no hayas enviado y los cambios de archivos que no hayas guardado.
together-lock-done = Actualizado a { $version }
together-lock-later = Más tarde
together-lock-reopen = Reabrir
together-lock-close = Cerrar

## A line of the panel: the step one update is at

together-step-starting = Empezando la actualización
together-step-install = Instalando la nueva versión
together-step-check = Comprobando que se puede iniciar
together-step-check-hub = Comprobando que se puede iniciar y abrir la base de datos
together-step-wait = Esperando a que se envíen los prompts en cola
together-step-drain = Esperando a que terminen los comandos en curso
together-step-restart = Cambiando de versión y reiniciando
together-step-restart-hub = Cambiando de versión y reiniciando
together-step-trial = Probando la nueva versión
# A step this version of the app does not know.
together-step-other = En curso
together-step-download = Descargando { $version } ({ $percent }%)
together-step-checking = Comprobando { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Esperando a que terminen las demás actualizaciones
together-step-ready = { $version } está lista
together-step-leaving = Reabriendo con { $version }…
together-step-done = Actualizado

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = No se pudo actualizar a { $version } ({ $error }). No se cambió nada.
together-failed-plain = No se pudo actualizar a { $version }. No se cambió nada.
together-rolled-back = { $from } no se inició, así que se volvió automáticamente a { $to }.
together-timed-out = La actualización a { $version } no terminó en 10 minutos, así que se dejó de esperar.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = No se pudo empezar la actualización a { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = Ahora está disponible { $version }. Actualiza de nuevo.
together-not-answered = No hubo respuesta.
together-gone = No se pudo actualizar porque se anuló su registro.

## A Senju's card

# In its 「…」.
together-senju-update = Actualizar a { $version }
together-senju-cannot = No se puede actualizar desde Gasho.
