# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Iniciar uma nova sessão
clone-launch-note = Inicia uma sessão num servidor de trabalho. Pode escrever nela a partir do Gasho.
clone-launch-note-claude = Inicia { $command } num servidor de trabalho. Pode escrever na sessão a partir do Gasho e também usá-la na app oficial.
clone-launch-no-server = Nenhum servidor de trabalho consegue iniciar novas sessões. É preciso um que esteja ligado e que consiga abrir terminais para as sessões (veja a linha sobre terminais no gasho-daemon doctor).
clone-launch-server = Servidor de trabalho
clone-launch-name = Nome (opcional)
clone-launch-name-claude = Nome (opcional, aparece na app oficial)
clone-launch-name-by-codex = Se vazio, o Codex dá o nome
clone-launch-name-by-message = Se vazio, usa a primeira mensagem
clone-launch-name-example = Exemplo: Pesquisa do Bobert
clone-launch-agent = Agente
clone-launch-account-default = { $name } (predefinida)
clone-launch-other-folder = Introduzir outra pasta…
clone-launch-folder-example = /home/rg/repos/… (caminho absoluto)
clone-launch-folders-note = A lista mostra as pastas em que o Claude Code confia e as respetivas pastas-mãe. Se o Claude Code ainda não confiar numa pasta, é-lhe perguntado se quer confiar nela antes de a sessão começar.
clone-launch-folders-note-old = A lista mostra as pastas em que o Claude Code já confia. Para usar outra pasta, execute claude nela uma vez, num terminal, e confie na pasta.
clone-launch-start = Iniciar
clone-launch-starting = A iniciar… (até 30 segundos)
clone-launch-started = A nova sessão foi iniciada.
clone-launch-open = Abrir sessão

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Para criar pastas e clonar repositórios, atualize o gasho-daemon em { $server } para a versão 0.10.0 ou posterior.
clone-launch-new-folder = Nova pasta
clone-launch-from-github = Clonar do GitHub
clone-launch-new-folder-name = Nome da pasta a criar na pasta selecionada
clone-launch-make = Criar
clone-launch-making = A criar…
clone-launch-made = Pasta criada e selecionada
clone-launch-not-made = Não foi possível criar a pasta.
clone-launch-repo = Repositório (owner/name ou um URL do GitHub)
clone-launch-repo-example = Exemplo: owner/repo
clone-launch-clone-name = Nome da pasta (opcional; se vazio, o nome do repositório)
clone-launch-clone-name-empty = Introduza um nome para a pasta de destino do clone.
clone-launch-clone-note = Executa { $command } com o GitHub CLI em { $server }. O gh tem de ter o login feito. Os repositórios grandes demoram alguns minutos.
clone-launch-clone = Clonar
clone-launch-cloning = A clonar…
clone-launch-cloned = Clonado: { $repo }
clone-launch-pick-made = Usar esta pasta

## Claude Code's question whether to trust the folder

clone-trust-title = O Claude Code ainda não confia nesta pasta
clone-trust-note = Se confiar nela, o Claude Code pode ler e escrever os ficheiros desta pasta e executar comandos. As definições da pasta também são usadas (como as permissões e os hooks em .claude/settings.json). Confie apenas no que criou e em repositórios que conhece bem. O Claude Code memoriza a escolha e não volta a perguntar.
clone-trust-warnings = Avisos do Claude Code
clone-trust-mcp = Se o .mcp.json da pasta tiver servidores MCP, o Gasho não os ativa (a sessão começa com eles desativados).
clone-trust-start = Confiar e iniciar

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Introduza o nome da pasta.
clone-folder-name-spaces = O nome da pasta não pode começar nem terminar com um espaço.
clone-folder-name-reserved = Não é possível usar este nome.
clone-folder-name-slash = Não é possível usar / no nome de uma pasta.
clone-folder-name-control = Não é possível usar quebras de linha nem caracteres de controlo no nome de uma pasta.
clone-folder-name-dash = O nome não pode começar por “-”.
clone-folder-name-long = O nome da pasta é demasiado longo.
clone-repo-empty = Introduza o repositório a clonar.
clone-repo-long = O nome ou o URL do repositório é demasiado longo.
clone-repo-form = Introduza o repositório como “owner/name” ou o respetivo URL do GitHub.
clone-parent-empty = Introduza a pasta onde clonar.
clone-parent-not-absolute = Introduza o caminho absoluto da pasta onde clonar.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Repositório a clonar (owner/name ou URL)
clone-search-place = Procure a pasta ou escreva o caminho (/…)
clone-search-name = Nome da pasta
clone-step-repo = Repositório
clone-step-place = Localização
clone-step-name = Nome
clone-step-clone = Clonar
clone-status-cloning = A clonar
clone-status-registering = A adicionar à barra lateral
clone-status-done = Concluído
clone-status-not-registered = Não foi possível adicionar

## Its list where no working server can clone

clone-no-server = Nenhum servidor de trabalho consegue clonar
clone-no-server-note = É preciso um servidor de trabalho ligado, com o gasho-daemon 0.10.0 ou posterior.
clone-servers = Servidores de trabalho
clone-server-old = O gasho-daemon é anterior à versão 0.10.0

## Its list of the repositories

