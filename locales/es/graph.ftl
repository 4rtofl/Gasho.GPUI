# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Grafo de ramas
graph-branches-not-kept = No se pudo guardar si la lista de ramas está abierta. { $error }

## The folder as it is now, under the title

graph-detached = Fuera de cualquier rama (detached HEAD)
graph-read-at = Cargado: { $time }
graph-changes = Cambios sin confirmar: { $changes }
graph-staged = { $count ->
    [one] { $count } preparado
   *[other] { $count } preparados
}
graph-unstaged = { $count } sin preparar
graph-untracked = { $count } sin seguimiento
graph-no-changes = No hay cambios sin confirmar

## Branches

graph-branches = Ramas ({ $count })
graph-checked-out = Actual
graph-open-on-github = Abrir en GitHub
graph-no-upstream = Sin upstream
graph-upstream-gone = Upstream eliminado
graph-upstream-gone-tip = { $upstream } se eliminó
graph-in-sync = Sincronizada
graph-in-sync-tip = Igual que { $upstream }
graph-ahead = { $count ->
    [one] { $count } commit aún sin subir a { $upstream }
   *[other] { $count } commits aún sin subir a { $upstream }
}
graph-behind = { $count ->
    [one] { $count } commit de { $upstream } aún sin incorporar
   *[other] { $count } commits de { $upstream } aún sin incorporar
}

## Commits

graph-commits = Commits
graph-no-commits = Aún no hay commits.
graph-truncated = Se muestran los { $count } más recientes.
graph-open-commit = Abrir el commit en GitHub
graph-head-detached = HEAD (fuera de cualquier rama)
graph-ref-checked-out = { $name } (rama actual)
graph-ref-synced = { $name }. Mismo commit que { $upstream }
graph-ref-checked-out-synced = { $name } (rama actual). Mismo commit que { $upstream }
graph-ref-remote = { $name } (remota)
graph-ref-tag = Etiqueta { $name }
