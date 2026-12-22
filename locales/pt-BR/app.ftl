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
app-notification-open = Abrir

## Before the connection (src/ui/auth.rs)

app-connecting = Conectando ao gasho-hub…
app-connect-failed = Não é possível conectar ao gasho-hub
app-connect-failed-note = Confira a URL do servidor e conecte de novo.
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

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Início
app-worktree-not-listed = Esta worktree não está na barra lateral.
app-worktree-empty = Esta worktree não tem sessões. Inicie uma com o + à direita das abas ou reabra uma conversa anterior pelo histórico à esquerda.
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

app-new-name = Novo nome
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
app-no-server-launches = Nenhum servidor de trabalho consegue iniciar uma sessão.
app-folder-missing = Informe uma pasta.
app-launched = Sessão iniciada
app-launched-warning = Sessão iniciada ({ $warning })
app-launch-failed = Não foi possível iniciar
app-launch-failed-why = Não foi possível iniciar: { $error }
app-not-launched = Não foi possível iniciar.
app-not-launched-in = Nova sessão em “{ $worktree }”: { $why }
app-unknown-reason = motivo desconhecido
app-register-folder-in-panel = Você pode adicionar esta pasta em “Adicionar repositório”, na barra lateral.
app-register-folder-in-menu = Você pode adicionar esta pasta em “Adicionar/remover repositórios…”, no menu de filtros.

## The open session (src/ui/mod.rs)

app-result-lost = A conexão caiu antes de o resultado chegar. Se o envio não tiver sido feito, envie de novo.
app-refused = O gasho-hub não aceitou: { $error }
app-send-failed = Não foi possível enviar
app-send-failed-why = Não foi possível enviar: { $error }
app-not-sent = Não foi possível enviar.
app-sent-unknown = A conexão com o servidor Gasho caiu, então talvez seu prompt não tenha sido enviado. Um prompt que chega enquanto o Claude está trabalhando aparece na conversa quando o trabalho termina. Se ele não aparecer, devolva-o à caixa de mensagem e envie de novo.
app-sent-unknown-unread = A conexão com o servidor Gasho caiu, então talvez seu prompt não tenha sido enviado. Um prompt que chega enquanto o Claude está trabalhando aparece na conversa quando o trabalho termina. Role para cima para carregar o que foi dito enquanto você estava sem conexão. Se ele também não estiver lá, devolva-o à caixa de mensagem e envie de novo.
app-hub-connection-lost = A conexão com o gasho-hub caiu.
app-resume-unknown = A conexão caiu, então talvez a sessão não tenha sido retomada.
app-stopped = Interrompido
app-stop-failed = Não foi possível interromper
app-task-not-stopped = Não foi possível parar.
app-task-stop-failed = Não foi possível parar
app-not-answered = Não foi possível enviar a resposta.
app-cancel-failed = Não foi possível cancelar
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
app-history-read-failed = Não foi possível carregar o histórico. { $error }
app-history-resume-failed = Não foi possível retomar a conversa. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Não foi possível sair da conta: { $error }
app-not-marked-read = Não foi possível marcar como lida: { $error }
app-worktree-not-moved = Não foi possível mover “{ $worktree }” ({ $reason }).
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

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = O registro deste dispositivo não é mais válido. Registre-o de novo.
app-hub-too-old = Este gasho-hub é antigo demais. O protocolo dele é { $protocol }, e este app funciona com { $from }–{ $to }.
app-hub-too-new = Este app GPUI é antigo demais. O protocolo do gasho-hub é { $protocol }, e este app funciona com { $from }–{ $to }.
app-hub-url = A URL precisa começar com http:// ou https://: { $url }
app-hub-not-there = { $url } não responde como um gasho-hub ({ $why }). { $then }
app-hub-not-where-told = { $hub }, indicado por { $url }, não responde como um gasho-hub ({ $why })
app-hub-no-answer = Não é possível conectar: { $error }
app-hub-unreachable = Não é possível conectar ao gasho-hub: { $error }
app-hub-status = { $what } retornou { $status }
app-hub-status-why = O gasho-hub retornou { $status }: { $why }
app-hub-odd-answer = A resposta de { $path } não tem o formato do gasho-hub
app-hub-not-ok = { $path } retornou ok: false
app-hub-path-unread = Não é possível ler { $path }: { $error }
app-hub-not-json = A resposta de { $path } não é um JSON com { "{" }"hub"{ "}" }
app-hub-not-url = O hub em { $path } não é uma URL: { $value }
app-hub-no-cookie = A resposta do gasho-hub não tem o cookie gasho_device
app-hub-answer-unread = Não é possível ler a resposta: { $error }
app-hub-file-unread = Não foi possível ler o arquivo ({ $status })
app-hub-file-unread-why = Não foi possível ler o arquivo ({ $status }): { $why }
app-hub-file-cut = Não foi possível ler o arquivo inteiro: { $error }
app-hub-file-too-large = O arquivo é grande demais (limite: { $limit } MiB)
app-hub-image-failed = Não foi possível ler a imagem: { $error }
app-hub-image-unread = Não foi possível ler a imagem ({ $status })
app-hub-download-failed = Não foi possível baixar o arquivo ({ $status })
app-hub-download-failed-why = Não foi possível baixar o arquivo ({ $status }): { $why }
app-hub-save-cut = Não foi possível salvar o arquivo inteiro: { $error }
app-hub-save-not-placed = Não foi possível colocar o arquivo no local escolhido: { $error }
app-hub-no-temporary = Não foi possível criar um arquivo temporário
app-hub-no-temporary-why = Não foi possível criar um arquivo temporário: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = Não é possível conectar a { $url }: { $error }
app-ws-cookie = Não é possível colocar o token salvo em um cookie
app-ws-no-wait = Não é possível preparar a espera pelo WebSocket: { $error }
app-ws-no-thread = Não é possível iniciar a thread do WebSocket: { $error }
app-ws-over = A conexão com o gasho-hub está fechada
app-ws-handshake = O handshake excedeu o tempo limite
app-ws-ping = O gasho-hub não responde aos pings
app-ws-closed = O gasho-hub fechou a conexão
app-ws-closed-code = O gasho-hub fechou a conexão ({ $code })
app-ws-closed-why = O gasho-hub fechou a conexão ({ $code }: { $reason })
app-ws-kind = Não é possível aguardar neste tipo de conexão
app-ws-address = Não foi possível encontrar um endereço para { $host }
