# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Atualize o gasho-daemon em { $name } para 0.9.0 ou posterior para usar isto.
dialogs-working-server = Servidor de trabalho
dialogs-sessions = { $count ->
    [one] { $count } sessão
   *[other] { $count } sessões
}
dialogs-rename-run = Renomear
dialogs-renaming = Renomeando…
dialogs-not-renamed = Não foi possível renomear
dialogs-not-deleted = Não foi possível excluir
dialogs-not-removed = “{ $name }”: { $error }
dialogs-session-gone = Não foi possível encontrar a sessão

## Registering repositories

dialogs-repos-title = Adicionar ou remover repositórios
dialogs-repos-note = As worktrees de um repositório que você adiciona aparecem na barra lateral mesmo sem uma conversa no Gasho. Cada servidor de trabalho tem seus próprios repositórios.
dialogs-repos-no-server = Não há servidores de trabalho.
dialogs-repos-old = O gasho-daemon deste servidor de trabalho é antigo demais para adicionar repositórios. Atualize o gasho-daemon.
dialogs-repos-offline = Os repositórios que você adicionou aparecerão aqui quando a conexão voltar.
dialogs-repos-none = Nenhum repositório foi adicionado.
dialogs-repos-worktrees = { $count ->
    [one] { $count } worktree
   *[other] { $count } worktrees
}
dialogs-repos-unregister = Remover
dialogs-repos-unregistering = Removendo…
dialogs-repos-not-unregistered = Não foi possível remover.
dialogs-repos-offered = Repositórios para adicionar
dialogs-repos-search = Filtrar por nome ou caminho do repositório
dialogs-repos-no-match = Nenhum repositório corresponde.
dialogs-repos-offers-old = O gasho-daemon deste servidor de trabalho é antigo demais para sugerir repositórios. Atualize o gasho-daemon para ver sugestões.
dialogs-repos-none-trusted = Não há repositórios Git nas pastas em que o Claude Code confia.
dialogs-repos-all-registered = Todos os repositórios das pastas em que o Claude Code confia já foram adicionados.
dialogs-repos-other-folder = Adicionar uma pasta que não está na lista (no caso de uma worktree ou de uma pasta de worktrees, o repositório delas é adicionado)
dialogs-repos-register = Adicionar
dialogs-repos-not-absolute = Digite o caminho absoluto da pasta.
dialogs-repos-registered = Adicionado: { $path }
dialogs-repos-not-registered = Não foi possível adicionar.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Remover este repositório?
dialogs-repo-unregister-does = Remove { $name } dos repositórios adicionados em { $server }. As pastas e os arquivos dele não são excluídos.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree com sessões ({ $sessions }) continua na lista depois disso.
   *[other] { $count } worktrees com sessões ({ $sessions }) continuam na lista depois disso.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree sem sessões sai da lista.
   *[other] { $count } worktrees sem sessões saem da lista.
}
dialogs-repo-unregister-run = Remover
dialogs-repo-unregister-running = Removendo…
dialogs-repo-unregister-failed = Não foi possível remover o repositório.

## Naming a worktree, and several at once

dialogs-worktree-name-note = A barra lateral mostra este nome no lugar do branch, em todos os dispositivos. Limpe o nome para voltar ao branch.
dialogs-worktree-name-clear = Limpar nome
dialogs-worktree-names-title = { $count ->
    [one] Renomear { $count } worktree
   *[other] Renomear { $count } worktrees
}
dialogs-worktree-names-note = Substitui todas as ocorrências do texto buscado nos nomes atuais (ou no branch, quando não há nome).
dialogs-worktree-names-search = Buscar por
dialogs-worktree-names-replace = Substituir por
dialogs-worktree-names-cleared = { $branch } (sem nome)
dialogs-worktree-names-unchanged = Sem alteração
dialogs-worktree-names-run = Renomear { $count }

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Excluir esta worktree?
dialogs-worktree-remove-does = Exclui os arquivos do disco (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Encerra { $count } sessão da worktree e exclui os arquivos do disco (git worktree remove).
   *[other] Encerra as { $count } sessões da worktree e exclui os arquivos do disco (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Encerra o Claude Code em { $count } sessão da worktree e exclui os arquivos do disco (git worktree remove).
   *[other] Encerra o Claude Code nas { $count } sessões da worktree e exclui os arquivos do disco (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }As sessões que ainda estão trabalhando param no meio do trabalho.
dialogs-worktree-remove-kept = As conversas permanecem em { $server }.
dialogs-worktree-remove-branch = Excluir também o branch local { $branch }
dialogs-worktree-remove-forced = Descartar alterações e excluir
dialogs-worktree-no-branch = (nenhum)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } alteração sem commit
   *[other] { $count } alterações sem commit
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } commit sem push
   *[other] { $count } commits sem push
}
dialogs-worktree-kept = A worktree não foi excluída porque tem { $changes }. Se ela for excluída, isso será perdido.
dialogs-worktree-removing = A worktree está sendo excluída.
dialogs-worktree-server-gone = O servidor de trabalho dela não está mais na lista.
dialogs-bulk-remove-title = { $count ->
    [one] Excluir { $count } worktree?
   *[other] Excluir { $count } worktrees?
}
dialogs-bulk-remove-kept = As conversas permanecem nos respectivos servidores de trabalho.
dialogs-bulk-remove-left-out = Worktrees que não serão excluídas
dialogs-bulk-remove-branches = Excluir também os branches locais
dialogs-bulk-remove-has = Tem { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree não foi excluída porque tem alterações sem commit ou commits sem push. Se ela for excluída, isso será perdido.
   *[other] { $count } worktrees não foram excluídas porque têm alterações sem commit ou commits sem push. Se elas forem excluídas, isso será perdido.
}
dialogs-bulk-remove-done = Excluída
dialogs-bulk-remove-run = { $count ->
    [one] Excluir { $count } worktree
   *[other] Excluir { $count } worktrees
}
dialogs-bulk-remove-running = Excluindo… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Mover as conversas desta worktree para o Gasho?
dialogs-end-outside-note = Encerra o Claude Code nestas conversas, abertas fora do Gasho (no Orca ou em um terminal).
dialogs-end-outside-working = Encerra o Claude Code nestas conversas, abertas fora do Gasho (no Orca ou em um terminal). As conversas que ainda estão trabalhando param no meio do trabalho.
dialogs-end-outside-kept = As conversas permanecem em { $server }. Você pode reabrir no Gasho as que quiser continuar, pelas conversas anteriores à esquerda das abas.
dialogs-end-outside-run = Encerrar o Claude Code
dialogs-end-outside-running = Encerrando…
dialogs-end-outside-failed = Não foi possível encerrar o Claude Code
dialogs-end-outside-changed = As conversas ou o estado delas mudaram. Confira a lista e clique em “Encerrar o Claude Code” de novo.
dialogs-end-outside-none-left = Não há mais sessões fora do Gasho para encerrar.
dialogs-end-outside-no-server = Não foi possível encontrar o servidor de trabalho.
dialogs-end-outside-offline = O servidor de trabalho está offline.
dialogs-end-outside-old = Este servidor de trabalho não consegue encerrar sessões fora do Gasho.

