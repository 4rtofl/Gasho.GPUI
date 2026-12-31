# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] { $count } conversación está abierta fuera de Gasho
   *[other] { $count } conversaciones están abiertas fuera de Gasho
}
tabs-outside-move = Mover a Gasho

## The tabs

tabs-header-hide = Ocultar la cabecera
tabs-header-show = Mostrar la cabecera
tabs-launch = Crear una sesión nueva en este worktree
tabs-delete-asks = Eliminar…
tabs-session-of-account = { $session } ({ $account })
tabs-account = Cuenta: { $account }
tabs-background = { $count ->
    [one] { $count } tarea en segundo plano
   *[other] { $count } tareas en segundo plano
}
tabs-order-not-saved = No se pudo guardar el orden de las pestañas. { $error }
tabs-not-pinned = No se pudo anclar la pestaña.
tabs-not-unpinned = No se pudo desanclar la pestaña.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Reabrir una conversación anterior
tabs-history = Conversaciones anteriores
tabs-history-agent-account = Cuenta de { $agent }
tabs-history-own-account = La misma que antes
tabs-history-loading = Cargando…
tabs-history-untitled = (Conversación sin título)
tabs-history-empty = No hay conversaciones anteriores que reabrir.
tabs-history-open = Abrir

## The header

tabs-home = Inicio
tabs-session-account = La cuenta de esta sesión (no es la cuenta por defecto)
tabs-session-api = Conexión de API de esta sesión ({ $model })
tabs-header-account = Cuenta: { $account }
tabs-files = Archivos
tabs-files-tip = Abrir los archivos de la carpeta de esta sesión
tabs-last-active = Última actividad: { $ago }
tabs-cost = Gasto: ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = Varios repositorios…
tabs-repos-tip = Elige un repositorio para abrirlo en GitHub
tabs-repos-count = Repositorios ({ $count })
tabs-repo-on-github = Abrir en GitHub
tabs-repo-without-github = No está en GitHub
tabs-repo-without-github-tip = No tiene remoto de GitHub (origin)
tabs-branches = Ramas…
tabs-branches-tip = Abrir el grafo de ramas y cambiar entre repositorios
tabs-branch-tip = Abrir el grafo de ramas
tabs-branch-on-github = Abrir en GitHub

tabs-island-more = Paneles de plugins
tabs-island-close = Contraer la cabecera
