# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Plugins
plugins-search = Buscar por nome ou recurso
plugins-tab-installed = Instalados
plugins-tab-find = Explorar
plugins-tab-updates = Atualizações
plugins-none-match = Nenhum plugin corresponde.
plugins-none-to-update = Não há plugins para atualizar.
plugins-none-installed = Nenhum plugin instalado ainda.
plugins-no-catalog = Não há catálogo do GashoPlugins.
plugins-catalog-loading = Carregando o catálogo…
plugins-catalog-empty = O GashoPlugins não tem plugins.
plugins-catalog-not-loaded = O catálogo ainda não foi carregado.
plugins-on-server = Os plugins instalados no servidor Gasho.
plugins-catalog-failed = Não foi possível carregar o catálogo: { $why }

## Updating them all

plugins-update-all = Atualizar todos ({ $count })
plugins-updating-all = Atualizando ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] Atualizar { $count } plugin?
   *[other] Atualizar { $count } plugins?
}
plugins-update-all-how = As novas versões são baixadas do GashoPlugins e substituem as atuais, uma de cada vez. Cada uma começa a rodar na hora, nas telas abertas e no gasho-daemon.
plugins-update-all-failed-one = Se um plugin não puder ser atualizado, ele fica como está, e os demais continuam.
plugins-update-all-leaving = Se você sair desta tela, a atualização em andamento termina, mas os plugins seguintes não são atualizados.
plugins-confirm-update = Atualizar

## A card and its button

plugins-actions = { $count ->
    [one] { $count } ação
   *[other] { $count } ações
}
plugins-asks = O que ele pede ao Gasho
plugins-runs = Comandos que ele executa
plugins-install = Instalar
plugins-installing = Instalando…
plugins-installed = Instalado
plugins-is-installed = Instalado
plugins-update = Atualizar
plugins-updating = Atualizando…
plugins-updated = Atualizado

## What a plugin may do, one to a line

plugins-may-input = Enviar mensagens para sessões
plugins-may-launch = Iniciar sessões
plugins-may-remove-session = Excluir sessões
plugins-may-remove-worktree = Excluir worktrees
plugins-may-notification = Receber notificações das sessões
plugins-may-terminal = Abrir terminais
plugins-may-process = Executar comandos
plugins-may-github-read = Ler dados do GitHub
plugins-may-github-write = Gravar dados no GitHub
plugins-may-files-read = Ler arquivos dos repositórios
plugins-may-session-read = Ler conversas das sessões
plugins-may-session-ask = Fazer perguntas em uma cópia de uma sessão
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = Permissões: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Falhou em um servidor de trabalho.
plugins-old-daemon = Servidor de trabalho com gasho-daemon antigo.
plugins-old-daemons = O gasho-daemon é antigo demais em { $servers }, então esta versão não vai funcionar lá. Atualize o gasho-daemon primeiro.
plugins-old-daemons-of-all = O gasho-daemon é antigo demais em { $servers }, então as novas versões destes plugins não vão funcionar lá: { $plugins }. Atualize o gasho-daemon primeiro.
plugins-not-in-catalog = Não está no catálogo do GashoPlugins.
plugins-absorbed = Agora faz parte do Gasho. Remova o plugin.
plugins-two-themes = Há dois ou mais temas ativados, e o que está em uso é { $theme }. Desative os que você não usa.
plugins-version-needs-api = { $version } requer a API { $api }.
plugins-needs-api = Não funciona neste Gasho (requer a API de plugins { $api }).
plugins-disabled = Está desativado.
plugins-in-development = Em desenvolvimento (vinculado a uma pasta)
plugins-web-part = O que ele adiciona às telas não funciona no app para desktop (use o Gasho no navegador).
plugins-component-views = O que ele adiciona às telas não funciona neste Gasho (funciona no Gasho Canary).

## Its detail

plugins-asks-nothing = Não realiza ações em sessões nem em worktrees
plugins-where = Onde roda
plugins-where-everywhere = No app e em todos os servidores de trabalho
plugins-where-app = Só no app
plugins-where-hub = No app e no servidor Gasho
plugins-where-hub-and-everywhere = No app, no servidor Gasho e em todos os servidores de trabalho
plugins-where-unknown = Também pode rodar fora do app
plugins-open-settings = Abrir as configurações deste plugin
plugins-enabled-at-once = Ele é ativado assim que é instalado.
plugins-detail-installing = Instalando…
plugins-detail-updating = Atualizando…
plugins-detail-changing = Alterando…
plugins-update-to = Atualizar para v{ $version }
plugins-enable = Ativar
plugins-disable = Desativar
plugins-remove = Remover
plugins-remove-link = Remover (excluir o vínculo)
plugins-disabled-everywhere = Está desativado, então não roda em nenhum servidor de trabalho.
plugins-no-working-servers = Nenhum servidor de trabalho registrado ainda.

## How its part on a working server stands

plugins-state-running = Em execução
plugins-state-stopped = Iniciando
plugins-state-off = Desligado
plugins-state-old = gasho-daemon desatualizado
plugins-state-failed = Falhou

## Before it is installed

