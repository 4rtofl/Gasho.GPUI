# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Para usar esta função, atualize o gasho-daemon em { $name } para a versão 0.9.0 ou posterior.
dialogs-working-server = Servidor de trabalho
dialogs-sessions = { $count ->
    [one] { $count } sessão
   *[other] { $count } sessões
}
dialogs-rename-run = Mudar o nome
dialogs-renaming = A mudar o nome…
dialogs-not-renamed = Não foi possível mudar o nome
dialogs-not-deleted = Não foi possível eliminar
dialogs-not-removed = “{ $name }”: { $error }
dialogs-session-gone = Não foi possível encontrar a sessão

## Registering repositories

dialogs-repos-title = Gerir repositórios
dialogs-repos-note = As worktrees de um repositório adicionado aparecem na barra lateral mesmo sem uma conversa no Gasho. Cada servidor de trabalho tem os seus próprios repositórios.
dialogs-repos-no-server = Não há servidores de trabalho.
dialogs-repos-old = O gasho-daemon deste servidor de trabalho é demasiado antigo para adicionar repositórios. Atualize o gasho-daemon.
dialogs-repos-offline = Os repositórios que adicionou aparecem aqui quando o servidor voltar a estar ligado.
dialogs-repos-none = Nenhum repositório adicionado.
dialogs-repos-worktrees = { $count ->
    [one] { $count } worktree
   *[other] { $count } worktrees
}
dialogs-repos-unregister = Remover
dialogs-repos-unregistering = A remover…
dialogs-repos-not-unregistered = Não foi possível remover.
dialogs-repos-offered = Repositórios a adicionar
dialogs-repos-search = Filtrar por nome ou caminho do repositório
dialogs-repos-no-match = Nenhum repositório correspondente.
dialogs-repos-offers-old = O gasho-daemon deste servidor de trabalho é demasiado antigo para sugerir repositórios. Atualize o gasho-daemon para ver sugestões.
dialogs-repos-none-trusted = Não há repositórios Git nas pastas em que o Claude Code confia.
dialogs-repos-all-registered = Todos os repositórios das pastas em que o Claude Code confia já foram adicionados.
dialogs-repos-other-folder = Adicionar uma pasta que não está na lista (se for uma worktree, ou uma pasta de worktrees, é adicionado o respetivo repositório)
dialogs-repos-register = Adicionar
dialogs-repos-not-absolute = Introduza o caminho absoluto da pasta.
dialogs-repos-registered = Adicionado: { $path }
dialogs-repos-not-registered = Não foi possível adicionar.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Remover este repositório?
dialogs-repo-unregister-does = Remove { $name } dos repositórios adicionados em { $server }. As pastas e os ficheiros não são eliminados.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree com sessões ({ $sessions }) continua na lista depois disto.
   *[other] { $count } worktrees com sessões ({ $sessions }) continuam na lista depois disto.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree sem sessões sai da lista.
   *[other] { $count } worktrees sem sessões saem da lista.
}
dialogs-repo-unregister-run = Remover
dialogs-repo-unregister-running = A remover…
dialogs-repo-unregister-failed = Não foi possível remover o repositório.

## Naming a worktree, and several at once

dialogs-worktree-name-note = A barra lateral mostra este nome em vez do ramo, em todos os dispositivos. Para voltar ao ramo, apague o nome.
dialogs-worktree-name-clear = Apagar nome
dialogs-worktree-names-title = { $count ->
    [one] Mudar o nome de { $count } worktree
   *[other] Mudar o nome de { $count } worktrees
}
dialogs-worktree-names-note = Substitui o texto procurado em todos os sítios em que aparece nos nomes atuais (ou no ramo, quando não há nome).
dialogs-worktree-names-search = Procurar
dialogs-worktree-names-replace = Substituir por
dialogs-worktree-names-cleared = { $branch } (nome apagado)
dialogs-worktree-names-unchanged = Sem alterações
dialogs-worktree-names-run = { $count ->
    [one] Mudar { $count } nome
   *[other] Mudar { $count } nomes
}

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Eliminar esta worktree?
dialogs-worktree-remove-does = Elimina os ficheiros do disco (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Termina a respetiva sessão ({ $count }) e elimina os ficheiros do disco (git worktree remove).
   *[other] Termina as respetivas { $count } sessões e elimina os ficheiros do disco (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Encerra o Claude Code na respetiva sessão ({ $count }) e elimina os ficheiros do disco (git worktree remove).
   *[other] Encerra o Claude Code nas respetivas { $count } sessões e elimina os ficheiros do disco (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }As sessões que estão a trabalhar param a meio.
dialogs-worktree-remove-kept = As conversas ficam em { $server }.
dialogs-worktree-remove-branch = Eliminar também o ramo local { $branch }
dialogs-worktree-remove-forced = Rejeitar alterações e eliminar
dialogs-worktree-no-branch = (nenhum)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } alteração sem commit
   *[other] { $count } alterações sem commit
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } commit sem push
   *[other] { $count } commits sem push
}
dialogs-worktree-kept = Não foi eliminada porque tem { $changes }. Se a eliminar, esse trabalho perde-se.
dialogs-worktree-removing = Está a ser eliminada.
dialogs-worktree-server-gone = O respetivo servidor de trabalho já não está na lista.
dialogs-bulk-remove-title = { $count ->
    [one] Eliminar { $count } worktree?
   *[other] Eliminar { $count } worktrees?
}
dialogs-bulk-remove-kept = As conversas ficam nos respetivos servidores de trabalho.
dialogs-bulk-remove-left-out = Worktrees que não vão ser eliminadas
dialogs-bulk-remove-branches = Eliminar também os respetivos ramos locais
dialogs-bulk-remove-has = Tem { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree não foi eliminada porque tem alterações sem commit ou commits sem push. Se a eliminar, esse trabalho perde-se.
   *[other] { $count } worktrees não foram eliminadas porque têm alterações sem commit ou commits sem push. Se as eliminar, esse trabalho perde-se.
}
dialogs-bulk-remove-done = Eliminada
dialogs-bulk-remove-run = { $count ->
    [one] Eliminar { $count } worktree
   *[other] Eliminar { $count } worktrees
}
dialogs-bulk-remove-running = A eliminar… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Mover as conversas desta worktree para o Gasho?
dialogs-end-outside-note = Encerra o Claude Code nestas conversas, abertas fora do Gasho (no Orca ou num terminal).
dialogs-end-outside-working = Encerra o Claude Code nestas conversas, abertas fora do Gasho (no Orca ou num terminal). As conversas que estão a trabalhar param a meio.
dialogs-end-outside-kept = As conversas ficam em { $server }. Pode reabrir no Gasho as que quiser continuar, a partir das conversas anteriores, à esquerda dos separadores.
dialogs-end-outside-run = Encerrar o Claude Code
dialogs-end-outside-running = A encerrar…
dialogs-end-outside-failed = Não foi possível encerrar o Claude Code
dialogs-end-outside-changed = As conversas ou o estado delas mudaram. Verifique a lista e prima novamente “Encerrar o Claude Code”.
dialogs-end-outside-none-left = Já não há sessões fora do Gasho para terminar.
dialogs-end-outside-no-server = Não foi possível encontrar o servidor de trabalho.
dialogs-end-outside-offline = O servidor de trabalho está offline.
dialogs-end-outside-old = Este servidor de trabalho não consegue terminar sessões fora do Gasho.

