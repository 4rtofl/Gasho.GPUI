# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } ha terminado
app-notification-error = { $session } se detuvo por un error
app-notification-question = { $session } tiene una pregunta para ti
app-notification-plan = { $session } espera a que apruebes su plan
app-notification-permission = { $session } espera tu permiso
app-notification-idle = { $session } está lista para seguir
app-notice-done = Respuesta completada
app-notice-permission = Espera tu respuesta
app-notice-idle = Listo para seguir
app-notice-error = Se detuvo por un error
app-notification-open = Abrir

## Before the connection (src/ui/auth.rs)

app-connecting = Conectando con el servidor de Gasho…
app-connect-failed = No se puede conectar con el servidor de Gasho
app-connect-failed-note = Gasho lo reintenta automáticamente. Si cambiaste la URL, haz clic en “Reconectar”.
app-server-url = URL del servidor
app-reconnect = Reconectar
app-register-again = Registrar de nuevo
app-register-title = Registrar este dispositivo
app-register-note = Para usar Gasho, registra este dispositivo con un código de registro.
app-registration-code = Código de registro
app-device-name = Nombre de este dispositivo
app-code-how = Obtén un código de registro de una de estas dos formas. Cada código sirve una sola vez y caduca a los 10 minutos.
app-code-by-command = Ejecuta { $command } en el servidor de Gasho
app-code-by-device = En un dispositivo registrado, abre la pantalla Dispositivos de Gasho
app-connects-to = Servidor: { $url }
app-change-server = Cambiar

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = El servidor de Gasho (gasho-hub) tiene una versión anterior a la de esta app, así que algunas cosas no funcionarán bien. Actualiza el servidor de Gasho en la pantalla Dispositivos.
app-outdated = La app GPUI (gasho-gpui) tiene una versión anterior a la del servidor de Gasho, así que algunas cosas no funcionarán bien. Actualiza la app GPUI.
app-open-devices = Abrir Dispositivos
app-open-releases = Ver las versiones de la app GPUI
app-list-unread-newer = No se pudo leer la nueva lista que envió el servidor de Gasho (gasho-hub). Se muestra la lista anterior, así que parte de la información está desactualizada.
app-list-unread-first = No se pudo leer la lista que envió el servidor de Gasho (gasho-hub), así que no se pueden mostrar los servidores de trabajo ni las sesiones.
app-list-unread-update = { $told } Actualiza la app GPUI y el servidor de Gasho a la última versión.
app-list-unread = No se pudo leer la lista.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = { $version } está disponible. Actualiza la app del mismo modo en que la instalaste.
app-update-by-package = { $version } está disponible. Actualiza la app con este comando.
app-update-move-app = { $version } está disponible. Para actualizar desde aquí, mueve { $app }.app a la carpeta Aplicaciones y reabre la app.
app-update-downloading = Descargando { $version } ({ $percent }%)
app-update-checking = Comprobando { $version }…
app-update-ready = { $version } está lista. Si reabres la app, se perderá el texto que no hayas enviado.
app-update-ready-unsaved = { $version } está lista. Si reabres la app, se perderán el texto que no hayas enviado y los cambios de archivos que no hayas guardado.
app-update-leave = Reabrir
app-update-leaving = Reabriendo con { $version }…
app-update-failed = No se pudo actualizar a { $version }. { $why }.
app-update-again = Reintentar
app-update-open-release = Abrir la página de la versión
app-update-did-not-start = { $version } no se inició, así que se volvió a { $this }.
app-update-not-put = No se pudo reemplazar la app por { $version }, así que se reabrió con { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Inicio
app-worktree-not-listed = Este worktree no está en la barra lateral.
app-worktree-empty = Este worktree no tiene sesiones. Crea una con el + a la derecha de las pestañas o reabre una conversación anterior desde el historial de la izquierda.
app-worktree-empty-without-tabs = Este worktree no tiene sesiones. Crea una o reabre una conversación anterior desde el historial, a la izquierda de la fila de arriba.
app-worktree-of-registered = Es un worktree de un repositorio que añadiste, así que seguirá en la barra lateral mientras Git lo incluya en su lista.
app-worktree-of-registered-named = Es un worktree de un repositorio que añadiste ({ $repo }), así que seguirá en la barra lateral mientras Git lo incluya en su lista.
app-worktree-forget = Quitar de la barra lateral
app-session-starting = Creando la sesión. Aparecerá en breve.
app-session-not-gasho = Esta sesión no se muestra porque no se creó desde Gasho.
app-session-missing = No se encuentra esta sesión. Ha finalizado o el gasho-daemon de este servidor de trabajo no está conectado.
app-session-missing-on = No se encuentra esta sesión. Ha finalizado o el gasho-daemon de { $server } no está conectado.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Buscar worktrees, sesiones y acciones
app-palette-none = Nada coincide con “{ $query }”
app-palette-move = Mover
app-palette-run = Ejecutar
app-palette-toggle = Abrir o cerrar
app-palette-actions = Acciones
app-palette-pages = Páginas
app-palette-worktrees = Worktrees
app-palette-sessions = Sesiones
app-palette-open-sidebar = Abrir la barra lateral
app-palette-fold-sidebar = Contraer la barra lateral
app-palette-next = Ir al worktree siguiente
app-palette-no-next = Este es el último worktree de la barra lateral.
app-palette-previous = Ir al worktree anterior
app-palette-no-previous = Este es el primer worktree de la barra lateral.
app-palette-next-session = Ir a la sesión siguiente
app-palette-no-next-session = Esta es la última sesión de la barra lateral.
app-palette-previous-session = Ir a la sesión anterior
app-palette-no-previous-session = Esta es la primera sesión de la barra lateral.
app-palette-delete-session = Eliminar la sesión abierta…
app-palette-no-session = Disponible cuando hay una sesión abierta.
app-palette-new-session = Nueva sesión…
app-palette-repos = Añadir o quitar repositorios…
app-palette-clone = Clonar un repositorio…
app-palette-settings = Ajustes
app-palette-accounts = Cuentas
app-palette-branch = Rama { $branch }
app-palette-folder = Carpeta { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = Nombre del nuevo encabezado
app-heading-name = Nombre del encabezado
app-filter-conversations = Filtrar por prompt o primera línea
app-search-settings = Buscar ajustes
app-login-code = Código
app-api-name = Ejemplo: Servidor de inferencia de la empresa
app-reaction-name = Ejemplo: epic-review
app-folder-name = Ejemplo: my-workspace
app-clone-repo = owner/name o una URL de GitHub
app-clone-folder = Si está vacío, el nombre del repositorio
app-other-answer = Otra (responde con tus palabras)
app-plan-feedback = Di qué hay que cambiar y Claude rehará el plan
app-screen-feedback = Dile a { $agent } por qué o qué hacer en su lugar (opcional)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Para usarlo, configura un modelo y una clave de API en ~/.qwen/ en { $server }.
app-agent-needs-login = Para usarlo, ejecuta { $command } en { $server }.
app-agent-not-checked = No se puede comprobar { $agent } en { $server }.
app-launch-tip = { $action }: { $agent } (clic derecho o pulsación larga para elegir otro agente)
app-folder-missing = Escribe una carpeta.
app-launched = Sesión creada
app-launched-warning = Sesión creada ({ $warning })
app-not-launched = No se pudo crear la sesión.
app-not-launched-in = Nueva sesión en “{ $worktree }”: { $why }
app-unknown-reason = motivo desconocido
app-register-folder-in-panel = Puedes añadir esta carpeta con “Añadir repositorio”, en la barra lateral.
app-register-folder-in-menu = Puedes añadir esta carpeta con “Añadir o quitar repositorios…”, en el menú de filtros.

## The open session (src/ui/mod.rs)

app-send-failed = No se pudo enviar
app-not-sent = No se pudo enviar.
app-task-not-stopped = No se pudo detener.
app-not-answered = No se pudo enviar la respuesta.
app-cancel-failed = No se pudo cancelar.
app-background-not-kept = No se pudo guardar si la lista de segundo plano está abierta. { $error }
app-skills-outdated = El gasho-daemon de este servidor de trabajo es demasiado antiguo para sugerir skills. Actualiza gasho-daemon.
app-skills-failed = No se pudieron cargar las skills: { $error }
app-skills-not-loaded = motivo desconocido
app-skills-loading = Cargando skills…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = No se pueden adjuntar archivos en esta sesión.
app-attach-remove = No se pueden adjuntar archivos en esta sesión. Quita los adjuntos.
app-attach-pick = Elegir archivos para adjuntar
app-attach-pick-failed = No se pudo abrir el selector de archivos: { $error }
app-save-where-failed = No se pudo abrir el cuadro de diálogo para guardar: { $error }
app-file-saved = Guardado: { $path }
app-file-not-saved = No se pudo guardar: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = No se pudieron cargar las conversaciones anteriores.
app-history-not-reopened = No se pudo reabrir la conversación.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = No se pudo cerrar sesión: { $error }
app-worktree-not-moved = No se pudo mover: { $worktrees } ({ $reason }).
app-worktree-not-moved-first = “{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, “{ $worktree }”
app-sidebar-not-kept = No se pudo guardar el estado de la barra lateral. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Disponible
app-agent-logged-out = No has iniciado sesión
app-agent-unknown = No se pudo comprobar
app-agy-missing = No se encuentra agy (ponlo en el PATH o indica su ubicación en GASHO_AGY_BIN)
app-agy-hub-outdated = Actualiza el servidor de Gasho a { $version } o posterior para usarlo

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Abierto
app-ref-draft = Borrador
app-ref-done = Completado
app-ref-not-planned = No planificado
app-ref-merged = Fusionado
app-ref-closed = Cerrado
app-ref-issue-opened = lo abrió el { $date }
app-ref-pr-opened = lo abrió el { $date }
app-ref-pr-merged = · cerrado el { $date }
app-ref-files = { $count ->
    [one] { $count } archivo
   *[other] { $count } archivos
}
app-ref-no-changes = Sin cambios
app-ref-sub-issues = Sub-issues { $done }/{ $total }
app-ref-no-sub-issues = Sin sub-issues
app-ref-comments = { $count ->
    [one] { $count } comentario
   *[other] { $count } comentarios
}
app-ref-closed-on = Cerrado el { $date }
app-ref-missing = No se encuentra #{ $number }
app-ref-failed = No se pudo cargar desde GitHub
app-ref-gh-logged-out = No has iniciado sesión en gh en este equipo. Ejecuta gh auth login en una terminal para verlo.
app-ref-rate-limit = Se alcanzó el límite de la API. Inténtalo de nuevo más tarde.
app-ref-gh-missing = gh no está instalado en este equipo.

## Small parts

app-resize-tip = Arrastra para cambiar el ancho (doble clic para restablecerlo)
app-undo = Deshacer
app-badge = { $count ->
    [one] { $count } sesión espera tu respuesta
   *[other] { $count } sesiones esperan tu respuesta
}
app-desktop-comment = La app nativa de { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = No se puede determinar dónde va el archivo de configuración (define { $variable })
app-config-failed = No se puede leer ni escribir el archivo de configuración: { $error }
app-settings-not-kept = No se pudieron guardar los ajustes. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Este dispositivo no está registrado.
app-hub-shuts-out = El servidor de Gasho no permite conexiones desde la red de este dispositivo. Revisa la configuración del servidor (GASHO_ALLOW_NETS) o usa una URL https://.
app-hub-too-old = Este gasho-hub es demasiado antiguo. Su protocolo es { $protocol } y esta app funciona con { $from }–{ $to }.
app-hub-too-new = Esta app GPUI es demasiado antigua. El protocolo de gasho-hub es { $protocol } y esta app funciona con { $from }–{ $to }.
app-hub-url = La URL debe empezar por http:// o https://: { $url }
app-hub-not-there = { $url } no responde como servidor de Gasho ({ $why }). { $then }
app-hub-not-where-told = { $hub }, la dirección que indicó { $url }, no responde como servidor de Gasho ({ $why })
app-hub-unreachable = No se puede conectar con el servidor de Gasho.
app-hub-status = { $path } devolvió { $status }
app-hub-status-alone = El servidor de Gasho devolvió { $status }
app-hub-status-why = El servidor de Gasho devolvió { $status }: { $why }
app-hub-odd-answer = La respuesta de { $path } no tiene el formato de un servidor de Gasho
app-hub-not-ok = { $path } devolvió ok: false
app-hub-not-json = La respuesta de { $path } no es JSON con { "{" }"hub"{ "}" }
app-hub-not-url = El valor de hub en { $path } no es una URL: { $value }
app-hub-redirect-not-followed = Esta app no cambia automáticamente a la dirección a la que redirige { $path }. Si moviste el servidor, registra de nuevo el dispositivo con la nueva URL.
app-hub-not-followed = Esta app no cambia automáticamente a { $hub }, la dirección que indicó { $path }. Si moviste el servidor, registra de nuevo el dispositivo con la nueva URL.
app-hub-no-cookie = La respuesta del servidor de Gasho no incluye la cookie gasho_device
app-hub-refused-too-often = Demasiados intentos. Espera unos minutos y vuelve a escribir el código.
app-hub-refused-code = El código es incorrecto, ya se ha usado o ha caducado.
app-hub-refused = Error ({ $status }): { $why }
app-hub-answer-unread = No se puede leer la respuesta: { $error }
app-hub-file-unread = No se pudo leer el archivo ({ $status })
app-hub-file-unread-why = No se pudo leer el archivo ({ $status }): { $why }
app-hub-file-cut = No se pudo leer el archivo completo: { $error }
app-hub-file-cut-or-changed = La conexión se cortó o el archivo cambió mientras se leía
app-hub-file-size-unknown = No se pudo saber el tamaño del archivo
app-hub-file-refused = El servidor de trabajo no pudo leer este archivo (403)
app-hub-file-gone = El archivo no existe (se eliminó o se movió)
app-hub-file-offline = No se pudo leer el archivo porque el servidor de trabajo está sin conexión (503)
app-hub-file-no-answer = El servidor de trabajo no respondió (504)
app-hub-file-too-large = El archivo es demasiado grande (límite: { $limit } MiB)
app-hub-image-failed = No se pudo leer la imagen: { $error }
app-hub-image-unread = No se pudo leer la imagen ({ $status })
app-hub-download-failed = No se pudo descargar el archivo ({ $status })
app-hub-download-failed-why = No se pudo descargar el archivo ({ $status }): { $why }
app-hub-save-cut = No se pudo guardar el archivo completo: { $error }
app-hub-save-not-placed = No se pudo colocar el archivo en su destino: { $error }
app-hub-no-temporary = No se pudo crear un archivo temporal
app-hub-no-temporary-why = No se pudo crear un archivo temporal: { $error }
app-hub-no-connection = No se puede conectar con gasho-hub: { $error }
app-hub-component-refused = No se pudo descargar el componente ({ $status })
app-hub-component-refused-why = No se pudo descargar el componente ({ $status }): { $why }
app-hub-component-failed = No se pudo descargar el componente: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = Hay otra actualización en curso. Espera a que termine.
app-update-unreachable = No se puede conectar con el sitio de descarga: { $error }
app-update-status = El sitio de descarga devolvió { $status }
app-update-answer-unread = No se puede leer la respuesta del sitio de descarga: { $error }
app-update-cut = La descarga se interrumpió: { $error }
app-update-no-folder = No se puede crear una carpeta para la actualización: { $error }
app-update-no-lock = No se puede obtener el bloqueo para la actualización: { $error }
app-update-not-written = No se puede guardar la descarga: { $error }
app-update-wrong-size = { $file } ocupa { $came } B, pero el sitio de descarga indica { $told } B
app-update-wrong-sha256 = El SHA-256 de { $file } no coincide con el que indica el sitio de descarga
app-update-not-unpacked = No se puede descomprimir { $file }: { $error }
app-update-bad-path = El archivo comprimido contiene una ruta que lleva fuera de él o un enlace: { $path }
app-update-without-app = { $file } no contiene esta app
app-update-no-program = El archivo comprimido no contiene ningún programa ejecutable
app-update-not-run = No se puede ejecutar la nueva versión: { $error }
app-update-run-failed = No se puede ejecutar la nueva versión ({ $status })
app-update-says-nothing = La nueva versión no indica qué app es
app-update-says-unread = No se puede leer la respuesta de la nueva versión
app-update-other-app = El archivo comprimido contiene { $found }, no { $told }
app-update-not-started = No se puede iniciar el proceso de actualización: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = No se puede conectar con { $url }: { $error }
app-ws-cookie = No se puede poner el token guardado en una cookie
app-ws-no-wait = No se puede preparar la espera del WebSocket: { $error }
app-ws-no-thread = No se puede crear el hilo del WebSocket: { $error }
app-ws-handshake = Se agotó el tiempo del handshake
app-ws-ping = gasho-hub no responde a los pings
app-ws-closed = gasho-hub cerró la conexión
app-ws-closed-code = gasho-hub cerró la conexión ({ $code })
app-ws-closed-why = gasho-hub cerró la conexión ({ $code }: { $reason })
app-ws-cut = Se perdió la conexión con gasho-hub
app-ws-kind = No se puede esperar en este tipo de conexión
app-ws-address = No se encuentra ninguna dirección para { $host }
app-ws-full = No se pudo enviar porque gasho-hub no acepta mensajes
app-ws-too-large = No se pudo enviar el mensaje porque es demasiado grande

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = La página no tiene gashoHost
app-page-version = Las versiones de gashoHost no coinciden (la página: { $page }; esta app: { $app })
app-page-stopped = La app se detuvo: { $error }
app-page-no-reason = La página no indicó el motivo
app-page-no-answer = La página no respondió
app-direct-registers-both = También se registra el gasho-daemon de este equipo y se conservan los encabezados y los ajustes.
app-direct-back = Usar sin registrar
app-direct-moved = El gasho-daemon de este equipo se registró en un servidor de Gasho. Registra también este dispositivo para seguir donde lo dejaste.
app-direct-not-registered = No se pudo registrar el gasho-daemon de este equipo: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = La app de Android no proporcionó ningún host
