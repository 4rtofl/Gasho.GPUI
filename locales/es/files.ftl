# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Archivos
files-new = Nuevo archivo
files-new-tip = Crear un archivo en esta carpeta
files-edit = Editar
files-edit-tip = Editar este archivo
files-edit-read-only = No se puede escribir en este archivo (solo lectura)
files-stop-editing = Cancelar
files-save-tip = Guardar (Ctrl+S, ⌘S)

## A new file

files-new-name = Nombre del nuevo archivo (se crea en esta carpeta)
files-create = Crear
files-creating = Creando…
files-not-created = No se pudo crear el archivo.
files-name-missing = Escribe un nombre para el archivo.
files-name-spaces = El nombre de un archivo no puede empezar ni terminar con un espacio.
files-name-not-allowed = No se puede usar este nombre.
files-name-slash = El nombre no puede contener /. Para crear el archivo en otra carpeta, abre primero esa carpeta.
files-name-control = El nombre de un archivo no puede contener saltos de línea ni caracteres de control.
files-name-long = El nombre del archivo es demasiado largo.

## The files of a folder

files-empty-folder = Esta carpeta está vacía.
files-truncated = Se muestran los primeros { $count } por nombre.
files-read-at = Cargado: { $time }
files-outside = Fuera de la carpeta
files-outside-tip = No se pueden abrir enlaces que apuntan fuera de la carpeta de la sesión.
files-broken-link = Enlace roto
files-cannot-open = No se puede abrir
files-unsaved = Sin guardar

## A file

files-changed = Actualizado { $time }
files-lines = { $count ->
    [one] { $count } línea
   *[other] { $count } líneas
}
files-crlf = Los saltos de línea de este archivo son CRLF. Se mantienen así al guardarlo.
files-read-only = Solo lectura
files-unsaved-changes = Hay cambios sin guardar
files-saved = Guardado ({ $time })
files-view = Vista previa
files-source = Texto
files-wrap = Ajustar líneas
files-wrap-tip = Ajustar las líneas largas al ancho
files-too-large = Este archivo es demasiado grande para mostrarlo ({ $size }). El límite es de 1 MB para texto y de 5 MB para imágenes.
files-not-text = No es un archivo de texto (es binario o su codificación no es UTF-8), así que no se muestra.
files-empty-file = Este archivo está vacío.
files-encoding-auto = Automática
files-view-only = Solo lectura
files-view-only-tip = Solo se pueden editar y guardar los archivos que se leen correctamente como UTF-8
files-crlf-view-only = Este archivo tiene saltos de línea CRLF.
files-loading = Cargando…
files-line-too-long = Una línea es demasiado larga, así que el texto no se muestra. Si la codificación no es la correcta, elige otra en el campo de arriba.
files-not-text-in-encoding = El archivo no se puede leer como texto, así que no se muestra. Prueba a elegir otra codificación en el campo de arriba.

## Saving a file

files-not-saved = No se pudo guardar el archivo.
files-conflict = Este archivo ha cambiado desde que empezaste a editarlo (puede que lo haya cambiado Claude). Si lo sobrescribes, esos cambios se pierden.
files-conflict-refused = No se guardó el archivo. Ha cambiado desde que empezaste a editarlo (puede que lo haya cambiado Claude). Si lo sobrescribes, esos cambios se pierden.
files-overwrite = Sobrescribir
files-discard-and-reload = Descartar cambios y recargar
files-discard-and-reload-question = ¿Descartar tus cambios y cargar el archivo tal como está ahora?
files-discard-question = ¿Descartar los cambios sin guardar y dejar de editar?
files-leave-title = ¿Salir del sitio?
files-leave-detail = Es posible que los cambios que hiciste no se guarden.
files-leave = Salir
files-view-not-kept = No se pudo guardar cómo se muestran los archivos. { $error }

## A picture

files-image-loading = Cargando la imagen…
files-image-format = No se pueden mostrar imágenes en este formato ({ $type }).
files-image-unreadable = No se pudieron leer los datos de la imagen.
files-image-not-decoded = No se pudo decodificar la imagen. { $error }
files-image-not-read = No se pudo leer como imagen, así que no se muestra.
files-image-too-large = Esta imagen es demasiado grande para mostrarla ({ $size }). El límite para imágenes es de 5 MB.
files-image-previous = Imagen anterior (←)
files-image-next = Imagen siguiente (→)
files-image-scale = Zoom
files-image-fit = Ajustar
files-image-fit-tip = Volver al tamaño en el que cabe la imagen completa

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Volver a la sesión
files-panel-width-not-kept = No se pudo guardar el ancho del panel. { $error }
files-session-not-found = No se encuentra esta sesión. Ha finalizado o el gasho-daemon de { $name } no está conectado.
files-session-not-found-unnamed = No se encuentra esta sesión. Ha finalizado o el gasho-daemon de este servidor de trabajo no está conectado.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = Finalizar shell
files-terminal-opening = Abriendo…
files-terminal-reopen = Reabrir
files-terminal-reconnecting = Reconectando con el servidor de Gasho…
files-terminal-exited = El shell ha finalizado.
files-terminal-exited-code = El shell ha finalizado (código de salida { $code }).
files-terminal-exited-error = La terminal ha finalizado: { $error }
files-terminal-not-opened = No se pudo abrir la terminal.
files-terminal-hub-old = Este gasho-hub no admite terminales. Actualiza gasho-hub.
files-terminal-not-permitted = { $plugin } no tiene permiso para abrir una terminal (permissions en gasho-plugin.json).
files-terminal-server-unknown = No se reconoce este servidor de trabajo.
files-terminal-daemon-old = El gasho-daemon de este servidor de trabajo es demasiado antiguo para abrir una terminal. Actualiza gasho-daemon.
files-terminal-no-session = Esta sesión no está en el servidor de trabajo.
