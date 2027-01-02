# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Definições
settings-none-found = Nenhuma definição correspondente.
settings-agents-heading = Predefinições das novas sessões
settings-agents = Agentes

## 一般

settings-general = Geral
settings-general-value-on = Enviar com Ctrl+Enter: sim
settings-general-value-off = Enviar com Ctrl+Enter: não
settings-general-words = enviar com Ctrl+Enter nova linha mudar de linha Return

settings-ctrl-enter-send = Enviar com Ctrl+Enter
settings-ctrl-enter-send-description = Quando está ativado, Enter muda de linha na caixa de mensagem e Ctrl+Enter (⌘+Enter no macOS) envia. Quando está desativado, Enter envia e Shift+Enter muda de linha. Esta definição aplica-se apenas a este dispositivo.
settings-ctrl-enter-send-not-saved = Não foi possível guardar o modo de envio das mensagens. { $error }

## 表示

settings-display = Visualização
settings-display-value = Texto das conversas: { $size }px
settings-display-words = tamanho do texto das conversas letra tipo de letra exemplo repor predefinição

settings-theme = Tema
settings-theme-description = As cores de todo o ecrã. Até escolher um tema, as cores são as do plugin de tema que estiver ativado. Esta definição aplica-se apenas a este dispositivo.
settings-theme-gasho = Gasho (predefinição)
settings-theme-light = Claro
settings-theme-not-saved = Não foi possível guardar o tema. { $error }
settings-theme-plugin-note = Pode escolher um tema em “Visualização”, nas Definições.
settings-theme-words = tema esquema de cores cores

settings-island-header = Mostrar o cabeçalho como Dynamic Island
settings-island-header-description = O cabeçalho do ecrã da sessão flutua sobre a conversa como uma Dynamic Island. Normalmente está recolhido e abre quando passa o ponteiro sobre ele. Esta definição aplica-se apenas a este dispositivo.
settings-island-header-not-saved = Não foi possível guardar a definição do cabeçalho. { $error }

settings-text-size = Tamanho do texto das conversas
settings-text-size-description = O texto da conversa no ecrã da sessão. O da caixa de mensagem não muda. Esta definição aplica-se apenas a este dispositivo.
settings-text-size-description-plugins = O texto da conversa no ecrã da sessão e o texto que lê nos ecrãs de plugins. A caixa de mensagem e os botões não mudam. Esta definição aplica-se apenas a este dispositivo.
settings-text-size-standard = { " " }(predefinição)
settings-text-size-reset = Repor predefinição
settings-text-size-smaller = Mais pequeno
settings-text-size-larger = Maior
settings-text-size-sample = Exemplo
settings-text-size-not-saved = Não foi possível guardar o tamanho do texto. { $error }

