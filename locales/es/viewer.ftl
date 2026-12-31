# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Abrir en el visor
viewer-close = Cerrar (Esc)
viewer-open-elsewhere = Abrir en otra aplicación
viewer-open-elsewhere-tip = Guardarlo en este dispositivo como solo lectura y abrirlo en la aplicación por defecto del sistema
viewer-opening = Abriendo…
viewer-opened = El archivo se envió a otra aplicación. Si no se abre, abre tú el archivo guardado: { $file }
viewer-not-opened = No se pudo abrir el archivo en otra aplicación: { $error }
viewer-folder-not-made = No se pudo crear una carpeta para guardarlo: { $error }
viewer-save = Guardar
viewer-save-tip = Guardar en este dispositivo
viewer-save-tip-busy = Se está guardando otro archivo. Podrás guardar este cuando termine.
viewer-saving = Guardando…
viewer-kind = Archivo { $extension }
viewer-kind-unknown = Archivo
viewer-loading = Cargando…
viewer-empty = Este archivo está vacío.
viewer-offline = No se puede leer el archivo porque el servidor de trabajo está sin conexión. Vuelve a abrirlo cuando se conecte.
viewer-too-large = Este archivo ocupa más de 50 MB, así que no se muestra su contenido. Pulsa “Guardar” para guardarlo en este dispositivo.
viewer-text-too-large = Este archivo es demasiado grande, así que no se muestra su contenido. El límite para texto es de 1 MB.
viewer-not-shown = No se puede mostrar el contenido de los archivos de este formato.
viewer-not-shown-large = No se puede mostrar el contenido de los archivos de este formato. (El límite para archivos de texto es de 1 MB.)
viewer-not-text = No se puede mostrar el contenido porque no se puede leer como texto UTF-8. El archivo tiene otra codificación o no es texto.
viewer-reader-stopped = No se pudo abrir el archivo. El proceso que lee el contenido se detuvo a medias.
viewer-timed-out = No se pudo abrir el archivo. Tras 30 segundos aún no se había leído el contenido, así que se detuvo la lectura.
viewer-given-up = Se detuvo la lectura del archivo.

## A 3D model

