# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Ajustes
settings-none-found = Ningún ajuste coincide.
settings-agents-heading = Por defecto en las sesiones nuevas
settings-agents = Agentes

## 一般

settings-general = General
settings-general-value-on = Enviar con Ctrl+Enter: sí
settings-general-value-off = Enviar con Ctrl+Enter: no
settings-general-words = enviar con Ctrl+Enter línea nueva salto de línea Intro Retorno

settings-ctrl-enter-send = Enviar con Ctrl+Enter
settings-ctrl-enter-send-description = Si está activado, Enter empieza una línea nueva en el campo de mensaje y Ctrl+Enter (⌘+Enter en macOS) envía. Si está desactivado, Enter envía y Shift+Enter empieza una línea nueva. Este ajuste es solo para este dispositivo.
settings-ctrl-enter-send-not-saved = No se pudo guardar cómo se envían los mensajes. { $error }

## 表示

settings-display = Apariencia
settings-display-value = Texto de conversación: { $size }px
settings-display-words = texto de la conversación tamaño letra fuente muestra restablecer por defecto apariencia

settings-theme = Tema
settings-theme-description = Los colores de toda la pantalla. Hasta que elijas un tema, se usan los del plugin de tema que tengas activado. Este ajuste es solo para este dispositivo.
settings-theme-gasho = Gasho (por defecto)
settings-theme-light = Claro
settings-theme-not-saved = No se pudo guardar el tema. { $error }
settings-theme-plugin-note = Puedes elegir un tema en Ajustes, en el apartado “Apariencia”.
settings-theme-words = tema colores combinación de colores

settings-island-header = Mostrar la cabecera como Dynamic Island
settings-island-header-description = La cabecera de la pantalla de la sesión flota sobre la conversación como una Dynamic Island. Normalmente está contraída y se abre al poner el puntero encima. Este ajuste es solo para este dispositivo.
settings-island-header-not-saved = No se pudo guardar el ajuste de la cabecera. { $error }

settings-text-size = Tamaño del texto de la conversación
settings-text-size-description = El texto de la conversación en la pantalla de la sesión. El campo de mensaje no cambia. Este ajuste es solo para este dispositivo.
settings-text-size-description-plugins = El texto de la conversación en la pantalla de la sesión y el que lees en las pantallas de los plugins. El campo de mensaje y los botones no cambian. Este ajuste es solo para este dispositivo.
settings-text-size-standard = { " " }(por defecto)
settings-text-size-reset = Restablecer
settings-text-size-smaller = Más pequeño
settings-text-size-larger = Más grande
settings-text-size-sample = Muestra
settings-text-size-not-saved = No se pudo guardar el tamaño del texto. { $error }

