# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Plugins
plugins-search = Procurar por nome ou função
plugins-tab-installed = Instalados
plugins-tab-find = Explorar
plugins-tab-updates = Atualizações
plugins-none-match = Nenhum plugin correspondente.
plugins-none-to-update = Não há plugins para atualizar.
plugins-none-installed = Ainda não há plugins instalados.
plugins-no-catalog = Não há catálogo do GashoPlugins.
plugins-catalog-loading = A carregar o catálogo…
plugins-catalog-empty = O GashoPlugins não tem plugins.
plugins-catalog-not-loaded = O catálogo ainda não foi carregado.
plugins-on-server = Os plugins instalados no servidor Gasho.
plugins-catalog-failed = Não foi possível carregar o catálogo: { $why }

## Updating them all

plugins-update-all = Atualizar tudo ({ $count })
plugins-updating-all = A atualizar ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] Atualizar { $count } plugin?
   *[other] Atualizar { $count } plugins?
}
plugins-update-all-how = As novas versões são descarregadas do GashoPlugins e substituem as atuais, uma de cada vez. Cada uma começa logo a funcionar, nos ecrãs abertos e no gasho-daemon.
plugins-update-all-failed-one = Um plugin que não possa ser atualizado fica como está e os restantes continuam.
plugins-update-all-leaving = Se sair deste ecrã, a atualização do plugin em curso termina, mas os seguintes não são atualizados.
plugins-confirm-update = Atualizar

## A card and its button

plugins-actions = { $count ->
    [one] { $count } ação
   *[other] { $count } ações
}
plugins-asks = O que o plugin pede ao Gasho para fazer
plugins-runs = Comandos que o plugin executa
plugins-install = Instalar
plugins-installing = A instalar…
plugins-installed = Instalado
plugins-is-installed = Instalado
plugins-update = Atualizar
plugins-updating = A atualizar…
plugins-updated = Atualizado

## What a plugin may do, one to a line

plugins-may-input = Enviar mensagens para sessões
plugins-may-launch = Iniciar novas sessões
plugins-may-remove-session = Eliminar sessões
plugins-may-remove-worktree = Eliminar worktrees
plugins-may-notification = Receber as notificações das sessões
plugins-may-terminal = Abrir terminais
plugins-may-process = Executar comandos
plugins-may-github-read = Ler dados do GitHub
plugins-may-github-write = Escrever dados no GitHub
plugins-may-files-read = Ler ficheiros dos repositórios
plugins-may-session-read = Ler as conversas das sessões
plugins-may-session-ask = Fazer perguntas numa cópia de uma sessão
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = Permissões: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Não corre em nenhum servidor de trabalho.
plugins-old-daemon = Há um gasho-daemon desatualizado.
plugins-old-daemons = O gasho-daemon é demasiado antigo em { $servers }, por isso esta versão não vai funcionar aí. Atualize primeiro o gasho-daemon.
plugins-old-daemons-of-all = O gasho-daemon é demasiado antigo em { $servers }, por isso as novas versões destes plugins não vão funcionar aí: { $plugins }. Atualize primeiro o gasho-daemon.
plugins-not-in-catalog = Não está no catálogo do GashoPlugins.
plugins-absorbed = Já faz parte do Gasho. Remova o plugin.
plugins-two-themes = Há dois ou mais temas ativados, e o que está em uso é { $theme }. Desative os que não usa.
plugins-version-needs-api = { $version } requer a API { $api }.
plugins-needs-api = Este Gasho não o pode usar (requer a API de plugins { $api }).
plugins-disabled = Está desativado.
plugins-in-development = Em desenvolvimento (ligado a uma pasta)
plugins-web-part = A parte que acrescenta aos ecrãs não funciona na app Gasho para computador (use o browser).
plugins-component-views = A parte que acrescenta aos ecrãs não funciona neste Gasho (funciona no Gasho Canary).

## Its detail