## Forking a session

dialogs-fork-title = Criar um fork
dialogs-fork-note = Inicia uma nova sessão na mesma pasta com a conversa até aqui. Pode continuar a usar a sessão original.
dialogs-fork-name = Nome da nova sessão (também aparece na app oficial)
dialogs-fork-name-codex = Nome da nova sessão (também aparece no Codex)
dialogs-fork-name-of = { $name } (fork)
dialogs-fork-name-empty = Introduza um nome.
dialogs-fork-name-long = O nome pode ter até 60 caracteres.
dialogs-fork-name-control = Não é possível usar quebras de linha nem caracteres de controlo no nome.
dialogs-fork-account-own = { $name } (a mesma da sessão original)
dialogs-fork-run = Criar fork
dialogs-fork-running = A iniciar…
dialogs-fork-failed = Não foi possível criar o fork da sessão.
dialogs-fork-opened = O fork está aberto.

## Renaming a session

dialogs-session-rename-claude = Muda o nome no Gasho e na app oficial. O Claude Code é informado com /rename (se estiver a trabalhar, só depois de terminar).
dialogs-session-rename-codex = Muda o nome no Gasho e no Codex.
dialogs-session-rename-antigravity = Muda o nome no Gasho. O título da conversa no Antigravity não muda.
dialogs-session-rename-qwen = Muda o nome no Gasho. O título da conversa no Qwen Code não muda.
dialogs-session-renamed = O nome foi alterado.
dialogs-session-not-renamed = Não foi possível mudar o nome.

## Deleting a session

dialogs-session-remove-title = Eliminar esta sessão?
dialogs-session-remove-does = Remove “{ $name }” da lista do Gasho.
dialogs-session-remove-does-claude = Encerra o Claude Code em “{ $name }” e remove a sessão da lista do Gasho.
dialogs-session-remove-stops = { " " }O trabalho fica a meio.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } mensagem à espera de envio não será enviada.
   *[other] { " " }{ $count } mensagens à espera de envio não serão enviadas.
}
dialogs-session-remove-kept = A conversa fica em { $server }. Pode reabri-la a partir das conversas anteriores, à esquerda dos separadores.
dialogs-session-remove-kept-terminal = A conversa fica em { $server }. Pode reabri-la com { $command } num terminal.
dialogs-session-remove-kept-codex = A conversa fica no Codex. Pode abri-la com codex resume em { $server }.
dialogs-session-remove-kept-agent = A conversa fica no { $agent }, em { $server }. Pode reabri-la a partir das conversas anteriores, à esquerda dos separadores (sem as imagens que enviou).

## The menus a right click opens

dialogs-menu-rename = Mudar o nome…
dialogs-menu-delete = Eliminar…
dialogs-menu-unregister = Remover…
dialogs-menu-unregister-named = Remover { $name }…
dialogs-menu-worktrees = { $count ->
    [one] { $count } worktree selecionada
   *[other] { $count } worktrees selecionadas
}
dialogs-menu-worktrees-kept = Nenhuma das worktrees selecionadas pode ser eliminada.
dialogs-menu-fork = Criar fork…
dialogs-menu-pin = Afixar separador
dialogs-menu-unpin = Desafixar separador
dialogs-menu-account-add = Adicionar em { $server }
dialogs-menu-account-add-old = Atualize o gasho-daemon para usar isto
dialogs-menu-account-default = Predefinir para o { $provider }
dialogs-menu-account-cvp = CVP ativado
dialogs-menu-account-cvp-note = Mostra “CVP” junto ao nome do modelo nas sessões com Opus, Sonnet e Mythos
dialogs-menu-account-remove = Remover…
dialogs-menu-account-logout = Fazer logout…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Confirmação
dialogs-plugin-button-yes = Continuar