## Forking a session

dialogs-fork-title = Fork
dialogs-fork-note = Inicia uma nova sessão na mesma pasta com a conversa até aqui. Você pode continuar usando a sessão original.
dialogs-fork-name = Nome da nova sessão (também aparece no app oficial)
dialogs-fork-name-codex = Nome da nova sessão (também aparece no Codex)
dialogs-fork-name-of = { $name } (fork)
dialogs-fork-name-empty = Digite um nome.
dialogs-fork-name-long = O nome pode ter até 60 caracteres.
dialogs-fork-name-control = Não é possível usar quebras de linha nem caracteres de controle no nome.
dialogs-fork-account-own = { $name } (a mesma da sessão original)
dialogs-fork-run = Criar fork
dialogs-fork-running = Iniciando…
dialogs-fork-failed = Não foi possível criar um fork da sessão.
dialogs-fork-opened = O fork está aberto.

## Renaming a session

dialogs-session-rename-claude = Altera o nome no Gasho e no app oficial. O Claude Code é avisado com /rename (se estiver trabalhando, só depois que terminar).
dialogs-session-rename-codex = Altera o nome no Gasho e no Codex.
dialogs-session-rename-antigravity = Altera o nome no Gasho. O título da conversa no Antigravity continua o mesmo.
dialogs-session-rename-qwen = Altera o nome no Gasho. O título da conversa no Qwen Code continua o mesmo.
dialogs-session-renamed = O nome foi alterado.
dialogs-session-not-renamed = Não foi possível alterar o nome.

## Deleting a session

dialogs-session-remove-title = Excluir esta sessão?
dialogs-session-remove-does = Remove “{ $name }” da lista do Gasho.
dialogs-session-remove-does-claude = Encerra o Claude Code em “{ $name }” e remove a sessão da lista do Gasho.
dialogs-session-remove-stops = { " " }Ela para no meio do trabalho.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } mensagem na fila não será enviada.
   *[other] { " " }{ $count } mensagens na fila não serão enviadas.
}
dialogs-session-remove-kept = A conversa permanece em { $server }. Você pode reabri-la pelas conversas anteriores, à esquerda das abas.
dialogs-session-remove-kept-terminal = A conversa permanece em { $server }. Você pode reabri-la com { $command } em um terminal.
dialogs-session-remove-kept-codex = A conversa permanece no Codex. Você pode abri-la com codex resume em { $server }.
dialogs-session-remove-kept-agent = A conversa permanece no { $agent } em { $server }. Você pode reabri-la pelas conversas anteriores, à esquerda das abas (sem as imagens que você enviou).

## The menus a right click opens

dialogs-menu-rename = Renomear…
dialogs-menu-delete = Excluir…
dialogs-menu-unregister = Remover…
dialogs-menu-unregister-named = Remover { $name }…
dialogs-menu-worktrees = { $count ->
    [one] { $count } worktree selecionada
   *[other] { $count } worktrees selecionadas
}
dialogs-menu-worktrees-kept = Nenhuma das worktrees selecionadas pode ser excluída.
dialogs-menu-fork = Criar fork…
dialogs-menu-pin = Fixar aba
dialogs-menu-unpin = Desafixar aba
dialogs-menu-account-add = Adicionar a { $server }
dialogs-menu-account-add-old = Atualize o gasho-daemon para usar
dialogs-menu-account-default = Tornar padrão do { $provider }
dialogs-menu-account-cvp = CVP ativado
dialogs-menu-account-cvp-note = Mostra “CVP” ao lado do nome do modelo nas sessões com Opus, Sonnet e Mythos
dialogs-menu-account-remove = Remover…
dialogs-menu-account-logout = Sair…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Confirmação
dialogs-plugin-button-yes = Continuar