clone-repos-mine = Os seus repositórios do GitHub
clone-repos-loading = A carregar
clone-repos-matching = Repositórios correspondentes
clone-repos-no-match = Nenhum repositório correspondente. Escreva owner/name ou um URL para o clonar diretamente.
clone-repos-failed = Não foi possível obter os seus repositórios
clone-repos-failed-hint = Escreva owner/name ou um URL para clonar diretamente.
clone-repo-typed = Clona exatamente o que escreveu

## Its list of the folders to clone into

clone-place-typed = Pasta que escreveu
clone-place-repos = { $count ->
    [one] Tem { $count } repositório que adicionou
   *[other] Tem { $count } repositórios que adicionou
}
clone-place-holder = { $count ->
    [one] Tem { $count } pasta de confiança
   *[other] Tem { $count } pastas de confiança
}
clone-place-trusted = Pasta em que o Claude Code confia
clone-place-no-match = Nenhuma pasta correspondente. Escreva um caminho começado por / para clonar nessa pasta.
clone-place-server-offline = Offline: não é possível clonar agora
clone-place-server-old = Não é possível clonar agora: gasho-daemon anterior à versão 0.10.0

## Its folder's name

clone-name-at = Clonar em
clone-name-does = Clona { $repo } em { $server }
clone-name-taken = Esta pasta já existe. Use outro nome.
clone-name-server-offline = Não é possível clonar em { $server } agora porque está offline. Escolha outra localização.
clone-name-server-old = Não é possível clonar em { $server } agora porque o gasho-daemon é anterior à versão 0.10.0. Escolha outra localização.

## The clone as it goes, and how it ended

clone-stage-register = Adicionar à barra lateral
clone-stage-wait = Os repositórios grandes podem demorar até 10 minutos. Não pode fechar esta janela até terminar.
clone-done-start = Iniciar uma nova sessão aqui
clone-failed = Não foi possível clonar
clone-failed-unknown = Não foi possível clonar.
clone-failed-again = Escolher outro repositório
clone-not-registered = Clonado, mas não foi possível adicioná-lo
clone-not-registered-unknown = O motivo é desconhecido.
clone-not-registered-again = Tentar adicionar novamente

## The clone whose end is not known: the connection was lost

clone-lost-cloning = O clone pode não ter sido concluído
clone-lost-cloning-hub = A ligação ao servidor Gasho foi perdida durante o clone. O clone pode ainda estar em curso no servidor de trabalho.
clone-lost-cloning-server = O servidor de trabalho perdeu a ligação ao servidor Gasho durante o clone. O clone pode ainda estar em curso no servidor de trabalho.
clone-lost-cloning-hint = Esta pasta vai existir quando o clone terminar. { $register }
clone-lost-cloning-server-hint = Esta pasta vai existir quando o clone terminar. Espere até o servidor de trabalho voltar a estar ligado. { $register }
clone-lost-registering = Clonado, mas pode não ter sido adicionado
clone-lost-registering-hub = A ligação ao servidor Gasho foi perdida enquanto o repositório era adicionado.
clone-lost-registering-server = O servidor de trabalho perdeu a ligação ao servidor Gasho enquanto o repositório era adicionado.
clone-lost-registering-hint = Não aparece na lista da barra lateral? { $register }
clone-lost-registering-server-hint = Continua a não aparecer na lista da barra lateral depois de o servidor de trabalho voltar a estar ligado? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Pasta criada: { $path }
clone-left-folder-not-made = Não foi possível criar a pasta: { $why }
clone-left-cloned = Repositório clonado em { $path }
clone-left-not-cloned = Não foi possível clonar: { $why }
clone-left-needs-trust = O Claude Code está a perguntar se confia na pasta. Volte a iniciar uma nova sessão para responder.

## The panel that adds a repository, beside the worktrees' title

clone-add = Adicionar repositório
clone-add-search = Procure ou escreva um caminho começado por /
clone-add-from-github = Clonar do GitHub…
clone-add-offered = Repositórios a adicionar
clone-add-typed = Pasta que escreveu
clone-add-unreadable = Repositórios que não podem ser lidos
clone-add-unregister = Remover
clone-add-done = Adicionado
clone-add-start = Nova sessão
clone-add-registered = Já adicionado
clone-add-failed = Não foi possível adicionar.
clone-add-refused = Adicionar { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = Não há servidores de trabalho.
clone-add-none-connected = Nenhum servidor de trabalho está ligado.
clone-add-server-offline = { $server } está offline. Quando voltar a estar ligado, pode adicionar repositórios.
clone-add-server-old = O gasho-daemon em { $server } é demasiado antigo para adicionar repositórios. Atualize o gasho-daemon.
clone-add-offers-old = O gasho-daemon em { $server } é demasiado antigo para sugerir repositórios. Atualize o gasho-daemon para ver sugestões.
clone-add-no-match =
    Nenhum repositório correspondente.
    Escreva um caminho começado por / para adicionar uma pasta que não está na lista.
clone-add-none-trusted =
    Não há repositórios Git nas pastas em que o Claude Code confia.
    Escreva um caminho começado por / para adicionar outra pasta.
clone-add-all-registered =
    Todos os repositórios encontrados já foram adicionados.
    Escreva um caminho começado por / para adicionar outra pasta.

## The sidebar's list while it is empty

clone-add-none-yet = Ainda não há repositórios.
clone-add-none-shown = Não há repositórios para mostrar.