plugins-asks-nothing = Não atua em sessões nem em worktrees
plugins-where = Onde corre
plugins-where-everywhere = Na app e em todos os servidores de trabalho
plugins-where-app = Só na app
plugins-where-hub = Na app e no servidor Gasho
plugins-where-hub-and-everywhere = Na app, no servidor Gasho e em todos os servidores de trabalho
plugins-where-unknown = Também pode correr fora da app
plugins-open-settings = Abrir as definições deste plugin
plugins-enabled-at-once = É ativado assim que é instalado.
plugins-detail-installing = A instalar…
plugins-detail-updating = A atualizar…
plugins-detail-changing = A alterar…
plugins-update-to = Atualizar para v{ $version }
plugins-enable = Ativar
plugins-disable = Desativar
plugins-remove = Remover
plugins-remove-link = Remover (eliminar a ligação à pasta)
plugins-disabled-everywhere = Está desativado, por isso não corre em nenhum servidor de trabalho.
plugins-no-working-servers = Ainda não há servidores de trabalho registados.

## How its part on a working server stands

plugins-state-running = Em execução
plugins-state-stopped = A iniciar
plugins-state-off = Desativado
plugins-state-old = gasho-daemon desatualizado
plugins-state-failed = Falhou

## Before it is installed

plugins-install-ask = Instalar { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = É ativado assim que é instalado. Os plugins funcionam com as mesmas permissões que os ecrãs do próprio Gasho.
plugins-install-servers = A parte que corre nos servidores de trabalho corre em todos eles, incluindo os que registar mais tarde.

## Removing it, with 元に戻す

plugins-removed = { $name } removido
plugins-restored = { $name } reposto

## Its settings

plugins-setting-shared = Partilhada por todos os dispositivos
plugins-not-a-number = Introduza um número.

## Errors

plugins-not-installed-now = Não foi possível instalar.
plugins-not-updated = Não foi possível atualizar.
plugins-not-updated-to = Não foi possível atualizar para { $version }.
plugins-not-removed = Não foi possível remover.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = O plugin não está instalado.
plugins-is-disabled = O plugin está desativado.
plugins-api-unsupported = Esta versão da API de plugins não é suportada.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Este plugin não tem nenhum componente que corra na app (app).
plugins-part-newer-api = Este Gasho consegue executar a parte “app” de plugins feitos para a API { $api } ou anterior (este plugin usa a { $wanted }).
plugins-part-disabled = O plugin { $name } está desativado.
plugins-part-unavailable = Não é possível executar a parte “app” nesta máquina.
plugins-part-not-here = Não é possível executar a parte “app” dos plugins neste ecrã.
plugins-part-no-wasmtime = Não foi possível preparar o wasmtime: { $error }
plugins-part-no-thread = Não é possível iniciar a thread do plugin: { $error }
plugins-part-no-runtime = Não é possível preparar o ambiente de execução do plugin: { $error }
plugins-part-stopped = O plugin parou.
plugins-part-panicked = O plugin foi interrompido porque o Gasho teve um problema ao executá-lo.
plugins-part-failed = Algo correu mal. Consulte os detalhes no log do Gasho.
plugins-component-wrong-shape = O componente não tem o formato correto: { $error }
plugins-component-too-large = O componente é demasiado grande ({ $size } B).
plugins-component-unread = Não foi possível ler o componente: { $error }
plugins-call-no-answer = O servidor Gasho não respondeu.
plugins-call-not-sent = Não foi possível enviar para o servidor Gasho.
plugins-call-bad-json = O valor não é JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Esta vista já não existe. Abra-a novamente.
plugins-view-unknown-part = Esta versão do Gasho não consegue mostrar este elemento
plugins-view-bad-tree = A árvore da vista não tem o formato correto.
plugins-view-no-part = A parte do plugin que mostra esta vista não está em execução.
plugins-view-starting = A iniciar…
plugins-view-old-daemon = O gasho-daemon deste servidor de trabalho é demasiado antigo para executar este plugin. Atualize o gasho-daemon.
plugins-view-part-failed = Não foi possível executar o plugin.
plugins-view-server-missing = Não foi possível encontrar o servidor de trabalho desta vista.
plugins-view-server-offline = Sem ligação a { $server }, por isso não é possível mostrar esta vista.
plugins-view-unusable = Não é possível mostrar esta vista porque o plugin { $plugin } não pode ser usado em { $server } ({ $why }).
plugins-view-why-old = a versão em execução não consegue mostrá-la
plugins-view-why-not-there = não está instalado nesse servidor
plugins-view-too-many = Há demasiadas vistas de plugins abertas. Feche as outras.
plugins-view-timed-out = Demorou demasiado tempo, por isso a execução foi interrompida.
plugins-view-offline = O servidor de trabalho está offline. Quando voltar a estar ligado, pode continuar onde ficou.
plugins-view-still-loading = A vista está a ser carregada. Aguarde um momento e tente novamente.
plugins-view-not-sent-why = Não foi possível enviar. { $why }
plugins-view-hub-lost-unsent = Não foi possível enviar: a ligação ao servidor Gasho foi perdida.
plugins-view-server-lost = A ligação ao servidor de trabalho foi perdida, por isso o resultado é desconhecido.
plugins-view-server-lost-unsent = Não foi possível enviar: a ligação ao servidor de trabalho foi perdida.
plugins-view-part-lost = O plugin parou, por isso o resultado é desconhecido.
plugins-view-part-lost-unsent = Não foi possível enviar: o plugin parou.
plugins-view-no-terminal = O terminal desta sessão não está aberto.
plugins-number-between = Introduza um número entre { $min } e { $max }.
plugins-number-at-least = Introduza um número igual ou superior a { $min }.
plugins-number-at-most = Introduza um número igual ou inferior a { $max }.
plugins-view-board-keys = Mova o cartão com as teclas de seta e largue-o com Enter. Esc devolve-o ao lugar.
plugins-view-menu = Menu
plugins-view-details = Detalhes
plugins-view-pick = Escolher
plugins-view-choose = Escolha uma opção
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = Remover { $name }
plugins-view-lines-before = { $count ->
    [one] Mostrar { $count } linha anterior
   *[other] Mostrar { $count } linhas anteriores
}
plugins-view-lines-after = { $count ->
    [one] Mostrar mais { $count } linha
   *[other] Mostrar mais { $count } linhas
}
plugins-view-bad-image = Não é possível ler este formato
plugins-view-filter = Filtrar
plugins-view-create = Criar “{ $name }”
plugins-view-picker-loading = A carregar…
plugins-view-picker-none = Nenhum resultado.
plugins-view-picker-more = Há mais resultados. Continue a escrever o nome.
plugins-view-picker-apply = Aplicar
plugins-view-unknown-server = Servidor de trabalho desconhecido: { $server }.
plugins-view-no-session = Não foi possível encontrar esta sessão ({ $id }). A sessão terminou ou o gasho-daemon do respetivo servidor de trabalho não está ligado.
plugins-view-no-worktree = Não foi possível encontrar esta worktree ({ $path }).
plugins-view-one-talk = Uma vista só pode mostrar uma conversa.
plugins-view-not-managed = Esta sessão não é mostrada porque não foi iniciada a partir do Gasho.
plugins-view-may-not-send = O plugin { $plugin } não tem permissão para enviar mensagens para sessões (permissions em gasho-plugin.json).
plugins-view-talk-unread = Não foi possível ler a conversa: { $why }
plugins-view-talk-waits = A sessão está à sua espera. Responda no ecrã da sessão.
plugins-view-talk-works = A trabalhar…
plugins-no-page = Esta página não existe.
plugins-no-panel = Este painel não existe.
plugins-no-settings = Não há ecrã de definições.
plugins-no-tile = Este mosaico não existe.
plugins-no-view = Esta vista não existe.
plugins-not-on-server = Este plugin não está instalado no servidor Gasho.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = Não foi possível mover “{ $session }” ({ $why }).
