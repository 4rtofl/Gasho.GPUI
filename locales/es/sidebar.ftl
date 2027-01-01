# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Inicio
sidebar-devices = Dispositivos
sidebar-devices-update = Actualizar
sidebar-plugins = Plugins
sidebar-automations = Automatizaciones
sidebar-more = Más herramientas
sidebar-more-plugin = Plugin { $name }
sidebar-more-settings = Personalizar la barra lateral
sidebar-settings = Ajustes
sidebar-accounts = Cuentas
sidebar-accounts-login = Iniciar sesión
sidebar-mark-updates = { $count ->
    [one] { $count } actualización disponible
   *[other] { $count } actualizaciones disponibles
}
sidebar-mark-notices = { $count ->
    [one] { $count } notificación
   *[other] { $count } notificaciones
}
sidebar-mark-update = Actualización disponible
sidebar-reconnecting = Reconectando…

## The Reactions

sidebar-reactions-none = Aún no hay Reactions
sidebar-reactions-unfold = Expandir
sidebar-reactions-fold = Contraer
sidebar-reactions-by-run = Última ejecución primero
sidebar-reactions-not-run = Aún no se ha ejecutado

## The list of worktrees

sidebar-worktrees = Worktrees
sidebar-worktrees-of = Worktrees · { $repos }
sidebar-clone = Clonar un repositorio
sidebar-order-reset = Restaurar el orden por último uso
sidebar-list-not-started = Aún no se ha iniciado
sidebar-list-not-shown = Se muestran los worktrees porque no se puede mostrar la lista de { $plugin } (el motivo está en la pantalla del plugin).
sidebar-list-trouble = Lista de sesiones de la barra lateral: { $why }
sidebar-worktree-deleting = Eliminando
sidebar-worktree-waiting = Te espera
sidebar-worktree-unfold = Expandir
sidebar-worktree-fold = Contraer
sidebar-worktree-branch = Rama { $branch }
sidebar-worktree-folder = Carpeta { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Filtrar por repositorio
sidebar-filter-grouping = Agrupar por
sidebar-filter-flat = Sin agrupar
sidebar-filter-by-repo = Repositorio
sidebar-filter-by-status = Trabajando o inactivos
sidebar-filter-by-hand = Tus propios estados
sidebar-filter-view = Vista
sidebar-filter-nest = Anidar worktrees
sidebar-filter-manage = Añadir o quitar repositorios…
sidebar-filter-button = Filtrar y agrupar
sidebar-filter-button-on = Filtrar y agrupar ({ $states })
sidebar-filter-on-repos = filtro: { $repos }
sidebar-filter-on-grouping = agrupación: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Te esperan
sidebar-group-waiting-tip = Worktrees con una sesión que espera a que respondas a una solicitud de permiso o a una pregunta, o a que apruebes un plan
sidebar-group-busy = Trabajando
sidebar-group-busy-tip = Worktrees con una sesión en la que Claude está trabajando
sidebar-group-idle = Inactivos
sidebar-group-idle-tip = Worktrees en los que Claude está listo para tu siguiente prompt
sidebar-group-offline-tip = Worktrees con sesiones en un servidor de trabajo que no está conectado
sidebar-group-none = Sin sesiones
sidebar-group-none-tip = Worktrees sin sesiones (aquellos cuyas sesiones han finalizado y los de repositorios añadidos, incluidos los de un servidor de trabajo que no está conectado)
sidebar-group-other = Otros
sidebar-group-outside = Fuera de repositorios
sidebar-group-outside-tip = { $machine } · Carpetas fuera de repositorios
sidebar-group-folder-unknown = Carpeta desconocida
sidebar-group-waiting-count = { $count ->
    [one] { $count } te espera
   *[other] { $count } te esperan
}

## Starting a session from a heading

sidebar-launch-in = Crear una sesión nueva en { $group }
sidebar-launch-with-agent = Elegir un agente e iniciar
sidebar-launch-with-account = Elegir agente y cuenta e iniciar
sidebar-launch-failed = No se pudo crear la sesión.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Reanudando
sidebar-state-waiting = Te espera
sidebar-state-failed = Error
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = { $count } más

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Escribe un nombre.
sidebar-name-too-long = Los nombres pueden tener hasta { $count } caracteres.
sidebar-name-control = Los nombres no pueden contener saltos de línea ni caracteres de control.
sidebar-delete-outside = Las carpetas que no están en un repositorio Git no se pueden eliminar desde Gasho.
sidebar-delete-main = El worktree principal de un repositorio (la propia carpeta del repositorio) no se puede eliminar.
sidebar-delete-outdated = El gasho-daemon de { $machine } es demasiado antiguo para eliminar worktrees. Actualiza gasho-daemon.
sidebar-remove-outdated = El gasho-daemon de { $machine } es demasiado antiguo para quitar repositorios. Actualiza gasho-daemon.
sidebar-remove-not-added = Este repositorio no se ha añadido en { $machine }.
