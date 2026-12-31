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
plugins-runs = Comandos que ejecuta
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
plugins-may-process = Ejecutar comandos
plugins-may-github-read = Leer datos de GitHub
plugins-may-github-write = Escribir en GitHub
plugins-may-files-read = Leer archivos de repositorios
plugins-may-session-read = Leer conversaciones de sesiones
plugins-may-session-ask = Hacer preguntas a una copia de una sesión
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = Permisos: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Falla en algún servidor de trabajo.
plugins-old-daemon = Algún gasho-daemon es demasiado antiguo.
plugins-old-daemons = El gasho-daemon de { $servers } es demasiado antiguo, así que esta versión no funcionará allí. Actualiza primero gasho-daemon.
plugins-old-daemons-of-all = El gasho-daemon de { $servers } es demasiado antiguo, así que las versiones nuevas de estos plugins no funcionarán allí: { $plugins }. Actualiza primero gasho-daemon.
plugins-not-in-catalog = No está en el catálogo de GashoPlugins.
plugins-absorbed = Ahora forma parte de Gasho. Quita el plugin.
plugins-two-themes = Hay dos o más temas activados y el que se usa es { $theme }. Desactiva los que no uses.
plugins-version-needs-api = { $version } necesita la API { $api }.
plugins-needs-api = Este Gasho no puede usarlo (requiere la API { $api }).
plugins-disabled = Está desactivado.
plugins-in-development = En desarrollo (enlazado desde una carpeta)
plugins-web-part = Lo que añade a las pantallas no funciona en la app de escritorio (usa Gasho en un navegador).
plugins-component-views = Lo que añade a las pantallas no funciona en este Gasho (sí funciona en Gasho Canary).

## Its detail

