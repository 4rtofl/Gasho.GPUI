# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Actualiza gasho-daemon en { $name } a la versión 0.9.0 o posterior para usar esto.
dialogs-working-server = Servidor de trabajo
dialogs-sessions = { $count ->
    [one] { $count } sesión
   *[other] { $count } sesiones
}
dialogs-rename-run = Cambiar nombre
dialogs-renaming = Cambiando…
dialogs-not-renamed = No se pudo cambiar el nombre
dialogs-not-deleted = No se pudo eliminar
dialogs-not-removed = “{ $name }”: { $error }
dialogs-session-gone = No se encontró la sesión

## Registering repositories

dialogs-repos-title = Añadir o quitar repositorios
dialogs-repos-note = Los worktrees de un repositorio que añadas aparecen en la barra lateral aunque no tengan ninguna conversación en Gasho. Cada servidor de trabajo tiene sus propios repositorios.
dialogs-repos-no-server = No hay servidores de trabajo.
dialogs-repos-old = El gasho-daemon de este servidor de trabajo es demasiado antiguo para añadir repositorios. Actualiza gasho-daemon.
dialogs-repos-offline = Los repositorios que añadiste aparecerán aquí cuando haya conexión.
dialogs-repos-none = No se ha añadido ningún repositorio.
dialogs-repos-worktrees = { $count ->
    [one] { $count } worktree
   *[other] { $count } worktrees
}
dialogs-repos-unregister = Quitar
dialogs-repos-unregistering = Quitando…
dialogs-repos-not-unregistered = No se pudo quitar.
dialogs-repos-offered = Repositorios que puedes añadir
dialogs-repos-search = Filtrar por nombre o ruta del repositorio
dialogs-repos-no-match = Ningún repositorio coincide.
dialogs-repos-offers-old = El gasho-daemon de este servidor de trabajo es demasiado antiguo para sugerir repositorios. Actualiza gasho-daemon para ver sugerencias.
dialogs-repos-none-trusted = No hay repositorios Git en las carpetas en las que confía Claude Code.
dialogs-repos-all-registered = Ya añadiste todos los repositorios de las carpetas en las que confía Claude Code.
dialogs-repos-other-folder = Añadir una carpeta que no está en la lista (si es un worktree, o una carpeta con worktrees, se añade su repositorio)
dialogs-repos-register = Añadir
dialogs-repos-not-absolute = Escribe la ruta absoluta de la carpeta.
dialogs-repos-registered = Se añadió { $path }
dialogs-repos-not-registered = No se pudo añadir.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = ¿Quitar este repositorio?
dialogs-repo-unregister-does = Quita { $name } de los repositorios añadidos en { $server }. Sus carpetas y archivos no se eliminan.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree con sesiones ({ $sessions }) seguirá en la lista.
   *[other] { $count } worktrees con sesiones ({ $sessions }) seguirán en la lista.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree sin sesiones desaparecerá de la lista.
   *[other] { $count } worktrees sin sesiones desaparecerán de la lista.
}
dialogs-repo-unregister-run = Quitar
dialogs-repo-unregister-running = Quitando…
dialogs-repo-unregister-failed = No se pudo quitar el repositorio.

## Naming a worktree, and several at once

dialogs-worktree-name-note = La barra lateral muestra este nombre en lugar de la rama, en todos los dispositivos. Borra el nombre para volver a ver la rama.
dialogs-worktree-name-clear = Borrar nombre
dialogs-worktree-names-title = { $count ->
    [one] Cambiar el nombre de { $count } worktree
   *[other] Cambiar el nombre de { $count } worktrees
}
dialogs-worktree-names-note = Reemplaza el texto que busques en todos los nombres actuales (o en la rama, si no hay nombre).
dialogs-worktree-names-search = Buscar
dialogs-worktree-names-replace = Reemplazar por
dialogs-worktree-names-cleared = { $branch } (sin nombre)
dialogs-worktree-names-unchanged = Sin cambios
dialogs-worktree-names-run = { $count ->
    [one] Cambiar { $count } nombre
   *[other] Cambiar { $count } nombres
}

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = ¿Eliminar este worktree?
dialogs-worktree-remove-does = Elimina los archivos del disco (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Finaliza { $count } sesión que hay dentro y elimina los archivos del disco (git worktree remove).
   *[other] Finaliza las { $count } sesiones que hay dentro y elimina los archivos del disco (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Cierra Claude Code en { $count } sesión que hay dentro y elimina los archivos del disco (git worktree remove).
   *[other] Cierra Claude Code en las { $count } sesiones que hay dentro y elimina los archivos del disco (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }Las sesiones que estén trabajando se detendrán a medias.
dialogs-worktree-remove-kept = Las conversaciones se conservan en { $server }.
dialogs-worktree-remove-branch = Eliminar también la rama local { $branch }
dialogs-worktree-remove-forced = Descartar cambios y eliminar
dialogs-worktree-no-branch = (ninguna)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } cambio sin confirmar
   *[other] { $count } cambios sin confirmar
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } commit sin subir
   *[other] { $count } commits sin subir
}
dialogs-worktree-kept = No se eliminó porque tiene { $changes }. Si lo eliminas, eso se perderá.
dialogs-worktree-removing = Se está eliminando.
dialogs-worktree-server-gone = Su servidor de trabajo ya no está en la lista.
dialogs-bulk-remove-title = { $count ->
    [one] ¿Eliminar { $count } worktree?
   *[other] ¿Eliminar { $count } worktrees?
}
dialogs-bulk-remove-kept = Las conversaciones se conservan en sus servidores de trabajo.
dialogs-bulk-remove-left-out = Worktrees que no se eliminarán
dialogs-bulk-remove-branches = Eliminar también sus ramas locales
dialogs-bulk-remove-has = Tiene { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree no se eliminó porque tiene cambios sin confirmar o commits sin subir. Si lo eliminas, eso se perderá.
   *[other] { $count } worktrees no se eliminaron porque tienen cambios sin confirmar o commits sin subir. Si los eliminas, eso se perderá.
}
dialogs-bulk-remove-done = Eliminado
dialogs-bulk-remove-run = { $count ->
    [one] Eliminar { $count } worktree
   *[other] Eliminar { $count } worktrees
}
dialogs-bulk-remove-running = Eliminando… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = ¿Mover a Gasho las conversaciones de este worktree?
dialogs-end-outside-note = Cierra Claude Code en estas conversaciones, abiertas fuera de Gasho (en Orca o en una terminal).
dialogs-end-outside-working = Cierra Claude Code en estas conversaciones, abiertas fuera de Gasho (en Orca o en una terminal). Las que estén trabajando se detendrán a medias.
dialogs-end-outside-kept = Las conversaciones se conservan en { $server }. Puedes reabrir en Gasho las que quieras continuar desde las conversaciones anteriores, a la izquierda de las pestañas.
dialogs-end-outside-run = Cerrar Claude Code
dialogs-end-outside-running = Cerrando…
dialogs-end-outside-failed = No se pudo cerrar Claude Code
dialogs-end-outside-changed = Han cambiado las conversaciones o si están trabajando. Revisa la lista y haz clic de nuevo en “Cerrar Claude Code”.
dialogs-end-outside-none-left = Ya no quedan sesiones fuera de Gasho que finalizar.
dialogs-end-outside-no-server = No se encontró el servidor de trabajo.
dialogs-end-outside-offline = El servidor de trabajo está sin conexión.
dialogs-end-outside-old = Este servidor de trabajo no puede finalizar sesiones fuera de Gasho.

