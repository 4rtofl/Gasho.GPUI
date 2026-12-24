# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Iniciar uma nova sessão
clone-launch-note = Inicia uma sessão em um servidor de trabalho. Você pode escrever para ela pelo Gasho.
clone-launch-note-claude = Inicia { $command } em um servidor de trabalho. Você pode escrever para a sessão pelo Gasho e também usá-la pelo app oficial.
clone-launch-no-server = Nenhum servidor de trabalho consegue iniciar uma sessão. É preciso um que esteja conectado e consiga abrir terminais para as sessões (veja a linha sobre terminais no gasho-daemon doctor).
clone-launch-server = Servidor de trabalho
clone-launch-name = Nome (opcional)
clone-launch-name-claude = Nome (opcional; aparece no app oficial)
clone-launch-name-by-codex = Se vazio, o Codex dá um nome
clone-launch-name-by-message = Se vazio, usa a 1ª mensagem
clone-launch-name-example = Exemplo: pesquisa do Bobert
clone-launch-agent = Agente
clone-launch-account-default = { $name } (padrão)
clone-launch-other-folder = Digitar outra pasta…
clone-launch-folder-example = /home/rg/repos/… (caminho absoluto)
clone-launch-folders-note = A lista mostra as pastas em que o Claude Code confia e as pastas pai delas. Se o Claude Code ainda não confia em uma pasta, o Gasho pergunta se você confia nela antes de iniciar a sessão.
clone-launch-folders-note-old = A lista mostra as pastas em que o Claude Code já confia. Para usar outra pasta, inicie o claude nela uma vez em um terminal e confirme que confia nela.
clone-launch-start = Iniciar
clone-launch-starting = Iniciando… (até 30 segundos)
clone-launch-started = A sessão foi iniciada.
clone-launch-open = Abrir sessão

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Atualize o gasho-daemon em { $server } para 0.10.0 ou posterior para criar pastas e clonar repositórios.
clone-launch-new-folder = Nova pasta
clone-launch-from-github = Clonar do GitHub
clone-launch-new-folder-name = Nome da pasta a criar dentro da selecionada
clone-launch-make = Criar
clone-launch-making = Criando…
clone-launch-made = A pasta foi criada e selecionada
clone-launch-not-made = Não foi possível criar a pasta.
clone-launch-repo = Repositório (owner/name ou uma URL do GitHub)
clone-launch-repo-example = Exemplo: owner/repo
clone-launch-clone-name = Nome da pasta (opcional; se vazio, o nome do repositório)
clone-launch-clone-name-empty = Digite um nome para a pasta de destino do clone.
clone-launch-clone-note = Executa { $command } com o GitHub CLI em { $server }. É preciso ter feito login no gh. Repositórios grandes levam alguns minutos.
clone-launch-clone = Clonar
clone-launch-cloning = Clonando…
clone-launch-cloned = { $repo } foi clonado
clone-launch-pick-made = Usar esta pasta

## Claude Code's question whether to trust the folder

clone-trust-title = O Claude Code ainda não confia nesta pasta
clone-trust-note = Se você confiar nela, o Claude Code poderá ler e gravar os arquivos desta pasta e executar comandos. As configurações da pasta também serão usadas (como as permissões e os hooks em .claude/settings.json). Confie apenas no que você criou e em repositórios que conhece bem. O Claude Code guarda sua escolha e não vai perguntar de novo.
clone-trust-warnings = Avisos do Claude Code
clone-trust-mcp = Se o .mcp.json da pasta tiver servidores MCP, o Gasho não os ativa (a sessão é iniciada com eles desativados).
clone-trust-start = Confiar e iniciar

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Digite um nome para a pasta.
clone-folder-name-spaces = O nome da pasta não pode começar nem terminar com espaço.
clone-folder-name-reserved = Não é possível usar este nome.
clone-folder-name-slash = Não é possível usar / no nome de uma pasta.
clone-folder-name-control = Não é possível usar quebras de linha nem caracteres de controle no nome de uma pasta.
clone-folder-name-dash = O nome não pode começar com “-”.
clone-folder-name-long = O nome da pasta é longo demais.
clone-repo-empty = Digite um repositório para clonar.
clone-repo-long = O nome ou a URL do repositório é longo demais.
clone-repo-form = Digite o repositório como “owner/name” ou a URL dele no GitHub.
clone-parent-empty = Digite a pasta de destino do clone.
clone-parent-not-absolute = Digite o caminho absoluto da pasta de destino do clone.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Repositório para clonar (owner/name ou URL)
clone-search-place = Busque uma pasta ou digite o caminho (/…)
clone-search-name = Nome da pasta
clone-step-repo = Repositório
clone-step-place = Local
clone-step-name = Nome
clone-step-clone = Clonar
clone-status-cloning = Clonando
clone-status-registering = Adicionando à barra lateral
clone-status-done = Concluído
clone-status-not-registered = Não foi possível adicionar

## Its list where no working server can clone

clone-no-server = Nenhum servidor de trabalho consegue clonar
clone-no-server-note = É preciso um servidor de trabalho conectado com o gasho-daemon 0.10.0 ou posterior.
clone-servers = Servidores de trabalho
clone-server-old = O gasho-daemon é anterior à versão 0.10.0

## Its list of the repositories

