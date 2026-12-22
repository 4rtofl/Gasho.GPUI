# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } concluiu a resposta
app-notification-error = { $session } parou com um erro
app-notification-question = { $session } tem uma pergunta para si
app-notification-plan = { $session } está à espera de que aprove o plano
app-notification-permission = { $session } está à espera da sua permissão
app-notification-idle = { $session } aguarda um novo prompt
app-notification-open = Abrir

## Before the connection (src/ui/auth.rs)

app-connecting = A ligar ao gasho-hub…
app-connect-failed = Não é possível ligar ao gasho-hub
app-connect-failed-note = Verifique o URL do servidor e volte a ligar.
app-server-url = URL do servidor
app-reconnect = Voltar a ligar
app-register-again = Registar novamente
app-register-title = Registar este dispositivo
app-register-note = Para usar o Gasho, registe este dispositivo com um código de registo.
app-registration-code = Código de registo
app-device-name = Nome deste dispositivo
app-code-how = Obtenha um código de registo de uma destas formas. Cada código só pode ser usado uma vez, no prazo de 10 minutos.
app-code-by-command = Executar { $command } no servidor Gasho
app-code-by-device = Num dispositivo registado, abrir o ecrã Dispositivos do Gasho
app-connects-to = Servidor: { $url }
app-change-server = Alterar

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = O servidor Gasho (gasho-hub) é mais antigo do que esta app, por isso algumas funções não vão funcionar bem. Atualize o servidor Gasho no ecrã Dispositivos.
app-outdated = A app GPUI (gasho-gpui) é mais antiga do que o servidor Gasho, por isso algumas funções não vão funcionar bem. Atualize a app GPUI.
app-open-devices = Abrir Dispositivos
app-open-releases = Abrir as versões da app GPUI

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Início
app-worktree-not-listed = Esta worktree não está na barra lateral.
app-worktree-empty = Esta worktree não tem sessões. Inicie uma nova com o + à direita dos separadores ou reabra uma conversa anterior no histórico, à esquerda.
app-worktree-of-registered = Esta é uma worktree de um repositório que adicionou, por isso fica na barra lateral enquanto o Git a listar.
app-worktree-of-registered-named = Esta é uma worktree de um repositório que adicionou ({ $repo }), por isso fica na barra lateral enquanto o Git a listar.
app-worktree-forget = Remover da barra lateral
app-session-starting = A iniciar a nova sessão. Vai aparecer dentro de momentos.
app-session-not-gasho = Esta sessão não é mostrada porque não foi iniciada a partir do Gasho.
app-session-missing = Não foi possível encontrar esta sessão. Terminou, ou o gasho-daemon deste servidor de trabalho não está ligado.
app-session-missing-on = Não foi possível encontrar esta sessão. Terminou, ou o gasho-daemon em { $server } não está ligado.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Procurar worktrees, sessões e ações
app-palette-none = Nada corresponde a “{ $query }”
app-palette-move = Mover
app-palette-run = Executar
app-palette-toggle = Abrir ou fechar
app-palette-actions = Ações
app-palette-pages = Páginas
app-palette-worktrees = Worktrees
app-palette-sessions = Sessões
app-palette-open-sidebar = Abrir a barra lateral
app-palette-fold-sidebar = Recolher a barra lateral
app-palette-next = Ir para a worktree seguinte
app-palette-no-next = Esta é a última worktree da barra lateral.
app-palette-previous = Ir para a worktree anterior
app-palette-no-previous = Esta é a primeira worktree da barra lateral.
app-palette-delete-session = Eliminar a sessão aberta…
app-palette-no-session = Disponível quando há uma sessão aberta.
app-palette-new-session = Nova sessão…
app-palette-repos = Gerir repositórios…
app-palette-clone = Clonar um repositório…
app-palette-settings = Definições
app-palette-accounts = Contas
app-palette-branch = Ramo { $branch }
app-palette-folder = Pasta { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-name = Novo nome
app-new-heading-name = Nome da nova secção
app-heading-name = Nome da secção
app-filter-conversations = Filtrar por prompt ou primeira linha
app-search-settings = Procurar definições
app-login-code = Código
app-api-name = Exemplo: Servidor de inferência da empresa
app-reaction-name = Exemplo: epic-review
app-folder-name = Exemplo: my-workspace
app-clone-repo = owner/name ou um URL do GitHub
app-clone-folder = Se vazio, o nome do repositório
app-other-answer = Outra resposta (por palavras suas)
app-plan-feedback = Diga o que quer mudar e o Claude refaz o plano
app-screen-feedback = Diga ao { $agent } porquê, ou o que fazer em alternativa (opcional)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Para o usar, defina um modelo e uma chave de API em ~/.qwen/, em { $server }.
app-agent-needs-login = Para o usar, execute { $command } em { $server }.
app-agent-not-checked = Não é possível verificar o { $agent } em { $server }.
app-launch-tip = { $action }: { $agent } (para escolher um agente, clique com o botão direito ou mantenha premido)
app-no-server-launches = Nenhum servidor de trabalho consegue iniciar novas sessões.
app-folder-missing = Introduza uma pasta.
app-launched = Nova sessão iniciada
app-launched-warning = Nova sessão iniciada ({ $warning })
app-launch-failed = Não foi possível iniciar a nova sessão
app-launch-failed-why = Não foi possível iniciar a nova sessão: { $error }
app-not-launched = Não foi possível iniciar a nova sessão.
app-not-launched-in = Nova sessão em “{ $worktree }”: { $why }
app-unknown-reason = motivo desconhecido
app-register-folder-in-panel = Pode adicionar esta pasta em “Adicionar repositório”, na barra lateral.
app-register-folder-in-menu = Pode adicionar esta pasta em “Gerir repositórios…”, no menu de filtros.

## The open session (src/ui/mod.rs)

app-result-lost = A ligação foi perdida antes de chegar o resultado. Se o envio não tiver chegado, envie novamente.
app-refused = O gasho-hub não aceitou: { $error }
app-send-failed = Não foi possível enviar
app-send-failed-why = Não foi possível enviar: { $error }
app-not-sent = Não foi possível enviar.
app-sent-unknown = A ligação ao servidor Gasho foi perdida, por isso o prompt pode não ter sido enviado. Um prompt que chega enquanto o Claude está a trabalhar só aparece na conversa quando o trabalho termina. Se não aparecer, volte a colocá-lo na caixa de mensagem e envie-o novamente.
app-sent-unknown-unread = A ligação ao servidor Gasho foi perdida, por isso o prompt pode não ter sido enviado. Um prompt que chega enquanto o Claude está a trabalhar só aparece na conversa quando o trabalho termina. Desloque-se para cima para carregar o que foi dito enquanto não havia ligação. Se também não estiver aí, volte a colocá-lo na caixa de mensagem e envie-o novamente.
app-hub-connection-lost = A ligação ao gasho-hub foi perdida.
app-resume-unknown = A ligação foi perdida, por isso a sessão pode não ter sido retomada.
app-stopped = Interrompido
app-stop-failed = Não foi possível interromper
app-task-not-stopped = Não foi possível parar.
app-task-stop-failed = Não foi possível parar
app-not-answered = Não foi possível enviar a resposta.
app-cancel-failed = Não foi possível cancelar
app-background-not-kept = Não foi possível guardar o estado (aberta ou fechada) da lista de tarefas em segundo plano. { $error }
app-skills-outdated = O gasho-daemon deste servidor de trabalho é demasiado antigo para sugerir skills. Atualize o gasho-daemon.
app-skills-failed = Não foi possível carregar as skills: { $error }
app-skills-not-loaded = motivo desconhecido
app-skills-loading = A carregar as skills…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = Não é possível anexar ficheiros nesta sessão.
app-attach-remove = Não é possível anexar ficheiros nesta sessão. Remova os anexos.
app-attach-pick = Escolher ficheiros para anexar
app-attach-pick-failed = Não foi possível abrir o seletor de ficheiros: { $error }
app-save-where-failed = Não foi possível abrir a janela para guardar: { $error }
app-file-saved = Guardado: { $path }
app-file-not-saved = Não foi possível guardar: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Não foi possível carregar as conversas anteriores.
app-history-not-reopened = Não foi possível reabrir a conversa.
app-history-read-failed = Não foi possível carregar o histórico. { $error }
app-history-resume-failed = Não foi possível retomar. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Não foi possível fazer logout: { $error }
app-not-marked-read = Não foi possível marcar como lida: { $error }
app-worktree-not-moved = Não foi possível mover “{ $worktree }” ({ $reason }).
app-sidebar-not-kept = Não foi possível guardar o estado da barra lateral. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Disponível
app-agent-logged-out = Sem login
app-agent-unknown = Não foi possível verificar
app-agy-missing = Não foi possível encontrar o agy (coloque-o no PATH ou indique-o em GASHO_AGY_BIN)
app-agy-hub-outdated = Para o usar, atualize o servidor Gasho para a versão { $version } ou posterior

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Aberto
app-ref-draft = Rascunho
app-ref-done = Concluída
app-ref-not-planned = Não planeada
app-ref-merged = Integrado
app-ref-closed = Fechado
app-ref-issue-opened = abriu esta issue a { $date }
app-ref-pr-opened = abriu este PR a { $date }
app-ref-pr-merged = · fechado a { $date }
app-ref-files = { $count ->
    [one] { $count } ficheiro
   *[other] { $count } ficheiros
}
app-ref-no-changes = Sem alterações
app-ref-sub-issues = Sub-issues { $done }/{ $total }
app-ref-no-sub-issues = Sem sub-issues
app-ref-comments = { $count ->
    [one] { $count } comentário
   *[other] { $count } comentários
}
app-ref-closed-on = Fechada a { $date }
app-ref-missing = Não foi possível encontrar #{ $number }
app-ref-failed = Não foi possível carregar do GitHub
app-ref-gh-logged-out = O gh não tem o login feito nesta máquina. Execute gh auth login num terminal para ver este conteúdo.
app-ref-rate-limit = O limite da API foi atingido. Tente novamente daqui a pouco.
app-ref-gh-missing = O gh não está instalado nesta máquina.

## Small parts

app-resize-tip = Arrastar para redimensionar (duplo clique para repor)
app-undo = Desfazer
app-badge = { $count ->
    [one] { $count } sessão à sua espera
   *[other] { $count } sessões à sua espera
}
app-desktop-comment = A app nativa do { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Não é possível determinar onde fica o ficheiro de definições (defina { $variable })
app-config-failed = Não é possível ler nem escrever o ficheiro de definições: { $error }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = O registo deste dispositivo já não é válido. Registe-o novamente.
app-hub-too-old = Este gasho-hub é demasiado antigo. O protocolo dele é { $protocol }, e esta app funciona com { $from }–{ $to }.
app-hub-too-new = Esta app GPUI é demasiado antiga. O protocolo do gasho-hub é { $protocol }, e esta app funciona com { $from }–{ $to }.
app-hub-url = O URL tem de começar por http:// ou https://: { $url }
app-hub-not-there = { $url } não responde como gasho-hub ({ $why }). { $then }
app-hub-not-where-told = { $hub }, indicado por { $url }, não responde como gasho-hub ({ $why })
app-hub-no-answer = Não é possível ligar: { $error }
app-hub-unreachable = Não é possível ligar ao gasho-hub: { $error }
app-hub-status = { $what } devolveu { $status }
app-hub-status-why = O gasho-hub devolveu { $status }: { $why }
app-hub-odd-answer = A resposta de { $path } não tem o formato do gasho-hub
app-hub-not-ok = { $path } devolveu ok: false
app-hub-path-unread = Não é possível ler { $path }: { $error }
app-hub-not-json = A resposta de { $path } não é JSON com { "{" }"hub"{ "}" }
app-hub-not-url = O hub em { $path } não é um URL: { $value }
app-hub-no-cookie = A resposta do gasho-hub não tem o cookie gasho_device
app-hub-answer-unread = Não é possível ler a resposta: { $error }
app-hub-file-unread = Não foi possível ler o ficheiro ({ $status })
app-hub-file-unread-why = Não foi possível ler o ficheiro ({ $status }): { $why }
app-hub-file-cut = Não foi possível ler o ficheiro completo: { $error }
app-hub-file-too-large = O ficheiro é demasiado grande (limite: { $limit } MiB)
app-hub-image-failed = Não foi possível ler a imagem: { $error }
app-hub-image-unread = Não foi possível ler a imagem ({ $status })
app-hub-download-failed = Não foi possível descarregar o ficheiro ({ $status })
app-hub-download-failed-why = Não foi possível descarregar o ficheiro ({ $status }): { $why }
app-hub-save-cut = Não foi possível guardar o ficheiro completo: { $error }
app-hub-save-not-placed = Não foi possível colocar o ficheiro no destino: { $error }
app-hub-no-temporary = Não foi possível criar um ficheiro temporário
app-hub-no-temporary-why = Não foi possível criar um ficheiro temporário: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = Não é possível ligar a { $url }: { $error }
app-ws-cookie = Não é possível colocar o token guardado num cookie
app-ws-no-wait = Não é possível preparar a espera pelo WebSocket: { $error }
app-ws-no-thread = Não é possível iniciar a thread do WebSocket: { $error }
app-ws-over = A ligação ao gasho-hub está fechada
app-ws-handshake = O tempo limite do handshake esgotou-se
app-ws-ping = O gasho-hub não responde aos pings
app-ws-closed = O gasho-hub fechou a ligação
app-ws-closed-code = O gasho-hub fechou a ligação ({ $code })
app-ws-closed-why = O gasho-hub fechou a ligação ({ $code }: { $reason })
app-ws-kind = Não é possível esperar por este tipo de ligação
app-ws-address = Não foi possível encontrar um endereço para { $host }