settings-sample-request = Às vezes não dá para clicar no botão de login. Descobre porquê e corrige
settings-sample-cause = A causa era a condição que desativa o botão. Um endereço de e-mail com **espaços** antes ou depois era considerado inválido.
settings-sample-trimmed = Os espaços antes e depois do endereço são agora removidos antes da verificação
settings-sample-tested = Foi adicionado um teste de `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Sobre “{ $title }”

## 通知

settings-notifications = Notificações
settings-notifications-on = { $count ->
    [one] Ativadas · { $count } tipo
   *[other] Ativadas · { $count } tipos
}
settings-notifications-off = Desativadas
settings-notifications-words = sino notificações no ambiente de trabalho notificar neste dispositivo notificações no Início concluído à sua espera pronto para novo prompt erro

settings-notify = Notificar neste dispositivo
settings-notify-description = Enquanto o Gasho está em execução, as notificações do sistema mostram apenas o nome da sessão e o tipo de notificação, nunca o conteúdo da conversa. Este dispositivo não é notificado enquanto o Gasho está em primeiro plano. Esta definição aplica-se apenas a este dispositivo.
settings-notify-choose = Ative para escolher sobre o que quer ser notificado.
settings-notify-not-saved = Não foi possível guardar as definições de notificação. { $error }
settings-notify-not-shown = Não foi possível mostrar uma notificação neste dispositivo: { $why }

settings-home-notify = Notificações no Início
settings-home-notify-description = Os tipos mostrados na lista do Início, no número ao lado de “Início” e nos sinos da barra lateral e dos separadores. As notificações dos tipos que desativar continuam a ser guardadas. “Notificar neste dispositivo” decide quais chegam a este dispositivo. Igual em todos os dispositivos.

settings-notify-done = Concluído
settings-notify-done-note = Quando o agente termina a resposta
settings-notify-permission = À sua espera
settings-notify-permission-note = Quando um pedido de permissão, uma pergunta ou um plano precisa da sua resposta
settings-notify-idle = Pronto para novo prompt
settings-notify-idle-note = Quando não escreve nada durante algum tempo depois de uma resposta
settings-notify-error = Erro
settings-notify-error-note = Quando um erro faz parar uma sessão

## The agents' defaults

settings-agent-default = Predefinição do { $agent }
settings-no-effort = Sem Effort
settings-claude-words = agente predefinido modelo predefinido Effort predefinido Opus Fable Sonnet Haiku
settings-agent-words = agente predefinido modelo Effort
settings-qwen-words = agente predefinido modelo Effort sem raciocínio
settings-defaults-words = agente predefinido modelo Effort preços

settings-default-agent = Usar como agente predefinido
settings-default-agent-claude = “+” inicia o Claude Code. Desativa-se quando predefinir outro agente. Igual em todos os dispositivos.
settings-default-agent-other = “+” inicia o { $agent }, ou o Claude Code num servidor de trabalho que não possa usar o { $agent }. Desative para voltar ao Claude Code. Igual em todos os dispositivos.
settings-defaults-agent = Agente predefinido
settings-defaults-agent-description = O agente que “+” inicia. Um servidor de trabalho que não possa usar o agente escolhido inicia o Claude Code. Igual em todos os dispositivos.
settings-defaults-claude-description = O modelo e o Effort das novas sessões do Claude Code, quer sejam iniciadas no ecrã, por um plugin ou com gasho-daemon session launch. Se o modelo não tiver o Effort, a sessão começa com o mais próximo que o modelo tenha. Depois de a sessão começar, pode mudar ambos na caixa de mensagem. Não se aplica quando reabre uma sessão ou cria um fork. Igual em todos os dispositivos.
settings-defaults-pick-model = Escolher um modelo
settings-defaults-models = Modelos do { $agent }
settings-defaults-price = Entrada ${ $input } · Saída ${ $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = O modelo das novas sessões do Claude Code, quer sejam iniciadas no ecrã, por um plugin ou com gasho-daemon session launch. Depois de a sessão começar, pode mudar o modelo dela na caixa de mensagem. Não se aplica quando reabre uma sessão ou cria um fork. Igual em todos os dispositivos.
settings-claude-effort-description = O Effort das novas sessões do Claude Code. Se o modelo não o tiver, a sessão começa com o mais próximo que o modelo tenha. Não se aplica quando reabre uma sessão ou cria um fork. Igual em todos os dispositivos.
settings-agent-model-description = O modelo e o Effort das novas sessões do { $agent }, quer sejam iniciadas no ecrã, por um plugin ou com gasho-daemon session launch. Se o { $agent } do servidor de trabalho não tiver um deles, a sessão começa sem ele e o ecrã indica-o. Não se aplica quando reabre uma sessão ou cria um fork. Igual em todos os dispositivos.
settings-agent-model-description-near = O modelo e o Effort das novas sessões do { $agent }, quer sejam iniciadas no ecrã, por um plugin ou com gasho-daemon session launch. Se o { $agent } do servidor de trabalho não tiver o modelo, a sessão começa sem ele. Se o modelo não tiver o Effort, é usado o mais próximo. Em ambos os casos, o ecrã indica-o. Não se aplica quando reabre uma sessão ou cria um fork. Igual em todos os dispositivos.

settings-model-own = Como definido no { $agent } do servidor de trabalho
settings-model-not-listed = Não está na lista
settings-model-not-anywhere = Não está na lista de nenhum servidor de trabalho
settings-model-not-on-pro = Não disponível no plano Pro
settings-more-models = Outros modelos
settings-no-fable-on-pro = O Fable não pode ser usado num servidor de trabalho com o plano Pro. Mesmo que o Fable seja o modelo predefinido, as sessões começam aí com o modelo predefinido do Claude Code.
settings-no-models-yet = Abra uma sessão do { $agent } para poder escolher aqui um dos modelos do { $agent }.

settings-claude-effort-own = Começa como definido no Claude Code do servidor de trabalho (effortLevel).
settings-agent-effort-own = Começa como definido no { $agent }.
settings-model-without-effort = { $model } não tem níveis de Effort.
settings-effort-none = Sem raciocínio
settings-effort-none-note = Responde sem pensar primeiro
settings-effort-minimal-note = Responde quase sem pensar primeiro
settings-effort-ultra-note = Pensa durante mais tempo e divide o trabalho automaticamente

settings-default-model-gone = O modelo predefinido “{ $model }” não está na lista do { $agent } em nenhum servidor de trabalho. As sessões começam com o modelo predefinido do próprio { $agent }.
settings-default-effort-without = { $model } não tem níveis de Effort. As sessões começam sem o Effort predefinido “{ $effort }”.
settings-default-effort-near = { $model } não tem o Effort predefinido “{ $effort }”. As sessões começam com o mais próximo que este modelo tem.
settings-default-effort-not-on-model = O Effort predefinido “{ $effort }” não pode ser usado com { $model }. As sessões começam com o Effort predefinido do próprio { $agent }.
settings-default-effort-not-on-any = O Effort predefinido “{ $effort }” não pode ser usado com nenhum dos modelos do { $agent }. As sessões começam com o Effort predefinido do próprio { $agent }.

## サイドバー

settings-sidebar = Barra lateral
settings-sidebar-value-no-headings = Sem secções de worktrees
settings-sidebar-value-headings = { $count ->
    [one] { $count } secção de worktrees
   *[other] { $count } secções de worktrees
}
settings-sidebar-value-items = { $count ->
    [one] { $count } item · ocultos: { $hidden }
   *[other] { $count } itens · ocultos: { $hidden }
}
settings-sidebar-words = secções de worktrees estados personalizados itens da barra lateral reordenar mais ferramentas repor ordem original

settings-item-look = Apresentação dos itens da barra lateral
settings-item-look-description = Como aparecem os itens no topo da barra lateral, de “Início” a “Definições”. Esta definição aplica-se apenas a este dispositivo.
settings-item-look-names = Com nomes
settings-item-look-standard = (predefinição)
settings-item-look-tiles = Apenas ícones
settings-item-look-not-saved = Não foi possível guardar a apresentação dos itens da barra lateral. { $error }
settings-item-look-words = apresentação dos itens da barra lateral com nomes apenas ícones mosaicos

settings-items = Itens da barra lateral
settings-items-description = Arraste ou use ↑↓ para reordenar. Desative um item adicionado por um plugin para o ocultar da barra lateral; pode continuar a abri-lo em “Mais ferramentas”, acima de “Definições”. Igual em todos os dispositivos.
settings-items-reset = Repor ordem original
settings-items-drag = Arrastar para reordenar
settings-items-show = Mostrar { $item } na barra lateral
settings-items-of-gasho = Item do Gasho
settings-items-of-plugin = Plugin { $plugin }
settings-items-of-plugin-hidden = Plugin { $plugin } · Em “Mais ferramentas”
settings-items-more = Mais ferramentas
settings-items-more-holds = { $count ->
    [one] Contém { $count } item oculto. Sempre acima de “Definições”
   *[other] Contém { $count } itens ocultos. Sempre acima de “Definições”
}
settings-items-more-empty = Só aparece quando há itens ocultos
settings-items-last = Sempre no fim

settings-headings = Secções de worktrees
settings-headings-description = As secções usadas quando a barra lateral agrupa as worktrees por “Estados personalizados”. Para as ver por esta ordem, abra o menu ▤ da lista de worktrees na barra lateral e agrupe por “Estados personalizados”. Para colocar uma worktree numa secção, arraste-a para lá. As worktrees que não colocou em nenhuma secção, e aquelas cuja secção foi eliminada, aparecem em “Outras”, no fim. As secções, e as worktrees que contêm, são iguais em todos os dispositivos.
settings-headings-count = { $count ->
    [one] { $count } secção
   *[other] { $count } secções
}
settings-headings-none = Ainda não há secções. Todas as worktrees aparecem em “Outras”.
settings-headings-add = Adicionar secção
settings-headings-delete = Eliminar
settings-headings-too-long = O nome de uma secção pode ter até { $max } caracteres.
settings-move-up = Mover para cima
settings-move-down = Mover para baixo

## プラグイン

settings-plugins = Plugins
settings-plugins-words = definições dos plugins
settings-orchestration-words = orquestração orquestrador modelos para cada papel candidatos Effort adicionar um papel quando resta pouca utilização limite pontos fortes dos modelos repor predefinições

## バージョン

settings-versions = Versões
settings-versions-words = versões gasho-hub gasho-daemon gasho-gpui API de plugins copiar atualizar atualização
settings-versions-hub = Servidor Gasho (gasho-hub)
settings-versions-build = Compilação da app
settings-versions-plugin-api = API de plugins
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = API de plugins { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Copiar versões
settings-versions-copied = Copiado
settings-versions-update = Atualizar para { $version }
settings-versions-newer = { $version } já foi publicada
settings-versions-open-updates = Abrir as atualizações no ecrã Dispositivos

## ログ

settings-logs = Logs
settings-logs-words = log registo erro aviso exportar
settings-logs-source = Log apresentado
settings-logs-level = Nível
settings-logs-level-all = Todos os níveis
settings-logs-level-info = Informações e superiores
settings-logs-level-warn = Avisos e superiores
settings-logs-level-error = Apenas erros
settings-logs-since = Primeiro dia
settings-logs-since-all = Desde o início
settings-logs-since-day = De: { $day }
settings-logs-until = Último dia
settings-logs-until-all = Até ao mais recente
settings-logs-until-day = Até: { $day }
settings-logs-search = Filtrar por palavras
settings-logs-refresh = Recarregar
settings-logs-export = Exportar
settings-logs-offline = Não é possível ler o log sem ligação.
settings-logs-outdated = Para ler o log, atualize: { $programs }
settings-logs-off = O log está desativado nas definições.
settings-logs-unreadable = Não foi possível ler o log.
settings-logs-no-answer = Não chegou nenhuma resposta.
settings-logs-none = Nenhuma linha corresponde.
settings-logs-empty = Ainda não há logs.
settings-logs-end = Não há logs mais antigos.
settings-logs-searched = Nenhuma linha corresponde até aqui.
settings-logs-search-on = Continuar a procurar
settings-logs-skipped = Linhas que não foi possível ler: { $count }
settings-logs-saved = Guardado: { $file }
settings-logs-not-saved = Não foi possível guardar: { $error }

## モニタ

settings-monitor = Monitor
settings-monitor-words = hardware monitor CPU GPU memória disco rede carga utilização
settings-monitor-every = Atualizado a cada 2 segundos
settings-monitor-outdated = Atualize o gasho-daemon e o servidor Gasho para ver os valores.
settings-monitor-outdated-direct = Atualize o gasho-daemon para ver os valores.
settings-monitor-behind = A atualização fica em pausa enquanto a janela está atrás de outra.
settings-monitor-stopped = A atualização parou.
settings-monitor-cores = { $count ->
    [one] { $count } núcleo
   *[other] { $count } núcleos
}
settings-monitor-load = Carga { $load }
settings-monitor-disk = Disco
settings-monitor-network = Rede
settings-monitor-read = Leitura { $speed }
settings-monitor-written = Escrita { $speed }
settings-monitor-received = Recebido { $speed }
settings-monitor-sent = Enviado { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Máximo { $speed }
settings-monitor-graph = Últimos 5 minutos: { $values }
settings-monitor-range = de { $low } a { $high }
settings-monitor-gpus-unreadable = Não é possível ler os valores da GPU
settings-monitor-no-gpu = Nenhuma GPU
settings-monitor-gpu-driver = Não é possível ler a utilização porque o nvidia-smi não está disponível
settings-monitor-gpu-permission = Não é possível ler a utilização sem permissão
settings-monitor-gpu-unsupported = Não é possível ler a utilização desta GPU
settings-monitor-unreadable = Não é possível ler
settings-monitor-disk-space-unreadable = Não é possível ler o espaço utilizado
settings-monitor-disk-speed-unreadable = Não é possível ler a velocidade de leitura e escrita

## Errors

settings-file-missing = O ficheiro de definições não foi encontrado.
settings-not-saved = Não foi possível guardar: { $error }
settings-refused = O servidor Gasho recusou.
settings-no-answer = Não chegou nenhuma resposta.
