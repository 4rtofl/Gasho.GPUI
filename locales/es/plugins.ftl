# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Plugins
plugins-search = Buscar por nombre o función
plugins-tab-installed = Instalados
plugins-tab-find = Explorar
plugins-tab-updates = Actualizaciones
plugins-none-match = Ningún plugin coincide.
plugins-none-to-update = No hay plugins que actualizar.
plugins-none-installed = Aún no hay plugins instalados.
plugins-no-catalog = No hay catálogo de GashoPlugins.
plugins-catalog-loading = Cargando el catálogo…
plugins-catalog-empty = GashoPlugins no tiene plugins.
plugins-catalog-not-loaded = El catálogo aún no se ha cargado.
plugins-on-server = Los plugins instalados en el servidor de Gasho.
plugins-catalog-failed = No se pudo cargar el catálogo: { $why }

## Updating them all

plugins-update-all = Actualizar todo ({ $count })
plugins-updating-all = Actualizando ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] ¿Actualizar { $count } plugin?
   *[other] ¿Actualizar { $count } plugins?
}
plugins-update-all-how = Las versiones nuevas se descargan de GashoPlugins y se instalan una a una. Cada una empieza a funcionar al instante, en las pantallas abiertas y en gasho-daemon.
plugins-update-all-failed-one = Si un plugin no se puede actualizar, se deja como está y se sigue con los demás.
plugins-update-all-leaving = Si sales de esta pantalla, termina el plugin que se está actualizando, pero los siguientes no se actualizan.
plugins-confirm-update = Actualizar

## A card and its button

plugins-actions = { $count ->
    [one] { $count } acción
   *[other] { $count } acciones
}
plugins-asks = Lo que le pide a Gasho
plugins-install = Instalar
plugins-installing = Instalando…
plugins-installed = Instalado
plugins-is-installed = Instalado
plugins-update = Actualizar
plugins-updating = Actualizando…
plugins-updated = Actualizado

## What a plugin may do, one to a line

plugins-may-input = Enviar mensajes a sesiones
plugins-may-launch = Crear sesiones
plugins-may-remove-session = Eliminar sesiones
plugins-may-remove-worktree = Eliminar worktrees
plugins-may-notification = Recibir notificaciones de sesiones
plugins-may-terminal = Abrir terminales
plugins-permissions = Permisos: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Falla en algún servidor de trabajo.
plugins-old-daemon = Algún gasho-daemon es demasiado antiguo.
plugins-not-in-catalog = No está en el catálogo de GashoPlugins.
plugins-absorbed = Ahora forma parte de Gasho. Quita el plugin.
plugins-two-themes = Hay dos o más temas activados y el que se usa es { $theme }. Desactiva los que no uses.
plugins-version-needs-api = { $version } necesita la API { $api }.
plugins-needs-api = Este Gasho no puede usarlo (requiere la API { $api }).
plugins-disabled = Está desactivado.
plugins-in-development = En desarrollo (enlazado desde una carpeta)
plugins-web-part = Lo que añade a las pantallas no funciona en la app de escritorio (usa Gasho en un navegador).

## Its detail

plugins-asks-nothing = No actúa sobre sesiones ni worktrees
plugins-where = Dónde se ejecuta
plugins-where-everywhere = En la app y en todos los servidores de trabajo
plugins-where-app = Solo en la app
plugins-open-settings = Abrir los ajustes de este plugin
plugins-enabled-at-once = Se activa en cuanto se instala.
plugins-detail-installing = Instalando…
plugins-detail-updating = Actualizando…
plugins-detail-changing = Cambiando…
plugins-update-to = Actualizar a v{ $version }
plugins-enable = Activar
plugins-disable = Desactivar
plugins-remove = Quitar
plugins-remove-link = Quitar (eliminar el enlace)
plugins-disabled-everywhere = Está desactivado, así que no se ejecuta en ningún servidor de trabajo.
plugins-no-working-servers = Aún no hay servidores de trabajo registrados.

## How its part on a working server stands

plugins-state-running = En ejecución
plugins-state-stopped = Iniciando
plugins-state-off = Desactivado
plugins-state-old = gasho-daemon desactualizado
plugins-state-failed = Error

## Before it is installed

plugins-install-ask = ¿Instalar { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Se activa en cuanto se instala. Los plugins se ejecutan con los mismos permisos que las pantallas de Gasho.
plugins-install-servers = La parte que se ejecuta en servidores de trabajo lo hace en todos, incluidos los que registres más adelante.

## Removing it, with 元に戻す

plugins-removed = Se quitó { $name }
plugins-restored = Se restauró { $name }

## Its settings

plugins-setting-shared = Compartido por todos los dispositivos
plugins-not-a-number = Escribe un número.

## Errors

plugins-not-installed-now = No se pudo instalar.
plugins-not-updated = No se pudo actualizar.
plugins-not-updated-to = No se pudo actualizar a { $version }.
plugins-not-removed = No se pudo quitar.
plugins-failed-why = { $failed } { $why }
plugins-waiting = Hay otro cambio en curso.
plugins-is-missing = El plugin no está instalado.
plugins-is-disabled = El plugin está desactivado.
plugins-api-unsupported = Esta versión de la API de plugins no es compatible.
plugins-result-unknown = Se perdió la conexión con el servidor de Gasho, así que se desconoce el resultado.