## Forking a session

dialogs-fork-title = Bifurcar
dialogs-fork-note = Crea una sesión nueva en la misma carpeta con la conversación hasta este punto. Puedes seguir usando la sesión original.
dialogs-fork-name = Nombre de la nueva sesión (también se muestra en la app oficial)
dialogs-fork-name-codex = Nombre de la nueva sesión (también se muestra en Codex)
dialogs-fork-name-of = { $name } (bifurcación)
dialogs-fork-name-empty = Escribe un nombre.
dialogs-fork-name-long = El nombre puede tener hasta 60 caracteres.
dialogs-fork-name-control = No se pueden usar saltos de línea ni caracteres de control en el nombre.
dialogs-fork-account-own = { $name } (la misma que la sesión original)
dialogs-fork-run = Bifurcar
dialogs-fork-running = Iniciando…
dialogs-fork-failed = No se pudo bifurcar la sesión.
dialogs-fork-opened = Se abrió la bifurcación.

## Renaming a session

dialogs-session-rename-claude = Cambia el nombre en Gasho y en la app oficial. Se informa a Claude Code con /rename (si está trabajando, cuando termine).
dialogs-session-rename-codex = Cambia el nombre en Gasho y en Codex.
dialogs-session-rename-antigravity = Cambia el nombre en Gasho. El título de la conversación en Antigravity no cambia.
dialogs-session-rename-qwen = Cambia el nombre en Gasho. El título de la conversación en Qwen Code no cambia.
dialogs-session-renamed = Se cambió el nombre.
dialogs-session-not-renamed = No se pudo cambiar el nombre.

## Deleting a session

dialogs-session-remove-title = ¿Eliminar esta sesión?
dialogs-session-remove-does = Quita “{ $name }” de la lista de Gasho.
dialogs-session-remove-does-claude = Cierra Claude Code en “{ $name }” y quita la sesión de la lista de Gasho.
dialogs-session-remove-stops = { " " }Su trabajo se detendrá a medias.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } mensaje en cola no se enviará.
   *[other] { " " }{ $count } mensajes en cola no se enviarán.
}
dialogs-session-remove-kept = La conversación se conserva en { $server }. Puedes reabrirla desde las conversaciones anteriores, a la izquierda de las pestañas.
dialogs-session-remove-kept-terminal = La conversación se conserva en { $server }. Puedes reabrirla con { $command } en una terminal.
dialogs-session-remove-kept-codex = La conversación se conserva en Codex. Puedes abrirla con codex resume en { $server }.
dialogs-session-remove-kept-agent = La conversación se conserva en { $agent }, en { $server }. Puedes reabrirla desde las conversaciones anteriores, a la izquierda de las pestañas (sin las imágenes que enviaste).

## The menus a right click opens

dialogs-menu-rename = Cambiar nombre…
dialogs-menu-delete = Eliminar…
dialogs-menu-unregister = Quitar…
dialogs-menu-unregister-named = Quitar { $name }…
dialogs-menu-worktrees = { $count ->
    [one] { $count } worktree seleccionado
   *[other] { $count } worktrees seleccionados
}
dialogs-menu-worktrees-kept = No se puede eliminar ninguno de los worktrees seleccionados.
dialogs-menu-fork = Bifurcar…
dialogs-menu-pin = Anclar pestaña
dialogs-menu-unpin = Desanclar pestaña
dialogs-menu-account-add = Añadir a { $server }
dialogs-menu-account-add-old = Actualiza gasho-daemon para usarlo
dialogs-menu-account-default = Usar por defecto en { $provider }
dialogs-menu-account-cvp = CVP activado
dialogs-menu-account-cvp-note = Muestra “CVP” junto al nombre del modelo en las sesiones de Opus, Sonnet y Mythos
dialogs-menu-account-remove = Quitar…
dialogs-menu-account-logout = Cerrar sesión…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Confirmación
dialogs-plugin-button-yes = Continuar