clone-repos-mine = Seus repositórios no GitHub
clone-repos-loading = Carregando
clone-repos-matching = Repositórios correspondentes
clone-repos-no-match = Nenhum repositório corresponde. Digite owner/name ou uma URL para clonar diretamente.
clone-repos-failed = Não foi possível obter seus repositórios
clone-repos-failed-hint = Digite owner/name ou uma URL para clonar diretamente.
clone-repo-typed = Clona exatamente o que você digitou

## Its list of the folders to clone into

clone-place-typed = Pasta que você digitou
clone-place-repos = { $count ->
    [one] Tem { $count } repositório que você adicionou
   *[other] Tem { $count } repositórios que você adicionou
}
clone-place-holder = { $count ->
    [one] Tem { $count } pasta confiável
   *[other] Tem { $count } pastas confiáveis
}
clone-place-trusted = O Claude Code confia nela
clone-place-no-match = Nenhuma pasta corresponde. Digite um caminho começando com / para clonar nessa pasta.
clone-place-server-offline = Offline, não é possível clonar agora
clone-place-server-old = Não é possível clonar agora: gasho-daemon anterior a 0.10.0

## Its folder's name

clone-name-at = Clonar em
clone-name-does = Clona { $repo } em { $server }
clone-name-taken = Esta pasta já existe. Use outro nome.
clone-name-server-offline = Não é possível clonar em { $server } agora porque está offline. Escolha outro local.
clone-name-server-old = Não é possível clonar em { $server } agora porque o gasho-daemon é anterior à versão 0.10.0. Escolha outro local.

## The clone as it goes, and how it ended

clone-stage-register = Adicionar à barra lateral
clone-stage-wait = Repositórios grandes podem levar até 10 minutos. Não é possível fechar esta janela até terminar.
clone-done-start = Iniciar uma sessão aqui
clone-failed = Não foi possível clonar
clone-failed-unknown = Não foi possível clonar.
clone-failed-again = Escolher outro repositório
clone-not-registered = O repositório foi clonado, mas não foi possível adicioná-lo
clone-not-registered-unknown = O motivo é desconhecido.
clone-not-registered-again = Tentar adicionar de novo

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Talvez o repositório não tenha sido clonado
clone-lost-cloning-hub = A conexão com o servidor Gasho caiu durante a clonagem. O clone pode ainda estar em andamento no servidor de trabalho.
clone-lost-cloning-server = O servidor de trabalho perdeu a conexão com o servidor Gasho durante a clonagem. O clone pode ainda estar em andamento lá.
clone-lost-cloning-hint = Esta pasta vai existir quando a clonagem terminar. { $register }
clone-lost-cloning-server-hint = Esta pasta vai existir quando a clonagem terminar. Aguarde até o servidor de trabalho se conectar de novo. { $register }
clone-lost-registering = O repositório foi clonado, mas talvez não tenha sido adicionado
clone-lost-registering-hub = A conexão com o servidor Gasho caiu enquanto o repositório era adicionado.
clone-lost-registering-server = O servidor de trabalho perdeu a conexão com o servidor Gasho enquanto o repositório era adicionado.
clone-lost-registering-hint = Não aparece na lista da barra lateral? { $register }
clone-lost-registering-server-hint = Ainda não aparece na lista da barra lateral depois que o servidor de trabalho se conectou de novo? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Pasta criada: { $path }
clone-left-folder-not-made = Não foi possível criar a pasta: { $why }
clone-left-cloned = Repositório clonado em { $path }
clone-left-not-cloned = Não foi possível clonar: { $why }
clone-left-needs-trust = O Claude Code está perguntando se você confia na pasta. Inicie a sessão de novo para responder.

## The panel that adds a repository, beside the worktrees' title

clone-add = Adicionar repositório
clone-add-search = Busque ou digite um caminho começando com /
clone-add-from-github = Clonar do GitHub…
clone-add-offered = Repositórios para adicionar
clone-add-typed = Pasta que você digitou
clone-add-unreadable = Repositórios que não podem ser lidos
clone-add-unregister = Remover
clone-add-done = Adicionado
clone-add-start = Iniciar uma sessão
clone-add-registered = Já adicionado
clone-add-failed = Não foi possível adicionar.
clone-add-refused = Ao adicionar { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = Não há servidores de trabalho.
clone-add-none-connected = Nenhum servidor de trabalho está conectado.
clone-add-server-offline = { $server } está offline. Você poderá adicionar repositórios quando a conexão voltar.
clone-add-server-old = O gasho-daemon em { $server } é antigo demais para adicionar repositórios. Atualize o gasho-daemon.
clone-add-offers-old = O gasho-daemon em { $server } é antigo demais para sugerir repositórios. Atualize o gasho-daemon para ver sugestões.
clone-add-no-match =
    Nenhum repositório corresponde.
    Digite um caminho começando com / para adicionar uma pasta que não está na lista.
clone-add-none-trusted =
    Não há repositórios Git nas pastas em que o Claude Code confia.
    Digite um caminho começando com / para adicionar outra pasta.
clone-add-all-registered =
    Todos os repositórios encontrados já foram adicionados.
    Digite um caminho começando com / para adicionar outra pasta.

## The sidebar's list while it is empty

clone-add-none-yet = Nenhum repositório ainda.
clone-add-none-shown = Nenhum repositório para mostrar.