settings-sample-request = A veces no se puede pulsar el botón de iniciar sesión. Averigua por qué y arréglalo
settings-sample-cause = La causa era la condición que desactiva el botón. Una dirección de correo con **espacios** delante o detrás se consideraba no válida.
settings-sample-trimmed = Ahora se quitan los espacios de delante y de detrás antes de comprobarla
settings-sample-tested = Añadí una prueba de `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Acerca de { $title }

## 通知

settings-notifications = Notificaciones
settings-notifications-on = { $count ->
    [one] Activadas · { $count } tipo
   *[other] Activadas · { $count } tipos
}
settings-notifications-off = Desactivadas
settings-notifications-words = campana notificaciones de escritorio notificar en este dispositivo notificaciones en Inicio completado espera tu respuesta listo para seguir error

settings-notify = Notificar en este dispositivo
settings-notify-description = Mientras Gasho está abierto, las notificaciones del sistema solo muestran el nombre de la sesión y el tipo de notificación, nunca el contenido de la conversación. No se notifica en este dispositivo mientras Gasho está en primer plano. Este ajuste es solo para este dispositivo.
settings-notify-choose = Actívalo para elegir de qué quieres recibir notificaciones.
settings-notify-not-saved = No se pudieron guardar los ajustes de notificaciones. { $error }
settings-notify-not-shown = No se pudo mostrar una notificación en este dispositivo: { $why }

settings-home-notify = Notificaciones en Inicio
settings-home-notify-description = Los tipos que aparecen en la lista de Inicio, en el número junto a “Inicio” y en las campanas de la barra lateral y las pestañas. Las notificaciones de los tipos que desactives se conservan. Las que llegan a este dispositivo se deciden en “Notificar en este dispositivo”. Igual en todos los dispositivos.

settings-notify-done = Completado
settings-notify-done-note = Cuando el agente termina su respuesta
settings-notify-permission = Espera tu respuesta
settings-notify-permission-note = Cuando una solicitud de permiso, una pregunta o un plan necesita tu respuesta
settings-notify-idle = Listo para seguir
settings-notify-idle-note = Cuando no escribes nada durante un rato después de una respuesta
settings-notify-error = Error
settings-notify-error-note = Cuando una sesión se detiene por un error

## The agents' defaults

settings-agent-default = Por defecto en { $agent }
settings-no-effort = Sin Effort
settings-claude-words = agente por defecto modelo por defecto Effort por defecto Opus Fable Sonnet Haiku
settings-agent-words = agente por defecto modelo Effort
settings-qwen-words = agente por defecto modelo Effort sin pensar
settings-defaults-words = agente por defecto modelo Effort precios

settings-default-agent = Usar como agente por defecto
settings-default-agent-claude = “+” inicia Claude Code. Se desactiva cuando eliges otro agente por defecto. Igual en todos los dispositivos.
settings-default-agent-other = “+” inicia { $agent }, o Claude Code si el servidor de trabajo no puede usar { $agent }. Desactívalo para volver a Claude Code. Igual en todos los dispositivos.
settings-defaults-agent = Agente por defecto
settings-defaults-agent-description = El agente que inicia “+”. Si el servidor de trabajo no puede usar el agente que elijas, se inicia Claude Code. Igual en todos los dispositivos.
settings-defaults-claude-description = El modelo y el Effort de las sesiones nuevas de Claude Code, ya se creen desde la pantalla, desde un plugin o con gasho-daemon session launch. Si el modelo no tiene ese Effort, la sesión se crea con el más parecido que tenga. Una vez creada la sesión, puedes cambiar ambos en el campo de mensaje. No se usan al reabrir o bifurcar una sesión. Igual en todos los dispositivos.
settings-defaults-pick-model = Elegir un modelo
settings-defaults-models = Modelos de { $agent }
settings-defaults-price = Entrada ${ $input } · Salida ${ $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = El modelo de las sesiones nuevas de Claude Code, ya se creen desde la pantalla, desde un plugin o con gasho-daemon session launch. Una vez creada la sesión, puedes cambiar su modelo en el campo de mensaje. No se usa al reabrir o bifurcar una sesión. Igual en todos los dispositivos.
settings-claude-effort-description = El Effort de las sesiones nuevas de Claude Code. Si el modelo no lo tiene, la sesión se crea con el más parecido que tenga. No se usa al reabrir o bifurcar una sesión. Igual en todos los dispositivos.
settings-agent-model-description = El modelo y el Effort de las sesiones nuevas de { $agent }, ya se creen desde la pantalla, desde un plugin o con gasho-daemon session launch. Si el { $agent } del servidor de trabajo no tiene alguno de los dos, la sesión se crea sin él y se avisa en la pantalla. No se usan al reabrir o bifurcar una sesión. Igual en todos los dispositivos.
settings-agent-model-description-near = El modelo y el Effort de las sesiones nuevas de { $agent }, ya se creen desde la pantalla, desde un plugin o con gasho-daemon session launch. Si el { $agent } del servidor de trabajo no tiene el modelo, la sesión se crea sin él. Si el modelo no tiene ese Effort, se usa el más parecido. En ambos casos se avisa en la pantalla. No se usan al reabrir o bifurcar una sesión. Igual en todos los dispositivos.

settings-model-own = Según la configuración de { $agent } en el servidor de trabajo
settings-model-not-listed = No está en la lista
settings-model-not-anywhere = No está en la lista de ningún servidor de trabajo
settings-model-not-on-pro = No disponible en el plan Pro
settings-more-models = Otros modelos
settings-no-fable-on-pro = No se puede usar Fable en un servidor de trabajo con el plan Pro. Aunque Fable sea el modelo por defecto, allí las sesiones se crean con el modelo por defecto de Claude Code.
settings-no-models-yet = Abre una sesión de { $agent } y podrás elegir aquí entre los modelos de { $agent }.

settings-claude-effort-own = Se usa la configuración de Claude Code en el servidor de trabajo (effortLevel).
settings-agent-effort-own = Se usa la configuración de { $agent }.
settings-model-without-effort = { $model } no tiene niveles de Effort.
settings-effort-none = Sin pensar
settings-effort-none-note = Responde sin pensar
settings-effort-minimal-note = Responde sin apenas pensar
settings-effort-ultra-note = Piensa al máximo y reparte el trabajo por su cuenta

settings-default-model-gone = El modelo por defecto “{ $model }” no está en la lista de { $agent } de ningún servidor de trabajo. Las sesiones se crean con el modelo por defecto de { $agent }.
settings-default-effort-without = { $model } no tiene niveles de Effort. Las sesiones se crean sin el Effort por defecto “{ $effort }”.
settings-default-effort-near = { $model } no tiene el Effort por defecto “{ $effort }”. Las sesiones se crean con el más parecido que tenga.
settings-default-effort-not-on-model = El Effort por defecto “{ $effort }” no se puede usar con { $model }. Las sesiones se crean con el Effort por defecto de { $agent }.
settings-default-effort-not-on-any = El Effort por defecto “{ $effort }” no se puede usar con ningún modelo de { $agent }. Las sesiones se crean con el Effort por defecto de { $agent }.

## サイドバー

settings-sidebar = Barra lateral
settings-sidebar-value-no-headings = Sin encabezados de worktrees
settings-sidebar-value-headings = { $count ->
    [one] { $count } encabezado de worktrees
   *[other] { $count } encabezados de worktrees
}
settings-sidebar-value-items = { $count ->
    [one] { $count } elemento · ocultos: { $hidden }
   *[other] { $count } elementos · ocultos: { $hidden }
}
settings-sidebar-words = encabezados de worktrees tus propios estados elementos de la barra lateral reordenar más herramientas restaurar el orden original

settings-item-look = Aspecto de los elementos de la barra lateral
settings-item-look-description = Cómo se muestran los elementos de la parte superior de la barra lateral, de Inicio a Ajustes. Este ajuste es solo para este dispositivo.
settings-item-look-names = Con nombres
settings-item-look-standard = (por defecto)
settings-item-look-tiles = Solo iconos
settings-item-look-not-saved = No se pudo guardar el aspecto de los elementos de la barra lateral. { $error }
settings-item-look-words = aspecto de los elementos de la barra lateral con nombres solo iconos mosaicos

settings-items = Elementos de la barra lateral
settings-items-description = Arrastra o usa ↑↓ para reordenar. Si desactivas un elemento añadido por un plugin, se oculta de la barra lateral; podrás abrirlo desde “Más herramientas”, encima de “Ajustes”. Igual en todos los dispositivos.
settings-items-reset = Restaurar el orden original
settings-items-drag = Arrastra para reordenar
settings-items-show = Mostrar { $item } en la barra lateral
settings-items-of-gasho = Parte de Gasho
settings-items-of-plugin = Plugin { $plugin }
settings-items-of-plugin-hidden = Plugin { $plugin } · En “Más herramientas”
settings-items-more = Más herramientas
settings-items-more-holds = { $count ->
    [one] Contiene { $count } elemento oculto. Siempre encima de “Ajustes”
   *[other] Contiene { $count } elementos ocultos. Siempre encima de “Ajustes”
}
settings-items-more-empty = Solo aparece cuando hay elementos ocultos
settings-items-last = Siempre al final

settings-headings = Encabezados de worktrees
settings-headings-description = Los encabezados que se usan cuando la barra lateral agrupa los worktrees por “Tus propios estados”. Para ver los encabezados en este orden, abre el menú ▤ de la lista de worktrees de la barra lateral y agrupa por “Tus propios estados”. Arrastra un worktree a un encabezado para ponerlo ahí. Los worktrees que no hayas puesto en ningún encabezado, y los de un encabezado eliminado, aparecen al final, en “Otros”. Los encabezados y sus worktrees son iguales en todos los dispositivos.
settings-headings-count = { $count ->
    [one] { $count } encabezado
   *[other] { $count } encabezados
}
settings-headings-none = Aún no hay encabezados. Todos los worktrees aparecen en “Otros”.
settings-headings-add = Añadir encabezado
settings-headings-delete = Eliminar
settings-headings-too-long = El nombre de un encabezado puede tener hasta { $max } caracteres.
settings-move-up = Subir
settings-move-down = Bajar

## プラグイン

settings-plugins = Plugins
settings-plugins-words = ajustes de plugins
settings-orchestration-words = orquestación orquestador modelos para cada rol candidatos Effort añadir un rol cuando queda poco uso límite puntos fuertes de los modelos restablecer

## バージョン

settings-versions = Versiones
settings-versions-words = versiones gasho-hub gasho-daemon gasho-gpui API de plugins copiar actualizar
settings-versions-hub = Servidor de Gasho (gasho-hub)
settings-versions-build = Compilación de la app
settings-versions-plugin-api = API de plugins
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = API de plugins { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Copiar versiones
settings-versions-copied = Copiado
settings-versions-update = Actualizar a { $version }
settings-versions-newer = { $version } está disponible
settings-versions-open-updates = Abrir las actualizaciones en la pantalla Dispositivos

## ログ

settings-logs = Logs
settings-logs-words = log registro error aviso exportar
settings-logs-source = Log que se muestra
settings-logs-level = Nivel
settings-logs-level-all = Todos los niveles
settings-logs-level-info = Información y superiores
settings-logs-level-warn = Avisos y superiores
settings-logs-level-error = Solo errores
settings-logs-since = Primer día
settings-logs-since-all = Desde el principio
settings-logs-since-day = Desde: { $day }
settings-logs-until = Último día
settings-logs-until-all = Hasta lo más reciente
settings-logs-until-day = Hasta: { $day }
settings-logs-search = Filtrar por palabras
settings-logs-refresh = Volver a cargar
settings-logs-export = Exportar
settings-logs-offline = No se puede leer el log porque no hay conexión.
settings-logs-outdated = Para leer el log, actualiza: { $programs }
settings-logs-off = El log está desactivado en la configuración.
settings-logs-unreadable = No se pudo leer el log.
settings-logs-no-answer = No llegó ninguna respuesta.
settings-logs-none = Ninguna línea coincide.
settings-logs-empty = Todavía no hay logs.
settings-logs-end = No hay logs más antiguos.
settings-logs-searched = Ninguna línea coincide hasta aquí.
settings-logs-search-on = Seguir buscando
settings-logs-skipped = Líneas que no se pudieron leer: { $count }
settings-logs-saved = Guardado: { $file }
settings-logs-not-saved = No se pudo guardar: { $error }

## モニタ

settings-monitor = Monitor
settings-monitor-words = hardware monitor CPU GPU memoria disco red carga uso
settings-monitor-every = Se actualiza cada 2 segundos
settings-monitor-outdated = Actualiza gasho-daemon y el servidor de Gasho para verlo.
settings-monitor-outdated-direct = Actualiza gasho-daemon para verlo.
settings-monitor-behind = La actualización se detiene mientras la ventana está detrás de otra.
settings-monitor-stopped = La actualización se ha detenido.
settings-monitor-cores = { $count ->
    [one] { $count } núcleo
   *[other] { $count } núcleos
}
settings-monitor-load = Carga { $load }
settings-monitor-disk = Disco
settings-monitor-network = Red
settings-monitor-read = Lectura { $speed }
settings-monitor-written = Escritura { $speed }
settings-monitor-received = Recibido { $speed }
settings-monitor-sent = Enviado { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Máximo { $speed }
settings-monitor-graph = Últimos 5 minutos: { $values }
settings-monitor-range = de { $low } a { $high }
settings-monitor-gpus-unreadable = No se pueden leer los valores de la GPU
settings-monitor-no-gpu = No hay GPU
settings-monitor-gpu-driver = No se puede leer el uso porque nvidia-smi no está disponible
settings-monitor-gpu-permission = No se puede leer el uso sin permiso
settings-monitor-gpu-unsupported = No se puede leer el uso de esta GPU
settings-monitor-unreadable = No se puede leer
settings-monitor-disk-space-unreadable = No se puede leer el espacio usado
settings-monitor-disk-speed-unreadable = No se puede leer la velocidad de lectura y escritura

## Errors

settings-file-missing = No se encontró el archivo de configuración.
settings-not-saved = No se pudo guardar: { $error }
settings-refused = El servidor de Gasho lo rechazó.
settings-no-answer = No llegó ninguna respuesta.
