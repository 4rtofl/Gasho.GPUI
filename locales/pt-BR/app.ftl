# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } terminou
app-notification-error = { $session } parou com um erro
app-notification-question = { $session } tem uma pergunta para você
app-notification-plan = { $session } está aguardando você aprovar o plano
app-notification-permission = { $session } está aguardando sua permissão
app-notification-idle = { $session }: pronta para o próximo prompt
app-notice-done = Resposta concluída
app-notice-permission = Aguardando você
app-notice-idle = Pronta para o próximo prompt
app-notice-error = Parou com um erro
app-notification-open = Abrir

## Before the connection (src/ui/auth.rs)

app-connecting = Conectando ao servidor Gasho…
app-connect-failed = Não é possível conectar ao servidor Gasho
app-connect-failed-note = Novas tentativas são feitas automaticamente. Se você mudou a URL, clique em “Reconectar”.
app-server-url = URL do servidor
app-reconnect = Reconectar
app-register-again = Registrar de novo
app-register-title = Registrar este dispositivo
app-register-note = Para usar o Gasho, registre este dispositivo com um código de registro.
app-registration-code = Código de registro
app-device-name = Nome deste dispositivo
app-code-how = Obtenha um código de registro de uma destas formas. O código vale por 10 minutos e só pode ser usado uma vez.
app-code-by-command = Execute { $command } no servidor Gasho
app-code-by-device = Em um dispositivo registrado, abra a tela Dispositivos do Gasho
app-connects-to = Servidor: { $url }
app-change-server = Alterar

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = O servidor Gasho (gasho-hub) está em uma versão mais antiga que a deste app, então algumas coisas não vão funcionar direito. Atualize o servidor Gasho na tela Dispositivos.
app-outdated = O app GPUI (gasho-gpui) está em uma versão mais antiga que a do servidor Gasho, então algumas coisas não vão funcionar direito. Atualize o app GPUI.
app-open-devices = Abrir Dispositivos
app-open-releases = Abrir as versões do app GPUI
app-list-unread-newer = Não foi possível ler a nova lista recebida do servidor Gasho (gasho-hub). A lista exibida é a anterior, então algumas partes estão desatualizadas.
app-list-unread-first = Não foi possível ler a lista recebida do servidor Gasho (gasho-hub), então não é possível mostrar os servidores de trabalho nem as sessões.
app-list-unread-update = { $told } Atualize o app GPUI e o servidor Gasho para as versões mais recentes.
app-list-unread = Não foi possível ler a lista.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = A versão { $version } está disponível. Atualize o app da mesma forma que você o instalou.
app-update-by-package = A versão { $version } está disponível. Atualize o app com este comando.
app-update-move-app = A versão { $version } está disponível. Para atualizar por aqui, mova { $app }.app para a pasta Aplicativos e reabra o app.
app-update-downloading = Baixando a versão { $version } ({ $percent }%)
app-update-checking = Verificando a versão { $version }…
app-update-ready = A versão { $version } está pronta. Se você reabrir o app, os textos não enviados serão perdidos.
app-update-ready-unsaved = A versão { $version } está pronta. Se você reabrir o app, os textos não enviados e as alterações não salvas em arquivos serão perdidos.
app-update-leave = Reabrir
app-update-leaving = Reabrindo com a versão { $version }…
app-update-failed = Não foi possível atualizar para a versão { $version }. { $why }.
app-update-again = Tentar de novo
app-update-open-release = Abrir a página da versão
app-update-did-not-start = A versão { $version } não iniciou, então o app voltou para a { $this }.
app-update-not-put = Não foi possível substituir o app pela versão { $version }, então ele foi reaberto na { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Início
app-worktree-not-listed = Esta worktree não está na barra lateral.
app-worktree-empty = Esta worktree não tem sessões. Inicie uma com o + à direita das abas ou reabra uma conversa anterior pelo histórico à esquerda.
app-worktree-empty-without-tabs = Esta worktree não tem sessões. Inicie uma ou reabra uma conversa anterior pelo histórico, à esquerda na linha de cima.
app-worktree-of-registered = Esta é uma worktree de um repositório que você adicionou, então ela fica na barra lateral enquanto o Git a listar.
app-worktree-of-registered-named = Esta é uma worktree de um repositório que você adicionou ({ $repo }), então ela fica na barra lateral enquanto o Git a listar.
app-worktree-forget = Remover da barra lateral
app-session-starting = Iniciando a sessão. Ela vai aparecer em instantes.
app-session-not-gasho = Esta sessão não é exibida porque não foi iniciada pelo Gasho.
app-session-missing = Não foi possível encontrar esta sessão. Ela foi encerrada, ou o gasho-daemon deste servidor de trabalho não está conectado.
app-session-missing-on = Não foi possível encontrar esta sessão. Ela foi encerrada, ou o gasho-daemon em { $server } não está conectado.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Buscar worktrees, sessões e ações
app-palette-none = Nada corresponde a “{ $query }”
app-palette-move = Navegar
app-palette-run = Executar
app-palette-toggle = Abrir ou fechar
app-palette-actions = Ações
app-palette-pages = Páginas
app-palette-worktrees = Worktrees
app-palette-sessions = Sessões
app-palette-open-sidebar = Abrir a barra lateral
app-palette-fold-sidebar = Recolher a barra lateral
app-palette-next = Ir para a próxima worktree
app-palette-no-next = Esta é a última worktree da barra lateral.
app-palette-previous = Ir para a worktree anterior
app-palette-no-previous = Esta é a primeira worktree da barra lateral.
app-palette-next-session = Ir para a próxima sessão
app-palette-no-next-session = Esta é a última sessão da barra lateral.
app-palette-previous-session = Ir para a sessão anterior
app-palette-no-previous-session = Esta é a primeira sessão da barra lateral.
app-palette-delete-session = Excluir a sessão aberta…
app-palette-no-session = Disponível quando há uma sessão aberta.
app-palette-new-session = Nova sessão…
app-palette-repos = Adicionar ou remover repositórios…
app-palette-clone = Clonar um repositório…
app-palette-settings = Configurações
app-palette-accounts = Contas
app-palette-branch = Branch { $branch }
app-palette-folder = Pasta { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = Nome do novo grupo
app-heading-name = Nome do grupo
app-filter-conversations = Filtrar por prompt ou primeira linha
app-search-settings = Buscar configurações
app-login-code = Código
app-api-name = Exemplo: Servidor de inferência da empresa
app-reaction-name = Exemplo: epic-review
app-folder-name = Exemplo: my-workspace
app-clone-repo = owner/name ou uma URL do GitHub
app-clone-folder = Se vazio, o nome do repositório
app-other-answer = Outra (responda com suas próprias palavras)
app-plan-feedback = Diga o que mudar, e o Claude vai refazer o plano
app-screen-feedback = Diga ao { $agent } o motivo ou o que fazer em vez disso (opcional)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Para usá-lo, configure um modelo e uma chave de API na pasta ~/.qwen/ de { $server }.
app-agent-needs-login = Para usá-lo, execute { $command } em { $server }.
app-agent-not-checked = Não é possível verificar o { $agent } em { $server }.
app-launch-tip = { $action }: { $agent } (clique com o botão direito ou mantenha pressionado para escolher um agente)
app-folder-missing = Informe uma pasta.
app-launched = Sessão iniciada
app-launched-warning = Sessão iniciada ({ $warning })
app-not-launched = Não foi possível iniciar.
app-not-launched-in = Nova sessão em “{ $worktree }”: { $why }
app-unknown-reason = motivo desconhecido
app-register-folder-in-panel = Você pode adicionar esta pasta em “Adicionar repositório”, na barra lateral.
app-register-folder-in-menu = Você pode adicionar esta pasta em “Adicionar/remover repositórios…”, no menu de filtros.

## The open session (src/ui/mod.rs)

app-send-failed = Não foi possível enviar
app-not-sent = Não foi possível enviar.
app-task-not-stopped = Não foi possível parar.
app-not-answered = Não foi possível enviar a resposta.
app-cancel-failed = Não foi possível cancelar.
app-background-not-kept = Não foi possível salvar se a lista de segundo plano fica aberta. { $error }
app-skills-outdated = O gasho-daemon deste servidor de trabalho é antigo demais para sugerir skills. Atualize o gasho-daemon.
app-skills-failed = Não foi possível carregar as skills: { $error }
app-skills-not-loaded = motivo desconhecido
app-skills-loading = Carregando skills…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = Não é possível anexar arquivos nesta sessão.
app-attach-remove = Não é possível anexar arquivos nesta sessão. Remova os anexos.
app-attach-pick = Escolha os arquivos para anexar
app-attach-pick-failed = Não foi possível abrir o seletor de arquivos: { $error }
app-save-where-failed = Não foi possível abrir a janela para salvar: { $error }
app-file-saved = Arquivo salvo: { $path }
app-file-not-saved = Não foi possível salvar: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Não foi possível carregar as conversas anteriores.
app-history-not-reopened = Não foi possível reabrir a conversa.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Não foi possível sair da conta: { $error }
app-worktree-not-moved = Não foi possível mover { $worktrees } ({ $reason }).
app-worktree-not-moved-first = “{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, “{ $worktree }”
app-sidebar-not-kept = Não foi possível salvar o estado da barra lateral. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Disponível
app-agent-logged-out = Sem login
app-agent-unknown = Não foi possível verificar
app-agy-missing = O agy não foi encontrado (coloque-o no PATH ou aponte GASHO_AGY_BIN para ele)
app-agy-hub-outdated = Para usá-lo, atualize o servidor Gasho para { $version } ou posterior

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Aberto
app-ref-draft = Rascunho
app-ref-done = Concluída
app-ref-not-planned = Não planejada
app-ref-merged = Mesclado
app-ref-closed = Fechado
app-ref-issue-opened = abriu esta issue em { $date }
app-ref-pr-opened = abriu este PR em { $date }
app-ref-pr-merged = · fechado em { $date }
app-ref-files = { $count ->
    [one] { $count } arquivo
   *[other] { $count } arquivos
}
app-ref-no-changes = Sem alterações
app-ref-sub-issues = Sub-issues { $done }/{ $total }
app-ref-no-sub-issues = Sem sub-issues
app-ref-comments = { $count ->
    [one] { $count } comentário
   *[other] { $count } comentários
}
app-ref-closed-on = Fechada em { $date }
app-ref-missing = Não foi possível encontrar #{ $number }
app-ref-failed = Não foi possível carregar do GitHub
app-ref-gh-logged-out = O gh está sem login nesta máquina. Execute gh auth login em um terminal para ver os detalhes.
app-ref-rate-limit = O limite da API foi atingido. Tente de novo daqui a pouco.
app-ref-gh-missing = O gh não está instalado nesta máquina.

## Small parts

app-resize-tip = Arraste para redimensionar (clique duas vezes para restaurar)
app-undo = Desfazer
app-badge = { $count ->
    [one] { $count } sessão aguardando você
   *[other] { $count } sessões aguardando você
}
app-desktop-comment = O app nativo do { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Não é possível determinar o local do arquivo de configurações (defina { $variable })
app-config-failed = Não é possível ler nem gravar o arquivo de configurações: { $error }
app-settings-not-kept = Não foi possível salvar as configurações. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Este dispositivo não está registrado.
app-hub-shuts-out = O servidor Gasho não permite conexões da rede deste dispositivo. Verifique as configurações do servidor (GASHO_ALLOW_NETS) ou use uma URL https://.
app-hub-too-old = Este gasho-hub é antigo demais. O protocolo dele é { $protocol }, e este app funciona com { $from }–{ $to }.
app-hub-too-new = Este app GPUI é antigo demais. O protocolo do gasho-hub é { $protocol }, e este app funciona com { $from }–{ $to }.
app-hub-url = A URL precisa começar com http:// ou https://: { $url }
app-hub-not-there = { $url } não responde como um servidor Gasho ({ $why }). { $then }
app-hub-not-where-told = { $hub }, indicado por { $url }, não responde como um servidor Gasho ({ $why })
app-hub-unreachable = Não é possível conectar ao servidor Gasho.
app-hub-status = { $path } retornou { $status }
app-hub-status-alone = O servidor Gasho retornou { $status }
app-hub-status-why = O servidor Gasho retornou { $status }: { $why }
app-hub-odd-answer = A resposta de { $path } não tem o formato de um servidor Gasho
app-hub-not-ok = { $path } retornou ok: false
app-hub-not-json = A resposta de { $path } não é um JSON com { "{" }"hub"{ "}" }
app-hub-not-url = O hub em { $path } não é uma URL: { $value }
app-hub-redirect-not-followed = Este app não muda automaticamente para o endereço ao qual { $path } redireciona. Se você moveu o servidor, registre este dispositivo de novo com a nova URL.
app-hub-not-followed = Este app não muda automaticamente para { $hub }, indicado por { $path }. Se você moveu o servidor, registre este dispositivo de novo com a nova URL.
app-hub-no-cookie = A resposta do servidor Gasho não tem o cookie gasho_device
app-hub-refused-too-often = Muitas tentativas. Aguarde alguns minutos e digite o código de novo.
app-hub-refused-code = O código está incorreto, já foi usado ou expirou.
app-hub-refused = Erro ({ $status }): { $why }
app-hub-answer-unread = Não é possível ler a resposta: { $error }
app-hub-file-unread = Não foi possível ler o arquivo ({ $status })
app-hub-file-unread-why = Não foi possível ler o arquivo ({ $status }): { $why }
app-hub-file-cut = Não foi possível ler o arquivo inteiro: { $error }
app-hub-file-cut-or-changed = A conexão caiu no meio do caminho ou o arquivo mudou durante a leitura
app-hub-file-size-unknown = Não foi possível descobrir o tamanho do arquivo
app-hub-file-refused = O servidor de trabalho não conseguiu ler este arquivo (403)
app-hub-file-gone = O arquivo não existe (foi excluído ou movido)
app-hub-file-offline = Não foi possível ler o arquivo porque o servidor de trabalho está offline (503)
app-hub-file-no-answer = O servidor de trabalho não respondeu (504)
app-hub-file-too-large = O arquivo é grande demais (limite: { $limit } MiB)
app-hub-image-failed = Não foi possível ler a imagem: { $error }
app-hub-image-unread = Não foi possível ler a imagem ({ $status })
app-hub-download-failed = Não foi possível baixar o arquivo ({ $status })
app-hub-download-failed-why = Não foi possível baixar o arquivo ({ $status }): { $why }
app-hub-save-cut = Não foi possível salvar o arquivo inteiro: { $error }
app-hub-save-not-placed = Não foi possível colocar o arquivo no local escolhido: { $error }
app-hub-no-temporary = Não foi possível criar um arquivo temporário
app-hub-no-temporary-why = Não foi possível criar um arquivo temporário: { $error }
app-hub-no-connection = Não é possível conectar ao gasho-hub: { $error }
app-hub-component-refused = Não foi possível baixar o componente ({ $status })
app-hub-component-refused-why = Não foi possível baixar o componente ({ $status }): { $why }
app-hub-component-failed = Não foi possível baixar o componente: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = Há outra atualização em andamento. Aguarde até que ela termine.
app-update-unreachable = Não é possível conectar ao site de download: { $error }
app-update-status = O site de download retornou { $status }
app-update-answer-unread = Não é possível ler a resposta do site de download: { $error }
app-update-cut = O download foi interrompido: { $error }
app-update-no-folder = Não é possível criar uma pasta para a atualização: { $error }
app-update-no-lock = Não é possível obter o lock da atualização: { $error }
app-update-not-written = Não é possível salvar o que foi baixado: { $error }
app-update-wrong-size = { $file } tem { $came } B, mas o site de download indica { $told } B
app-update-wrong-sha256 = O SHA-256 de { $file } não corresponde ao indicado pelo site de download
app-update-not-unpacked = Não é possível descompactar { $file }: { $error }
app-update-bad-path = O arquivo compactado contém um link ou um caminho que leva para fora dele: { $path }
app-update-without-app = { $file } não contém este app
app-update-no-program = O arquivo compactado não contém um programa que possa ser executado
app-update-not-run = Não é possível executar a nova versão: { $error }
app-update-run-failed = Não é possível executar a nova versão ({ $status })
app-update-says-nothing = A nova versão não informa qual app ela é
app-update-says-unread = Não é possível ler a resposta da nova versão
app-update-other-app = O arquivo compactado contém { $found }, e não { $told }
app-update-not-started = Não é possível iniciar o processo de atualização: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Não é possível conectar a { $url }: { $error }
app-ws-cookie = Não é possível colocar o token salvo em um cookie
app-ws-no-wait = Não é possível preparar a espera pelo WebSocket: { $error }
app-ws-no-thread = Não é possível iniciar a thread do WebSocket: { $error }
app-ws-handshake = O handshake excedeu o tempo limite
app-ws-ping = O gasho-hub não responde aos pings
app-ws-closed = O gasho-hub fechou a conexão
app-ws-closed-code = O gasho-hub fechou a conexão ({ $code })
app-ws-closed-why = O gasho-hub fechou a conexão ({ $code }: { $reason })
app-ws-cut = A conexão com o gasho-hub caiu
app-ws-kind = Não é possível aguardar neste tipo de conexão
app-ws-address = Não foi possível encontrar um endereço para { $host }
app-ws-full = Não foi possível enviar porque o gasho-hub não está aceitando mensagens
app-ws-too-large = Não foi possível enviar a mensagem porque ela é grande demais

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = A página não tem gashoHost
app-page-version = As versões do gashoHost não coincidem (página: { $page }, este app: { $app })
app-page-stopped = O app parou: { $error }
app-page-no-reason = A página não informou o motivo
app-page-no-answer = A página não respondeu
app-direct-registers-both = O gasho-daemon desta máquina também é registrado, e os grupos e as configurações são mantidos.
app-direct-back = Usar sem registrar
app-direct-moved = O gasho-daemon desta máquina foi registrado em um servidor Gasho. Registre também este dispositivo para continuar de onde parou.
app-direct-not-registered = Não foi possível registrar o gasho-daemon desta máquina: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = O app Android não forneceu um host
