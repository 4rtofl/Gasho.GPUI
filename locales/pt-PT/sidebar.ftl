# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Início
sidebar-devices = Dispositivos
sidebar-devices-update = Atualizar
sidebar-plugins = Plugins
sidebar-automations = Automatizações
sidebar-more = Mais ferramentas
sidebar-more-plugin = Plugin { $name }
sidebar-more-settings = Personalizar a barra lateral
sidebar-settings = Definições
sidebar-accounts = Contas
sidebar-accounts-login = Fazer login
sidebar-reconnecting = A restabelecer a ligação…

## The Reactions

sidebar-reactions-none = Ainda não há Reactions
sidebar-reactions-unfold = Expandir as Reactions
sidebar-reactions-fold = Recolher as Reactions
sidebar-reactions-by-run = Mais recentes primeiro
sidebar-reactions-not-run = Ainda não correu

## The list of worktrees

sidebar-worktrees = Worktrees
sidebar-worktrees-of = Worktrees · { $repos }
sidebar-worktree-deleting = A eliminar
sidebar-worktree-waiting = À espera
sidebar-worktree-unfold = Expandir
sidebar-worktree-fold = Recolher
sidebar-worktree-branch = Ramo { $branch }
sidebar-worktree-folder = Pasta { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Filtrar por repositório
sidebar-filter-grouping = Agrupar por
sidebar-filter-flat = Não agrupar
sidebar-filter-by-repo = Repositório
sidebar-filter-by-status = A trabalhar ou inativas
sidebar-filter-by-hand = Estados personalizados
sidebar-filter-view = Vista
sidebar-filter-nest = Aninhar worktrees
sidebar-filter-manage = Gerir repositórios…

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = À sua espera
sidebar-group-waiting-tip = Worktrees com uma sessão à espera de que responda a um pedido de permissão ou a uma pergunta, ou de que aprove um plano
sidebar-group-busy = A trabalhar
sidebar-group-busy-tip = Worktrees com uma sessão em que o Claude está a trabalhar
sidebar-group-idle = Inativas
sidebar-group-idle-tip = Worktrees em que o Claude está pronto para o próximo prompt
sidebar-group-offline-tip = Worktrees com sessões num servidor de trabalho sem ligação
sidebar-group-none = Sem sessões
sidebar-group-none-tip = Worktrees sem sessões (aquelas cujas sessões terminaram e as dos repositórios adicionados, incluindo as de servidores de trabalho sem ligação)
sidebar-group-other = Outras
sidebar-group-outside = Fora de repositórios
sidebar-group-outside-tip = { $machine } · Pastas fora de repositórios
sidebar-group-folder-unknown = Pasta desconhecida
sidebar-group-waiting-count = { $count } à espera

## Starting a session from a heading

sidebar-launch-in = Iniciar uma nova sessão em { $group }
sidebar-launch-with-agent = Iniciar com um agente
sidebar-launch-with-account = Iniciar com um agente e uma conta
sidebar-launch-failed = Não foi possível iniciar a nova sessão.
sidebar-launch-failed-why = Não foi possível iniciar a nova sessão: { $error }

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = A retomar
sidebar-state-waiting = À espera

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Introduza um nome.
sidebar-name-too-long = Os nomes podem ter até { $count } caracteres.
sidebar-name-control = Os nomes não podem conter quebras de linha nem caracteres de controlo.
sidebar-delete-outside = As pastas fora de um repositório Git não podem ser eliminadas a partir do Gasho.
sidebar-delete-main = A worktree principal de um repositório (a própria pasta do repositório) não pode ser eliminada.
sidebar-delete-outdated = O gasho-daemon em { $machine } é demasiado antigo para eliminar worktrees. Atualize o gasho-daemon.
sidebar-remove-outdated = O gasho-daemon em { $machine } é demasiado antigo para remover repositórios. Atualize o gasho-daemon.
sidebar-remove-not-added = Este repositório não foi adicionado em { $machine }.