viewer-model-broken = No se pudo abrir el archivo porque está dañado.
viewer-model-empty = No se puede mostrar porque el archivo no contiene superficies 3D.
viewer-model-too-fine = No se puede mostrar porque el modelo es demasiado detallado.
viewer-model-too-complex = No se puede mostrar porque el modelo es demasiado complejo.
viewer-model-version = No se pueden mostrar archivos glTF { $version }. Solo se admite la versión 2.
viewer-model-needs = No se puede mostrar porque el archivo usa { $name }, que no es compatible.
viewer-model-elsewhere = No se puede mostrar porque parte del contenido está en otro archivo.
viewer-model-size = Profundidad { $depth } × anchura { $width } × altura { $height }
viewer-model-size-meters = Profundidad { $depth } × anchura { $width } × altura { $height } m
viewer-model-size-tip = El archivo no indica la unidad de las longitudes ni qué lado es arriba. La mayoría de los programas de impresión 3D las leen en mm. El modelo se muestra con { $up } hacia arriba.
viewer-model-size-meters-tip = Las longitudes se leen en metros, como establece glTF. Algunos programas las exportan en mm sin convertirlas.
viewer-model-triangles = Triángulos: { $count }
viewer-model-pictures-missing = Las texturas que no se pueden leer se muestran como colores lisos.
viewer-model-front = Frente
viewer-model-front-tip = Ver de frente, con el modelo entero a la vista
viewer-model-top = Arriba
viewer-model-top-tip = Ver desde arriba, con el modelo entero a la vista
viewer-model-side = Lado
viewer-model-side-tip = Ver desde la derecha, con el modelo entero a la vista
viewer-model-flat-tip = El modelo es plano y no se ve desde este lado

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Sin nombre indicado
viewer-font-weight = Grosor
viewer-font-weights = { $min }–{ $max } (se muestra en { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Creada por
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Licencia
viewer-font-not-said = No se indica
viewer-font-field = Escribe un texto de muestra
viewer-font-absent = No están en esta fuente: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = letras latinas
viewer-font-digits = números
viewer-font-hiragana = hiragana
viewer-font-kanji = kanji
viewer-font-missing = □ indica un carácter que esta fuente no tiene.
viewer-font-colored = Los caracteres dibujados en color o como imágenes no se pueden mostrar correctamente.
viewer-font-broken = No se pudo abrir el archivo. Está dañado o no es un archivo de fuente.
viewer-font-only-images = No se pueden mostrar las fuentes cuyos caracteres son imágenes.
viewer-font-too-detailed = No se puede mostrar esta fuente porque sus caracteres tienen demasiado detalle.
viewer-font-text-too-long = No se puede mostrar un texto tan largo porque los caracteres de la fuente tienen mucho detalle. Prueba con un texto más corto.

viewer-book-broken = No se pudo abrir el archivo. Está dañado o no es un archivo EPUB.
viewer-book-drm = No se puede abrir este libro electrónico porque está protegido con DRM, que impide copiarlo.
viewer-book-no-chapter = No se puede mostrar el texto porque no se puede leer el archivo de este capítulo.
viewer-book-empty-chapter = Este capítulo no tiene texto que mostrar.
viewer-book-broken-chapter = El archivo de este capítulo está dañado, así que solo se muestra la parte que se pudo leer.
viewer-book-long-chapter = Este capítulo es largo, así que solo se muestra la primera parte.
viewer-book-many-pictures = Algunas imágenes no se muestran porque este capítulo tiene muchas o tardan demasiado en dibujarse.
viewer-book-no-picture = No se puede mostrar la imagen
viewer-book-no-picture-named = No se puede mostrar la imagen: { $name }
viewer-book-chapter = Capítulo { $number }
viewer-book-contents = Índice
viewer-book-text = Texto
viewer-book-previous = Capítulo anterior
viewer-book-next = Capítulo siguiente
viewer-book-smaller = Reducir el texto
viewer-book-larger = Ampliar el texto

viewer-json-search = Buscar nombres y valores
viewer-json-not-found = No se encontró
viewer-json-previous = Anterior
viewer-json-next = Siguiente
viewer-json-copy-path = Copiar ruta
viewer-json-copy-value = Copiar valor
viewer-json-copied = Copiado
viewer-json-line-broken = No se puede leer como JSON
viewer-json-broken = La sintaxis JSON es incorrecta en la línea { $line }. El archivo se muestra como texto.
viewer-json-broken-large = La sintaxis JSON es incorrecta en la línea { $line }. Solo los archivos de hasta 1 MB pueden mostrarse como texto.
viewer-json-too-many = Este archivo tiene más de 600.000 elementos, así que no se muestra su contenido.
viewer-json-too-large = Este archivo es demasiado grande, así que no se muestra su contenido. Un JSON puede tener hasta 10 MB.
viewer-notebook-not-one = Este no es un Jupyter Notebook válido. El archivo se muestra como texto.
viewer-notebook-not-one-large = Este no es un Jupyter Notebook válido. Solo los archivos de hasta 1 MB pueden mostrarse como texto.
viewer-notebook-old = Este Jupyter Notebook tiene un formato antiguo (nbformat 3 o anterior), así que no se puede mostrar en celdas. El archivo se muestra como texto.
viewer-notebook-old-large = Este Jupyter Notebook tiene un formato antiguo (nbformat 3 o anterior), así que no se puede mostrar en celdas. Solo los archivos de hasta 1 MB pueden mostrarse como texto.
viewer-notebook-empty = Este notebook no tiene celdas.
viewer-notebook-more-cells = { $count ->
    [one] El notebook es grande, así que no se muestra { $count } celda más.
   *[other] El notebook es grande, así que no se muestran { $count } celdas más.
}
viewer-notebook-large-cell = Esta celda es demasiado grande, así que no se muestra.
viewer-notebook-more-results = { $count ->
    [one] Hay demasiados resultados, así que no se muestra { $count } más.
   *[other] Hay demasiados resultados, así que no se muestran { $count } más.
}
viewer-notebook-more-lines = { $count ->
    [one] El texto es demasiado largo, así que no se muestra { $count } línea más.
   *[other] El texto es demasiado largo, así que no se muestran { $count } líneas más.
}
viewer-notebook-html-cell = Esta celda es HTML, así que no se puede mostrar aquí.
viewer-notebook-html-cell-pictures = Esta celda es HTML, así que aquí solo se muestran sus imágenes.
viewer-notebook-html-attachment = Este adjunto es HTML, así que no se puede mostrar aquí.
viewer-notebook-html-attachment-pictures = Este adjunto es HTML, así que aquí solo se muestran sus imágenes.
viewer-notebook-html-result = Este resultado es HTML, así que no se puede mostrar aquí.
viewer-notebook-html-result-pictures = Este resultado es HTML, así que aquí solo se muestran sus imágenes.
viewer-notebook-attachment-not-shown = Este adjunto ({ $type }) no se puede mostrar aquí.
viewer-notebook-result-not-shown = Este resultado ({ $type }) no se puede mostrar aquí.
viewer-notebook-picture-too-large = La imagen es demasiado grande para mostrarla.
viewer-notebook-picture-not-read = No se pudo mostrar la imagen.
viewer-frames-play = Reproducir
viewer-frames-stop = Detener
viewer-frame-previous = Fotograma anterior
viewer-frame-next = Fotograma siguiente

viewer-play = Reproducir
viewer-pause = Pausar
viewer-sound-not-played = No se puede reproducir el sonido. { $why }
viewer-sound-broken = No se puede reproducir este sonido. El archivo está dañado o su formato no es compatible.
viewer-sound-timed-out = Tras 30 segundos aún no se había leído el sonido, así que se detuvo la lectura.
viewer-sound-reader-stopped = El proceso que lee el sonido se detuvo a medias.
viewer-sound-no-device = No se encontró ningún dispositivo de salida de audio.
viewer-sound-device-busy = Otra aplicación está usando el dispositivo de salida de audio.
viewer-sound-device-failed = No se pudo usar el dispositivo de salida de audio ({ $error }).
viewer-sound-no-library = Este dispositivo no tiene la biblioteca para reproducir sonido (libasound.so.2).
viewer-archive-facts = Archivos: { $count } · { $size } al descomprimir
viewer-archive-cut = Hay demasiados archivos, así que solo se muestran las filas 1–{ $count }.
viewer-archive-empty = No contiene ningún archivo.
viewer-archive-password = No se puede abrir porque está protegido con contraseña.
viewer-archive-unsupported = No se puede abrir porque está comprimido con un método no compatible.
viewer-archive-too-much-memory = No se puede abrir porque necesitaría demasiada memoria.
viewer-archive-split = No se puede abrir porque es solo una parte de un archivo comprimido dividido.
viewer-archive-broken = No se pudo abrir el archivo. No se puede leer como archivo comprimido y es posible que esté dañado.
viewer-archive-broken-file = No se pudo extraer del archivo comprimido. Es posible que esté dañado.
viewer-archive-no-file = No se puede abrir porque es un enlace u otro elemento sin contenido propio.
viewer-mail-facts = Adjuntos: { $count }
viewer-mail-no-subject = (Sin asunto)
viewer-mail-from = De
viewer-mail-to = Para
viewer-mail-cc = Cc
viewer-mail-date = Fecha
viewer-mail-unnamed = Adjunto { $number }{ $extension }
viewer-mail-no-body = Este correo no tiene texto.
viewer-mail-only-rtf = No se puede mostrar el texto porque está en un formato no compatible (RTF).
viewer-mail-sealed = No se puede mostrar el texto porque está cifrado o firmado digitalmente (S/MIME o PGP).
viewer-mail-cut = El texto es largo, así que solo se muestra el primer 1 MB.
viewer-mail-broken = No se pudo abrir el archivo. No se puede leer como correo y es posible que esté dañado.
viewer-mail-broken-file = No se pudo extraer el archivo del correo. Es posible que esté dañado.
viewer-mail-no-contents = El contenido de este archivo no está en el correo.
viewer-mail-embedded = No se puede extraer porque es una figura o una tabla incrustada en el texto.
viewer-image-broken = No se pudo mostrar la imagen. Es posible que esté dañada.
viewer-image-too-large = La imagen es demasiado grande, así que no se muestra.
viewer-inner-save-timed-out = Tras 10 minutos aún no se había terminado de guardar, así que se detuvo.
viewer-inner-save-stopped = El proceso que extrae el archivo se detuvo a medias.
viewer-video-press = { $name } (pulsa para reproducir)
viewer-full-screen = Pantalla completa
viewer-full-screen-leave = Salir de pantalla completa
viewer-video-broken = No se puede reproducir este video. El archivo está dañado o su formato no es compatible.
viewer-video-no-picture = Este archivo no contiene video.
viewer-video-codec = No se puede reproducir este video. El video { $what } no es compatible.
viewer-video-codec-in-webm = No se puede reproducir este video. El video { $what } dentro de un archivo webm no es compatible.
viewer-video-h264-not-here = No se puede reproducir este video. En este sistema operativo no se puede reproducir video H.264. Es posible que otra aplicación pueda abrirlo.
viewer-video-h264-no-media-foundation = No se puede reproducir este video. Este Windows no tiene la función que reproduce video H.264 (Media Foundation).
viewer-video-h264-refused = No se puede reproducir este video. macOS no puede reproducir su video H.264 ({ $what }).
viewer-video-timed-out = Tras 30 segundos aún no se había leído el video, así que se detuvo la lectura.
viewer-video-reader-stopped = El proceso que lee el video se detuvo a medias.
viewer-video-silent = No se puede reproducir el sonido. { $why }
viewer-video-sound-codec = No hay sonido. El audio { $what } no es compatible.
viewer-video-sound-unknown = No hay sonido. El audio en este formato no es compatible.
viewer-video-sound-aac = No hay sonido. Este tipo de audio AAC no es compatible.
viewer-video-sound-aac-channels = No hay sonido. El audio AAC de 3 o más canales no es compatible.
viewer-video-sound-not-aac = No hay sonido. Solo es compatible el audio AAC.
viewer-video-sound-opus = No hay sonido. Este audio Opus no es compatible.
viewer-video-sound-opus-channels = No hay sonido. El audio Opus de 3 o más canales no es compatible.
viewer-video-sound-vorbis = No hay sonido. Este audio Vorbis no es compatible.
viewer-video-sound-in-webm = No hay sonido. Solo es compatible el audio Opus y Vorbis.
viewer-part-whole = El servidor de Gasho no permitió leer el archivo desde un punto intermedio
viewer-part-changed = El archivo cambió mientras se leía
viewer-pdf-broken = No se pudo abrir el archivo. No se puede leer como PDF y es posible que esté dañado.
viewer-pdf-locked = No se puede abrir porque está protegido con contraseña.
viewer-pdf-unknown-lock = No se puede abrir este PDF porque su tipo de cifrado no es compatible.
viewer-page-not-shown = No se puede mostrar esta página. { $why }
viewer-page-not-shown-zoomed = No se puede mostrar esta página con este zoom. { $why }
viewer-page-timed-out = Tras 30 segundos aún no se había terminado de dibujar, así que se detuvo.
viewer-page-stopped = El proceso que la dibuja se detuvo a medias.
viewer-page-drawing = Dibujando la página…
viewer-page-not-shown-short = No se puede dibujar
viewer-page-drawing-short = Dibujando…
viewer-word-broken = No se pudo abrir el archivo. No se puede leer como archivo de Word y es posible que esté dañado o en otro formato.
viewer-word-no-text = No se pudo abrir el archivo. No se puede leer ningún texto. Es posible que esté dañado o que solo contenga imágenes.
viewer-word-95 = No se pudo abrir el archivo. No se puede leer el texto de los archivos creados con Word 95 en japonés y algunos otros idiomas.
viewer-word-doc-note = Este archivo tiene un formato antiguo de Word, así que solo se muestran el texto y las tablas. El original se ve distinto.
viewer-powerpoint-broken = No se pudo abrir el archivo. No se puede leer como archivo de PowerPoint y es posible que esté dañado o en otro formato.
viewer-powerpoint-empty = Este archivo no tiene diapositivas.
viewer-powerpoint-ppt-note = Este archivo tiene un formato antiguo de PowerPoint, así que solo se muestra el texto de las diapositivas. El original se ve distinto.
viewer-chart-not-shown = No se puede mostrar este gráfico.
viewer-chart-title = Título del gráfico
viewer-chart-axis-title = Título del eje
viewer-chart-series = Serie { $number }
viewer-chart-hundreds = Centenas
viewer-chart-thousands = Millares
viewer-chart-ten-thousands = Decenas de millar
viewer-chart-hundred-thousands = Centenas de millar
viewer-chart-millions = Millones
viewer-chart-ten-millions = Decenas de millones
viewer-chart-hundred-millions = Centenas de millones
viewer-chart-billions = Miles de millones
viewer-chart-trillions = Billones
viewer-zoom = Zoom
viewer-zoom-in = Acercar
viewer-zoom-out = Alejar
viewer-zoom-width = Ajustar al ancho
viewer-zoom-width-tip = Ajustar el ancho de las páginas al del recuadro
viewer-zoom-whole = Ajustar diapositiva
viewer-zoom-whole-tip = Ajustar toda la diapositiva al recuadro
viewer-slide-previous = Diapositiva anterior
viewer-slide-next = Diapositiva siguiente
viewer-excel-locked = No se puede abrir porque está protegido, por ejemplo con contraseña.
viewer-excel-broken = No se pudo abrir el archivo. Está dañado o no es un archivo de Excel.
viewer-excel-too-wide = No se puede mostrar porque las celdas ocupan un rango demasiado grande. Pulsa “Abrir en otra aplicación” para abrirlo en Excel o una aplicación similar.
viewer-sheet-empty = Esta hoja no tiene celdas que mostrar.
viewer-sheet-not-read = No se pudo leer esta hoja. Pulsa “Abrir en otra aplicación” para verla.
viewer-sheet-timed-out = Tras 30 segundos aún no se había leído esta hoja, así que se detuvo la lectura. Pulsa “Abrir en otra aplicación” para verla.
viewer-table-cut = La tabla es grande, así que solo se muestran las filas 1–{ $count }.
viewer-table-cut-in-row = La tabla es grande, así que solo se muestran las filas 1–{ $count }, la última en parte.
viewer-table-cell = Fila { $row } · { $column }

viewer-database-not-sqlite = No se pudo abrir el archivo. Está cifrado o no es una base de datos SQLite.
viewer-database-broken = No se pudo abrir el archivo. Está dañado y no se puede leer.
viewer-database-no-tables = Esta base de datos no tiene tablas.
viewer-database-table-unread = No se pudieron leer las filas de esta tabla.
viewer-database-wal = Esta base de datos está en modo WAL. Es posible que las filas recién escritas aún no aparezcan.
viewer-database-rows = { $count ->
    [one] { $count } fila
   *[other] { $count } filas
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ fila
   *[other] { $count }+ filas
}
viewer-database-rows-cut = Algunas filas no se muestran porque tienen valores grandes.
viewer-database-rows-unread = No se pudieron leer algunas filas.
viewer-database-cell-unread = No se puede leer
viewer-database-cell-text = Texto, { $size }
viewer-database-cell-binary = Binario, { $size }
