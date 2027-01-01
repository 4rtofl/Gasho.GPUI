# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Início
sidebar-devices = Dispositivos
sidebar-devices-update = Atualizar
sidebar-plugins = Plugins
sidebar-automations = Automações
sidebar-more = Mais ferramentas
sidebar-more-plugin = Plugin { $name }
sidebar-more-settings = Personalizar a barra lateral
sidebar-settings = Configurações
sidebar-accounts = Contas
sidebar-accounts-login = Fazer login
sidebar-mark-updates = { $count ->
    [one] { $count } atualização disponível
   *[other] { $count } atualizações disponíveis
}
sidebar-mark-notices = { $count ->
    [one] { $count } notificação
   *[other] { $count } notificações
}
sidebar-mark-update = Atualização disponível
sidebar-reconnecting = Reconectando…

## The Reactions

sidebar-reactions-none = Nenhuma Reaction ainda
sidebar-reactions-unfold = Expandir
sidebar-reactions-fold = Recolher
sidebar-reactions-by-run = Por última execução
sidebar-reactions-not-run = Ainda não foi executada

## The list of worktrees

sidebar-worktrees = Worktrees
sidebar-worktrees-of = Worktrees · { $repos }
sidebar-clone = Clonar um repositório
sidebar-order-reset = Restaurar a ordem de uso recente
sidebar-list-not-started = Ainda não foi iniciado
sidebar-list-not-shown = Mostrando as worktrees porque não é possível mostrar a lista do plugin { $plugin } (o motivo está na tela do plugin).
sidebar-list-trouble = Lista de sessões da barra lateral: { $why }
sidebar-worktree-deleting = Excluindo
sidebar-worktree-waiting = Aguardando
sidebar-worktree-unfold = Expandir
sidebar-worktree-fold = Recolher
sidebar-worktree-branch = Branch { $branch }
sidebar-worktree-folder = Pasta { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Filtrar por repositório
sidebar-filter-grouping = Agrupar por
sidebar-filter-flat = Sem agrupamento
sidebar-filter-by-repo = Repositório
sidebar-filter-by-status = Trabalhando ou ociosas
sidebar-filter-by-hand = Status personalizados
sidebar-filter-view = Exibição
sidebar-filter-nest = Aninhar worktrees
sidebar-filter-manage = Adicionar/remover repositórios…
sidebar-filter-button = Filtrar e agrupar
sidebar-filter-button-on = Filtrar e agrupar ({ $states })
sidebar-filter-on-repos = filtro: { $repos }
sidebar-filter-on-grouping = agrupamento: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Aguardando você
sidebar-group-waiting-tip = Worktrees com uma sessão aguardando você responder a uma solicitação de permissão ou a uma pergunta, ou aprovar um plano
sidebar-group-busy = Trabalhando
sidebar-group-busy-tip = Worktrees com uma sessão em que o Claude está trabalhando
sidebar-group-idle = Ociosas
sidebar-group-idle-tip = Worktrees em que o Claude está pronto para o seu próximo prompt
sidebar-group-offline-tip = Worktrees com sessões em um servidor de trabalho que não está conectado
sidebar-group-none = Sem sessões
sidebar-group-none-tip = Worktrees sem sessões (aquelas cujas sessões foram encerradas e as dos repositórios adicionados, inclusive as de um servidor de trabalho que não está conectado)
sidebar-group-other = Outras
sidebar-group-outside = Fora dos repositórios
sidebar-group-outside-tip = { $machine } · Pastas fora dos repositórios
sidebar-group-folder-unknown = Pasta desconhecida
sidebar-group-waiting-count = { $count } aguardando

## Starting a session from a heading

sidebar-launch-in = Iniciar uma nova sessão em { $group }
sidebar-launch-with-agent = Iniciar com um agente
sidebar-launch-with-account = Iniciar com um agente e uma conta
sidebar-launch-failed = Não foi possível iniciar a sessão.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Retomando
sidebar-state-waiting = Aguardando
sidebar-state-failed = Erro
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = Mais { $count }

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Digite um nome.
sidebar-name-too-long = O nome pode ter até { $count } caracteres.
sidebar-name-control = O nome não pode conter quebras de linha nem caracteres de controle.
sidebar-delete-outside = Não é possível excluir pelo Gasho pastas fora de um repositório Git.
sidebar-delete-main = Não é possível excluir a worktree principal de um repositório (a própria pasta do repositório).
sidebar-delete-outdated = O gasho-daemon em { $machine } é antigo demais para excluir worktrees. Atualize o gasho-daemon.
sidebar-remove-outdated = O gasho-daemon em { $machine } é antigo demais para remover repositórios. Atualize o gasho-daemon.
sidebar-remove-not-added = Este repositório não foi adicionado em { $machine }.