plugins-install-ask = Instalar { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Ele é ativado assim que é instalado. Os plugins rodam com as mesmas permissões das telas do próprio Gasho.
plugins-install-servers = A parte que roda em servidores de trabalho roda em todos eles, inclusive nos que você registrar depois.

## Removing it, with 元に戻す

plugins-removed = { $name } foi removido
plugins-restored = { $name } foi restaurado

## Its settings

plugins-setting-shared = Igual em todos os dispositivos
plugins-not-a-number = Digite um número.

## Errors

plugins-not-installed-now = Não foi possível instalar.
plugins-not-updated = Não foi possível atualizar.
plugins-not-updated-to = Não foi possível atualizar para { $version }.
plugins-not-removed = Não foi possível remover.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = O plugin não está instalado.
plugins-is-disabled = O plugin está desativado.
plugins-api-unsupported = Esta versão da API de plugins não é compatível.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Este plugin não tem um componente que rode no app (app).
plugins-part-newer-api = Este Gasho consegue rodar a parte “app” de plugins feitos para a API { $api } ou anterior (este plugin usa a { $wanted }).
plugins-part-disabled = { $name } está desativado.
plugins-part-unavailable = Não é possível rodar a parte “app” nesta máquina.
plugins-part-not-here = Não é possível rodar a parte “app” dos plugins nesta tela.
plugins-part-no-wasmtime = Não foi possível preparar o wasmtime: { $error }
plugins-part-no-thread = Não é possível iniciar a thread do plugin: { $error }
plugins-part-no-runtime = Não é possível preparar o ambiente de execução do plugin: { $error }
plugins-part-stopped = O plugin parou.
plugins-part-panicked = O plugin foi interrompido porque o Gasho teve um problema ao executá-lo.
plugins-part-failed = Algo deu errado. Veja os detalhes no log do Gasho.
plugins-component-wrong-shape = O componente não está no formato correto: { $error }
plugins-component-too-large = O componente é grande demais ({ $size } B).
plugins-component-unread = Não foi possível ler o componente: { $error }
plugins-call-no-answer = O servidor Gasho não respondeu.
plugins-call-not-sent = Não foi possível enviar ao servidor Gasho.
plugins-call-bad-json = O valor não é JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Esta visualização não existe mais. Abra-a de novo.
plugins-view-unknown-part = Esta versão do Gasho não consegue mostrar este elemento
plugins-view-bad-tree = A árvore da visualização não está no formato correto.
plugins-view-no-part = A parte do plugin que mostra esta visualização não está em execução.
plugins-view-starting = Iniciando…
plugins-view-old-daemon = O gasho-daemon deste servidor de trabalho é antigo demais para executar este plugin. Atualize o gasho-daemon.
plugins-view-part-failed = Não foi possível executar o plugin.
plugins-view-server-missing = Não foi possível encontrar o servidor de trabalho desta visualização.
plugins-view-server-offline = Sem conexão com { $server }, então não é possível mostrar esta visualização.
plugins-view-unusable = Não é possível mostrar esta visualização porque o plugin { $plugin } não pode ser usado em { $server } ({ $why }).
plugins-view-why-old = a versão em execução não consegue mostrá-la
plugins-view-why-not-there = não está instalado nesse servidor
plugins-view-too-many = Há muitas visualizações de plugins abertas. Feche as outras.
plugins-view-timed-out = Demorou demais, então a execução foi interrompida.
plugins-view-offline = O servidor de trabalho está offline. Quando ele se conectar, você poderá continuar de onde parou.
plugins-view-still-loading = A visualização está sendo carregada. Aguarde um momento e tente de novo.
plugins-view-not-sent-why = Não foi possível enviar. { $why }
plugins-view-hub-lost-unsent = Não foi possível enviar: a conexão com o servidor Gasho caiu.
plugins-view-server-lost = A conexão com o servidor de trabalho caiu, então o resultado é desconhecido.
plugins-view-server-lost-unsent = Não foi possível enviar: a conexão com o servidor de trabalho caiu.
plugins-view-part-lost = O plugin parou, então o resultado é desconhecido.
plugins-view-part-lost-unsent = Não foi possível enviar: o plugin parou.
plugins-view-no-terminal = O terminal desta sessão não está aberto.
plugins-number-between = Digite um número de { $min } a { $max }.
plugins-number-at-least = Digite um número maior ou igual a { $min }.
plugins-number-at-most = Digite um número menor ou igual a { $max }.
plugins-view-board-keys = Mova o cartão com as setas do teclado e solte-o com Enter. Esc o devolve ao lugar.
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
plugins-view-picker-loading = Carregando…
plugins-view-picker-none = Nenhum resultado.
plugins-view-picker-more = Há mais resultados. Continue digitando o nome.
plugins-view-picker-apply = Aplicar
plugins-view-unknown-server = Servidor de trabalho desconhecido: { $server }.
plugins-view-no-session = Não foi possível encontrar esta sessão ({ $id }). Ela foi encerrada ou o gasho-daemon do servidor de trabalho dela não está conectado.
plugins-view-no-worktree = Não foi possível encontrar esta worktree ({ $path }).
plugins-view-one-talk = Uma visualização só pode mostrar uma conversa.
plugins-view-not-managed = Esta sessão não é mostrada porque não foi iniciada pelo Gasho.
plugins-view-may-not-send = O plugin { $plugin } não tem permissão para enviar mensagens para sessões (permissions no gasho-plugin.json).
plugins-view-talk-unread = Não foi possível ler a conversa: { $why }
plugins-view-talk-waits = A sessão está aguardando você. Responda na tela da sessão.
plugins-view-talk-works = Trabalhando…
plugins-no-page = Esta página não existe.
plugins-no-panel = Este painel não existe.
plugins-no-settings = Não há tela de configurações.
plugins-no-tile = Este bloco não existe.
plugins-no-view = Esta visualização não existe.
plugins-not-on-server = Este plugin não está instalado no servidor Gasho.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = Não foi possível mover “{ $session }” ({ $why }).
