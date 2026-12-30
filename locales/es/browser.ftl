# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Abrir IntegratedBrowser
browser-close = Cerrar IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Nueva pestaña
browser-close-tab = Cerrar pestaña
browser-widen = Ampliar sobre la conversación
browser-put-beside = Volver a poner junto a la conversación
browser-go-forward = Adelante
browser-stop-loading = Detener
browser-more-actions = Más
browser-address-hint = URL o número de puerto

## The menu

browser-page-width = Ancho de la página
browser-width-of-panel = Ancho del panel
browser-width-of-tablet = Tableta
browser-width-of-phone = Teléfono
browser-open-in-default = Abrir en el navegador por defecto
browser-clear-site-data = Borrar cookies y datos guardados

## The pages offered

browser-ports = Puertos en uso
browser-ports-of = Puertos en uso en { $server }
browser-recent-pages = Páginas recientes

## Why there is no page

browser-starting = Abriendo el navegador…
browser-not-opened = No se pudo abrir el navegador
browser-no-chromium = Chromium no está instalado
browser-needs-chromium = Para usar el navegador, hay que descargar Chromium en { $server }.
browser-fetch-chromium = Descargar Chromium
browser-fetching-chromium = Descargando Chromium
browser-unreachable = No se puede conectar con { $place }
browser-port-unused = Ningún programa de { $server } escucha en este puerto.
browser-open-place = Abrir { $place }
browser-reconnecting = Reconectando con el servidor de Gasho…
browser-server-unknown = No se sabe nada de este servidor de trabajo.
browser-old-daemon = El gasho-daemon de este servidor de trabajo es demasiado antiguo para abrir un navegador. Actualiza gasho-daemon.
browser-session-gone = Esta sesión no está en el servidor de trabajo.

## Errors

browser-only-web = Solo se pueden abrir direcciones http y https.
browser-address-unreadable = No se puede leer esta dirección.
browser-address-too-long = Esta dirección es demasiado larga.
browser-not-copied = No se pudo copiar. { $error }
browser-copied-in-part = El texto seleccionado es largo, así que solo se copiaron los primeros 100.000 caracteres.
browser-paste-too-long = El texto que quieres pegar es demasiado largo (máximo 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Solo se muestra la primera opción
   *[other] Solo se muestran las primeras { $count } opciones
}

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = ¿Borrar cookies y datos guardados?
browser-data-note = Se cerrará tu sesión en los sitios abiertos en el navegador de “{ $session }”.
browser-data-clear-now = Borrar
browser-data-clearing = Borrando…
browser-data-not-open = El navegador no está abierto.
