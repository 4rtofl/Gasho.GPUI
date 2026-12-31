# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count ->
    [one] { $count } llamada a herramienta
   *[other] { $count } llamadas a herramientas
}
conversation-tool-input = Entrada
conversation-tool-result = { $count ->
    [one] Resultado ({ $count } carácter)
   *[other] Resultado ({ $count } caracteres)
}
conversation-tool-error = { $count ->
    [one] Error ({ $count } carácter)
   *[other] Error ({ $count } caracteres)
}
conversation-tool-result-label = Resultado
conversation-tool-no-result = (Aún no hay resultado)
conversation-tool-no-output = (Sin salida)
conversation-tool-failed = Error
conversation-tools-failed = { $count ->
    [one] { $count } error
   *[other] { $count } errores
}
conversation-subagent = Subagente
conversation-copy = Copiar
conversation-copied = Copiado

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = El servidor de trabajo “{ $server }” está sin conexión. El resto se cargará cuando se conecte.
conversation-not-loaded = No se pudo cargar la conversación: { $error }
conversation-empty = Aún no hay mensajes
conversation-loading-older = Cargando mensajes anteriores…

## Lines of the conversation

conversation-unreadable = No se puede mostrar esta línea
conversation-interrupted = Interrumpido
conversation-summarized = Conversación resumida
conversation-link-disabled = Enlace desactivado por seguridad

## What the person sent

conversation-sent = Mensajes que enviaste
conversation-image = Imagen
conversation-pending-command = En cola (se ejecutará cuando termine el trabajo)
conversation-pending-running = Ejecutando…
conversation-pending-message = En cola (se enviará cuando termine el trabajo)
conversation-pending-step = En cola (llegará después del paso actual)

## Files and images

conversation-press-to-show = { $name } (haz clic para ver)
conversation-press-to-save = { $name } (haz clic para guardar)
conversation-press-to-enlarge = { $name } (haz clic para ampliar)
conversation-files-offline = El servidor de trabajo está sin conexión, así que no se pueden guardar archivos.
conversation-media-offline = El servidor de trabajo está sin conexión, así que no se pueden mostrar imágenes ni videos.
conversation-media-files-offline = El servidor de trabajo está sin conexión, así que no se pueden mostrar imágenes ni videos ni guardar archivos.
conversation-files-not-sent = No se pudo enviar: { $error }
conversation-no-reason = (no se registró el motivo)
conversation-image-named = Imagen: { $name }
conversation-image-unsupported = { $name }: No se puede mostrar este formato ({ $type })
conversation-image-missing = { $name }: No se puede mostrar (puede que el archivo se haya eliminado o movido)
conversation-type-unknown = tipo desconocido

## An image over the whole window

conversation-viewer-previous = Anterior (←)
conversation-viewer-next = Siguiente (→)
conversation-viewer-unsupported = No se puede mostrar este formato ({ $type })
conversation-viewer-missing = No se puede mostrar (puede que el archivo se haya eliminado o movido)
conversation-viewer-unreadable = No se pudo leer la imagen. Puede que el archivo ya no exista o que el servidor de trabajo no esté conectado.
conversation-viewer-scale = Zoom
conversation-viewer-fit = Ajustar
conversation-viewer-fit-tip = Ajustar la imagen completa a la vista
conversation-subtasks = Trabajo asignado
conversation-subtask-open = Abrir
conversation-subtask-stop = Detener
conversation-subtask-stopping = Deteniendo…
conversation-subtask-stop-tip = Interrumpe este trabajo. La conversación se conserva y puedes abrirla más tarde
conversation-subtask-not-stopped = No se pudo detener
conversation-subtask-full = Abrir en pantalla completa
conversation-subtasks-given = Tareas delegadas: { $count }
conversation-subtask-working = Trabajando
conversation-subtask-done = Completado
conversation-subtask-stopped = Detenido
conversation-subtask-unfinished = Sin completar
conversation-subtask-not-started = No se pudo iniciar: { $error }
conversation-subtasks-used = Agentes con tareas delegadas
conversation-subtasks-more = { $count } más