plugins-asks-nothing = No actúa sobre sesiones ni worktrees
plugins-where = Dónde se ejecuta
plugins-where-everywhere = En la app y en todos los servidores de trabajo
plugins-where-app = Solo en la app
plugins-where-hub = En la app y en el servidor de Gasho
plugins-where-hub-and-everywhere = En la app, en el servidor de Gasho y en todos los servidores de trabajo
plugins-where-unknown = También puede ejecutarse fuera de la app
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
plugins-is-missing = El plugin no está instalado.
plugins-is-disabled = El plugin está desactivado.
plugins-api-unsupported = Esta versión de la API de plugins no es compatible.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Este plugin no tiene ningún componente que se ejecute en la app (app).
plugins-part-newer-api = Este Gasho puede ejecutar la parte app de los plugins hasta la API { $api } (este plugin necesita la API { $wanted }).
plugins-part-disabled = { $name } está desactivado.
plugins-part-unavailable = En este equipo no se puede ejecutar la parte app de los plugins.
plugins-part-not-here = En esta pantalla no se puede ejecutar la parte app de los plugins.
plugins-part-no-wasmtime = No se pudo preparar wasmtime: { $error }
plugins-part-no-thread = No se puede crear el hilo del plugin: { $error }
plugins-part-no-runtime = No se puede preparar el entorno de ejecución del plugin: { $error }
plugins-part-stopped = El plugin se detuvo.
plugins-part-panicked = Se detuvo el plugin porque Gasho tuvo un problema al ejecutarlo.
plugins-part-failed = Algo salió mal. Revisa el log de Gasho para ver los detalles.
plugins-component-wrong-shape = El componente no tiene la forma esperada: { $error }
plugins-component-too-large = El componente es demasiado grande ({ $size } B).
plugins-component-unread = No se pudo leer el componente: { $error }
plugins-call-no-answer = El servidor de Gasho no respondió.
plugins-call-not-sent = No se pudo enviar al servidor de Gasho.
plugins-call-bad-json = El valor no es JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Esta vista ya no existe. Vuelve a abrirla.
plugins-view-unknown-part = Esta versión de Gasho no puede mostrar este elemento
plugins-view-bad-tree = El árbol de la vista no tiene la forma esperada.
plugins-view-no-part = La parte del plugin que muestra esta pantalla no está en ejecución.
plugins-view-starting = Iniciando…
plugins-view-old-daemon = El gasho-daemon de este servidor de trabajo es demasiado antiguo para ejecutar este plugin. Actualiza gasho-daemon.
plugins-view-part-failed = No se pudo ejecutar el plugin.
plugins-view-server-missing = No se encuentra el servidor de trabajo de esta pantalla.
plugins-view-server-offline = No se puede mostrar esta pantalla porque no hay conexión con { $server }.
plugins-view-unusable = No se puede mostrar esta pantalla porque { $plugin } no se puede usar en { $server } ({ $why }).
plugins-view-why-old = la versión en ejecución no puede mostrarla
plugins-view-why-not-there = no está instalado
plugins-view-too-many = Hay demasiadas pantallas de plugins abiertas. Cierra las demás.
plugins-view-timed-out = Tardaba demasiado, así que se detuvo.
plugins-view-offline = El servidor de trabajo está sin conexión. Cuando se conecte, podrás seguir donde lo dejaste.
plugins-view-still-loading = La pantalla se está cargando. Espera un momento e inténtalo de nuevo.
plugins-view-not-sent-why = No se pudo enviar. { $why }
plugins-view-hub-lost-unsent = No se pudo enviar: se perdió la conexión con el servidor de Gasho.
plugins-view-server-lost = Se perdió la conexión con el servidor de trabajo, así que se desconoce el resultado.
plugins-view-server-lost-unsent = No se pudo enviar: se perdió la conexión con el servidor de trabajo.
plugins-view-part-lost = El plugin se detuvo, así que se desconoce el resultado.
plugins-view-part-lost-unsent = No se pudo enviar: el plugin se detuvo.
plugins-view-no-terminal = La terminal de esta sesión no está abierta.
plugins-number-between = Escribe un número entre { $min } y { $max }.
plugins-number-at-least = Escribe un número igual o superior a { $min }.
plugins-number-at-most = Escribe un número igual o inferior a { $max }.
plugins-view-board-keys = Mueve la tarjeta con las teclas de flecha y suéltala con Enter. Esc la devuelve a su sitio.
plugins-view-menu = Menú
plugins-view-details = Detalles
plugins-view-pick = Elegir
plugins-view-choose = Elige una opción
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = Quitar { $name }
plugins-view-lines-before = { $count ->
    [one] Mostrar { $count } línea anterior
   *[other] Mostrar { $count } líneas anteriores
}
plugins-view-lines-after = { $count ->
    [one] Mostrar { $count } línea más
   *[other] Mostrar { $count } líneas más
}
plugins-view-bad-image = No se puede leer este formato
plugins-view-filter = Filtrar
plugins-view-create = Crear “{ $name }”
plugins-view-picker-loading = Cargando…
plugins-view-picker-none = No hay coincidencias.
plugins-view-picker-more = Hay más. Sigue escribiendo el nombre.
plugins-view-picker-apply = Aplicar
plugins-view-unknown-server = Servidor de trabajo desconocido: { $server }.
plugins-view-no-session = No se encontró esta sesión ({ $id }). Ha finalizado o el gasho-daemon de su servidor de trabajo no está conectado.
plugins-view-no-worktree = No se encontró este worktree ({ $path }).
plugins-view-one-talk = Una pantalla solo puede mostrar una conversación.
plugins-view-not-managed = Esta sesión no se muestra porque no se creó desde Gasho.
plugins-view-may-not-send = { $plugin } no tiene permiso para enviar mensajes a sesiones (permissions en gasho-plugin.json).
plugins-view-talk-unread = No se pudo leer la conversación: { $why }
plugins-view-talk-waits = La sesión espera tu respuesta. Responde en la pantalla de la sesión.
plugins-view-talk-works = Trabajando…
plugins-no-page = Esta página no existe.
plugins-no-panel = Este panel no existe.
plugins-no-settings = No hay pantalla de ajustes.
plugins-no-tile = Este mosaico no existe.
plugins-no-view = Esta pantalla no existe.
plugins-not-on-server = Este plugin no está instalado en el servidor de Gasho.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = No se pudo mover “{ $session }” ({ $why }).
