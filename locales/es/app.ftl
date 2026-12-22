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
app-notification-open = Abrir

## Before the connection (src/ui/auth.rs)

app-connecting = Conectando con gasho-hub…
app-connect-failed = No se puede conectar con gasho-hub
app-connect-failed-note = Comprueba la URL del servidor y vuelve a conectar.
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

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Inicio
app-worktree-not-listed = Este worktree no está en la barra lateral.
app-worktree-empty = Este worktree no tiene sesiones. Crea una con el + a la derecha de las pestañas o reabre una conversación anterior desde el historial de la izquierda.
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

app-new-name = Nuevo nombre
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
app-no-server-launches = Ningún servidor de trabajo puede crear sesiones.
app-folder-missing = Escribe una carpeta.
app-launched = Sesión creada
app-launched-warning = Sesión creada ({ $warning })
app-launch-failed = No se pudo crear la sesión
app-launch-failed-why = No se pudo crear la sesión: { $error }
app-not-launched = No se pudo crear la sesión.
app-not-launched-in = Nueva sesión en “{ $worktree }”: { $why }
app-unknown-reason = motivo desconocido
app-register-folder-in-panel = Puedes añadir esta carpeta con “Añadir repositorio”, en la barra lateral.
app-register-folder-in-menu = Puedes añadir esta carpeta con “Añadir o quitar repositorios…”, en el menú de filtros.

## The open session (src/ui/mod.rs)

app-result-lost = Se perdió la conexión antes de recibir el resultado. Si no llegó, envíalo de nuevo.
app-refused = gasho-hub no lo aceptó: { $error }
app-send-failed = No se pudo enviar
app-send-failed-why = No se pudo enviar: { $error }
app-not-sent = No se pudo enviar.
app-sent-unknown = Se perdió la conexión con el servidor de Gasho, así que puede que tu prompt no se haya enviado. Si un prompt llega mientras Claude trabaja, aparece en la conversación cuando termina el trabajo. Si no aparece, devuélvelo al campo de mensaje y envíalo de nuevo.
app-sent-unknown-unread = Se perdió la conexión con el servidor de Gasho, así que puede que tu prompt no se haya enviado. Si un prompt llega mientras Claude trabaja, aparece en la conversación cuando termina el trabajo. Desplázate hacia arriba para cargar lo que se dijo mientras no había conexión. Si tampoco está ahí, devuélvelo al campo de mensaje y envíalo de nuevo.
app-hub-connection-lost = Se perdió la conexión con gasho-hub.
app-resume-unknown = Se perdió la conexión, así que puede que la sesión no se haya reanudado.
app-stopped = Interrumpido
app-stop-failed = No se pudo interrumpir
app-task-not-stopped = No se pudo detener.
app-task-stop-failed = No se pudo detener
app-not-answered = No se pudo enviar la respuesta.
app-cancel-failed = No se pudo cancelar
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
app-history-read-failed = No se pudo cargar el historial. { $error }
app-history-resume-failed = No se pudo reanudar. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = No se pudo cerrar sesión: { $error }
app-not-marked-read = No se pudo marcar como leído: { $error }
app-worktree-not-moved = No se pudo mover “{ $worktree }” ({ $reason }).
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

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = El registro de este dispositivo ya no es válido. Regístralo de nuevo.
app-hub-too-old = Este gasho-hub es demasiado antiguo. Su protocolo es { $protocol } y esta app funciona con { $from }–{ $to }.
app-hub-too-new = Esta app GPUI es demasiado antigua. El protocolo de gasho-hub es { $protocol } y esta app funciona con { $from }–{ $to }.
app-hub-url = La URL debe empezar por http:// o https://: { $url }
app-hub-not-there = { $url } no responde como gasho-hub ({ $why }). { $then }
app-hub-not-where-told = { $hub }, la dirección que indicó { $url }, no responde como gasho-hub ({ $why })
app-hub-no-answer = No se puede conectar: { $error }
app-hub-unreachable = No se puede conectar con gasho-hub: { $error }
app-hub-status = { $what } devolvió { $status }
app-hub-status-why = gasho-hub devolvió { $status }: { $why }
app-hub-odd-answer = La respuesta de { $path } no tiene el formato de gasho-hub
app-hub-not-ok = { $path } devolvió ok: false
app-hub-path-unread = No se puede leer { $path }: { $error }
app-hub-not-json = La respuesta de { $path } no es JSON con { "{" }"hub"{ "}" }
app-hub-not-url = El valor de hub en { $path } no es una URL: { $value }
app-hub-no-cookie = La respuesta de gasho-hub no incluye la cookie gasho_device
app-hub-answer-unread = No se puede leer la respuesta: { $error }
app-hub-file-unread = No se pudo leer el archivo ({ $status })
app-hub-file-unread-why = No se pudo leer el archivo ({ $status }): { $why }
app-hub-file-cut = No se pudo leer el archivo completo: { $error }
app-hub-file-too-large = El archivo es demasiado grande (límite: { $limit } MiB)
app-hub-image-failed = No se pudo leer la imagen: { $error }
app-hub-image-unread = No se pudo leer la imagen ({ $status })
app-hub-download-failed = No se pudo descargar el archivo ({ $status })
app-hub-download-failed-why = No se pudo descargar el archivo ({ $status }): { $why }
app-hub-save-cut = No se pudo guardar el archivo completo: { $error }
app-hub-save-not-placed = No se pudo colocar el archivo en su destino: { $error }
app-hub-no-temporary = No se pudo crear un archivo temporal
app-hub-no-temporary-why = No se pudo crear un archivo temporal: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = No se puede conectar con { $url }: { $error }
app-ws-cookie = No se puede poner el token guardado en una cookie
app-ws-no-wait = No se puede preparar la espera del WebSocket: { $error }
app-ws-no-thread = No se puede crear el hilo del WebSocket: { $error }
app-ws-over = La conexión con gasho-hub está cerrada
app-ws-handshake = Se agotó el tiempo del handshake
app-ws-ping = gasho-hub no responde a los pings
app-ws-closed = gasho-hub cerró la conexión
app-ws-closed-code = gasho-hub cerró la conexión ({ $code })
app-ws-closed-why = gasho-hub cerró la conexión ({ $code }: { $reason })
app-ws-kind = No se puede esperar en este tipo de conexión
app-ws-address = No se encuentra ninguna dirección para { $host }
