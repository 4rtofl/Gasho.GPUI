# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Configurações
settings-none-found = Nenhuma configuração corresponde.
settings-agents-heading = Padrões para novas sessões
settings-agents = Agentes

## 一般

settings-general = Geral
settings-general-value-on = Enviar com Ctrl+Enter: ativado
settings-general-value-off = Enviar com Ctrl+Enter: desativado
settings-general-words = enviar com Ctrl+Enter nova linha quebra de linha Return

settings-ctrl-enter-send = Enviar com Ctrl+Enter
settings-ctrl-enter-send-description = Quando ativado, Enter inicia uma nova linha na caixa de mensagem, e Ctrl+Enter (⌘+Enter no macOS) envia. Quando desativado, Enter envia, e Shift+Enter inicia uma nova linha. Esta configuração vale só para este dispositivo.
settings-ctrl-enter-send-not-saved = Não foi possível salvar o modo de envio das mensagens. { $error }

## 表示

settings-display = Exibição
settings-display-value = Texto da conversa: { $size }px
settings-display-words = tamanho do texto da conversa fonte letra amostra restaurar padrão

settings-theme = Tema
settings-theme-description = As cores de toda a tela. Até você escolher um tema, as cores são as do plugin de tema que estiver ativado. Esta configuração vale só para este dispositivo.
settings-theme-gasho = Gasho (padrão)
settings-theme-light = Claro
settings-theme-not-saved = Não foi possível salvar o tema. { $error }
settings-theme-plugin-note = Você pode escolher um tema em “Exibição”, nas Configurações.
settings-theme-words = tema esquema de cores cores

settings-island-header = Mostrar o cabeçalho como Dynamic Island
settings-island-header-description = O cabeçalho da tela da sessão flutua sobre a conversa como uma Dynamic Island. Normalmente ele fica recolhido e abre quando você passa o ponteiro sobre ele. Esta configuração vale só para este dispositivo.
settings-island-header-not-saved = Não foi possível salvar a configuração do cabeçalho. { $error }

settings-text-size = Tamanho do texto da conversa
settings-text-size-description = O texto da conversa na tela da sessão. A caixa de mensagem não muda. Esta configuração vale só para este dispositivo.
settings-text-size-description-plugins = O texto da conversa na tela da sessão e o texto que você lê nas telas de plugins. A caixa de mensagem e os botões não mudam. Esta configuração vale só para este dispositivo.
settings-text-size-standard = { " " }(padrão)
settings-text-size-reset = Restaurar padrão
settings-text-size-smaller = Diminuir
settings-text-size-larger = Aumentar
settings-text-size-sample = Amostra
settings-text-size-not-saved = Não foi possível salvar o tamanho do texto. { $error }

settings-sample-request = Às vezes não dá para clicar no botão de login. Descubra o motivo e corrija
settings-sample-cause = A causa era a condição que desativa o botão. Um endereço de e-mail com **espaços** antes ou depois era considerado inválido.
settings-sample-trimmed = Agora os espaços antes e depois do endereço são removidos antes da verificação
settings-sample-tested = Adicionei um teste de `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Sobre “{ $title }”

## 通知

settings-notifications = Notificações
settings-notifications-on = { $count ->
    [one] Ativadas · { $count } tipo
   *[other] Ativadas · { $count } tipos
}
settings-notifications-off = Desativadas
settings-notifications-words = sino notificações da área de trabalho notificar neste dispositivo notificações na tela Início concluída aguardando você pronta para o próximo prompt erro

settings-notify = Notificar neste dispositivo
settings-notify-description = Enquanto o Gasho está aberto, as notificações do sistema mostram só o nome da sessão e o tipo de notificação, nunca o conteúdo da conversa. Este dispositivo não é notificado enquanto o Gasho está em primeiro plano. Esta configuração vale só para este dispositivo.
settings-notify-choose = Ative para escolher sobre o que quer receber notificações.
settings-notify-not-saved = Não foi possível salvar as configurações de notificação. { $error }
settings-notify-not-shown = Não foi possível mostrar uma notificação neste dispositivo: { $why }

settings-home-notify = Notificações na tela Início
settings-home-notify-description = Os tipos mostrados na lista da tela Início, no número ao lado de “Início” e nos sinos da barra lateral e das abas. As notificações dos tipos que você desativa continuam guardadas. “Notificar neste dispositivo” define quais chegam a este dispositivo. Igual em todos os dispositivos.

settings-notify-done = Concluída
settings-notify-done-note = Quando o agente termina a resposta
settings-notify-permission = Aguardando você
settings-notify-permission-note = Quando uma solicitação de permissão, uma pergunta ou um plano precisa da sua resposta
settings-notify-idle = Pronta para o próximo prompt
settings-notify-idle-note = Quando nada é enviado por algum tempo depois de uma resposta
settings-notify-error = Erro
settings-notify-error-note = Quando uma sessão para com um erro

## The agents' defaults

settings-agent-default = Padrão do { $agent }
settings-no-effort = Sem Effort
settings-claude-words = agente padrão modelo padrão Effort padrão Opus Fable Sonnet Haiku
settings-agent-words = agente padrão modelo Effort
settings-qwen-words = agente padrão modelo Effort sem raciocínio
settings-defaults-words = agente padrão modelo Effort preços

settings-default-agent = Usar como agente padrão
settings-default-agent-claude = “+” inicia o Claude Code. Esta opção é desativada quando você define outro agente como padrão. Igual em todos os dispositivos.
settings-default-agent-other = “+” inicia o { $agent }, ou o Claude Code em um servidor de trabalho que não pode usar o { $agent }. Desative para voltar ao Claude Code. Igual em todos os dispositivos.
settings-defaults-agent = Agente padrão
settings-defaults-agent-description = O agente que “+” inicia. Um servidor de trabalho que não pode usar o agente escolhido inicia o Claude Code. Igual em todos os dispositivos.
settings-defaults-claude-description = O modelo e o Effort das novas sessões do Claude Code, iniciadas pela tela, por um plugin ou pelo gasho-daemon session launch. Se o modelo não tiver o Effort, a sessão é iniciada com o mais próximo que o modelo tem. Depois que uma sessão é iniciada, você pode trocar os dois na caixa de mensagem. Não são usados ao reabrir uma sessão nem ao criar um fork. Igual em todos os dispositivos.
settings-defaults-pick-model = Escolher um modelo
settings-defaults-models = Modelos do { $agent }
settings-defaults-price = Entrada US$ { $input } · Saída US$ { $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = O modelo das novas sessões do Claude Code, iniciadas pela tela, por um plugin ou pelo gasho-daemon session launch. Depois que uma sessão é iniciada, você pode trocar o modelo dela na caixa de mensagem. Não é usado ao reabrir uma sessão nem ao criar um fork. Igual em todos os dispositivos.
settings-claude-effort-description = O Effort das novas sessões do Claude Code. Se o modelo não o tiver, a sessão é iniciada com o Effort mais próximo que o modelo tem. Não é usado ao reabrir uma sessão nem ao criar um fork. Igual em todos os dispositivos.
settings-agent-model-description = O modelo e o Effort das novas sessões do { $agent }, iniciadas pela tela, por um plugin ou pelo gasho-daemon session launch. Se o { $agent } no servidor de trabalho não tiver um deles, a sessão é iniciada sem ele, e a tela avisa. Não são usados ao reabrir uma sessão nem ao criar um fork. Igual em todos os dispositivos.
settings-agent-model-description-near = O modelo e o Effort das novas sessões do { $agent }, iniciadas pela tela, por um plugin ou pelo gasho-daemon session launch. Se o { $agent } no servidor de trabalho não tiver o modelo, a sessão é iniciada sem ele. Se o modelo não tiver o Effort, é usado o mais próximo. Nos dois casos, a tela avisa. Não são usados ao reabrir uma sessão nem ao criar um fork. Igual em todos os dispositivos.

settings-model-own = Conforme configurado no { $agent } do servidor de trabalho
settings-model-not-listed = Não está na lista
settings-model-not-anywhere = Não está na lista de nenhum servidor de trabalho
settings-model-not-on-pro = Não disponível no plano Pro
settings-more-models = Outros modelos
settings-no-fable-on-pro = Não é possível usar o Fable em um servidor de trabalho com o plano Pro. Mesmo que o Fable seja o modelo padrão, as sessões nesse servidor são iniciadas com o modelo padrão do Claude Code.
settings-no-models-yet = Abra uma sessão do { $agent } para poder escolher aqui entre os modelos do { $agent }.

settings-claude-effort-own = Inicia conforme configurado no Claude Code do servidor de trabalho (effortLevel).
settings-agent-effort-own = Inicia conforme configurado no { $agent }.
settings-model-without-effort = { $model } não tem níveis de Effort.
settings-effort-none = Sem raciocínio
settings-effort-none-note = Responde sem pensar
settings-effort-minimal-note = Responde quase sem pensar
settings-effort-ultra-note = Pensa por mais tempo e divide o trabalho por conta própria

settings-default-model-gone = O modelo padrão “{ $model }” não está na lista do { $agent } em nenhum servidor de trabalho. As sessões são iniciadas com o modelo padrão do próprio { $agent }.
settings-default-effort-without = { $model } não tem níveis de Effort. As sessões são iniciadas sem o Effort padrão “{ $effort }”.
settings-default-effort-near = { $model } não tem o Effort padrão “{ $effort }”. As sessões são iniciadas com o mais próximo que ele tem.
settings-default-effort-not-on-model = Não é possível usar o Effort padrão “{ $effort }” com { $model }. As sessões são iniciadas com o Effort padrão do próprio { $agent }.
settings-default-effort-not-on-any = Não é possível usar o Effort padrão “{ $effort }” com nenhum modelo do { $agent }. As sessões são iniciadas com o Effort padrão do próprio { $agent }.

## サイドバー

settings-sidebar = Barra lateral
settings-sidebar-value-no-headings = Nenhum grupo de worktrees
settings-sidebar-value-headings = { $count ->
    [one] { $count } grupo de worktrees
   *[other] { $count } grupos de worktrees
}
settings-sidebar-value-items = { $count ->
    [one] { $count } item
   *[other] { $count } itens
} · { $hidden ->
    [one] { $hidden } oculto
   *[other] { $hidden } ocultos
}
settings-sidebar-words = grupos de worktrees status personalizados itens da barra lateral reordenar mais ferramentas restaurar ordem original

settings-item-look = Exibição dos itens da barra lateral
settings-item-look-description = Como aparecem os itens no topo da barra lateral, de “Início” a “Configurações”. Esta configuração vale só para este dispositivo.
settings-item-look-names = Com nomes
settings-item-look-standard = (padrão)
settings-item-look-tiles = Só ícones
settings-item-look-not-saved = Não foi possível salvar a exibição dos itens da barra lateral. { $error }
settings-item-look-words = exibição dos itens da barra lateral com nomes só ícones blocos

settings-items = Itens da barra lateral
settings-items-description = Arraste ou use ↑↓ para reordenar. Desative um item adicionado por um plugin para ocultá-lo da barra lateral; você ainda pode abri-lo em “Mais ferramentas”, acima de “Configurações”. Igual em todos os dispositivos.
settings-items-reset = Restaurar ordem original
settings-items-drag = Arraste para reordenar
settings-items-show = Mostrar { $item } na barra lateral
settings-items-of-gasho = Parte do Gasho
settings-items-of-plugin = Plugin { $plugin }
settings-items-of-plugin-hidden = Plugin { $plugin } · Em “Mais ferramentas”
settings-items-more = Mais ferramentas
settings-items-more-holds = { $count ->
    [one] Contém { $count } item oculto. Sempre acima de “Configurações”
   *[other] Contém { $count } itens ocultos. Sempre acima de “Configurações”
}
settings-items-more-empty = Só aparece quando há itens ocultos
settings-items-last = Sempre por último

settings-headings = Grupos de worktrees
settings-headings-description = Os grupos usados quando a barra lateral agrupa as worktrees por “Status personalizados”. Para vê-los nesta ordem, abra o menu ▤ da lista de worktrees na barra lateral e agrupe por “Status personalizados”. Arraste uma worktree até um grupo para colocá-la nele. As worktrees que você não colocou em nenhum grupo e as que estavam em um grupo excluído ficam em “Outras”, no fim. Os grupos e as worktrees dentro deles são os mesmos em todos os dispositivos.
settings-headings-count = { $count ->
    [one] { $count } grupo
   *[other] { $count } grupos
}
settings-headings-none = Nenhum grupo ainda. Todas as worktrees ficam em “Outras”.
settings-headings-add = Adicionar grupo
settings-headings-delete = Excluir
settings-headings-too-long = O nome de um grupo pode ter até { $max } caracteres.
settings-move-up = Mover para cima
settings-move-down = Mover para baixo

## プラグイン

settings-plugins = Plugins
settings-plugins-words = configurações dos plugins
settings-orchestration-words = orquestração orquestrador modelos para cada papel candidatos Effort adicionar um papel quando resta pouco uso limite pontos fortes dos modelos restaurar padrão

## バージョン

settings-versions = Versões
settings-versions-words = versões gasho-hub gasho-daemon gasho-gpui API de plugins copiar atualizar
settings-versions-hub = Servidor Gasho (gasho-hub)
settings-versions-build = Build do app
settings-versions-plugin-api = API de plugins
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = API de plugins { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Copiar versões
settings-versions-copied = Copiado
settings-versions-update = Atualizar para { $version }
settings-versions-newer = { $version } já foi lançada
settings-versions-open-updates = Abrir as atualizações na tela Dispositivos

## ログ

settings-logs = Logs
settings-logs-words = log registro erro aviso exportar
settings-logs-source = Log exibido
settings-logs-level = Nível
settings-logs-level-all = Todos os níveis
settings-logs-level-info = Informações e acima
settings-logs-level-warn = Avisos e acima
settings-logs-level-error = Somente erros
settings-logs-since = Primeiro dia
settings-logs-since-all = Desde o início
settings-logs-since-day = De: { $day }
settings-logs-until = Último dia
settings-logs-until-all = Até o mais recente
settings-logs-until-day = Até: { $day }
settings-logs-search = Filtrar por palavras
settings-logs-refresh = Recarregar
settings-logs-export = Exportar
settings-logs-offline = Não é possível ler o log sem conexão.
settings-logs-outdated = Para ler o log, atualize: { $programs }
settings-logs-off = O log está desativado nas configurações.
settings-logs-unreadable = Não foi possível ler o log.
settings-logs-no-answer = Nenhuma resposta chegou.
settings-logs-none = Nenhuma linha corresponde.
settings-logs-empty = Ainda não há logs.
settings-logs-end = Não há logs mais antigos.
settings-logs-searched = Nenhuma linha corresponde até aqui.
settings-logs-search-on = Continuar buscando
settings-logs-skipped = Linhas que não puderam ser lidas: { $count }
settings-logs-saved = Arquivo salvo: { $file }
settings-logs-not-saved = Não foi possível salvar: { $error }

## モニタ

settings-monitor = Monitor
settings-monitor-words = hardware monitor CPU GPU memória disco rede carga uso
settings-monitor-every = Atualizado a cada 2 segundos
settings-monitor-outdated = Atualize o gasho-daemon e o servidor Gasho para ver os valores.
settings-monitor-outdated-direct = Atualize o gasho-daemon para ver os valores.
settings-monitor-behind = A atualização fica pausada enquanto a janela está atrás de outra.
settings-monitor-stopped = A atualização parou.
settings-monitor-cores = { $count ->
    [one] { $count } núcleo
   *[other] { $count } núcleos
}
settings-monitor-load = Carga { $load }
settings-monitor-disk = Disco
settings-monitor-network = Rede
settings-monitor-read = Leitura { $speed }
settings-monitor-written = Gravação { $speed }
settings-monitor-received = Recebido { $speed }
settings-monitor-sent = Enviado { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Máximo { $speed }
settings-monitor-graph = Últimos 5 minutos: { $values }
settings-monitor-range = de { $low } a { $high }
settings-monitor-gpus-unreadable = Não é possível ler os valores da GPU
settings-monitor-no-gpu = Nenhuma GPU
settings-monitor-gpu-driver = Não é possível ler o uso porque o nvidia-smi não está disponível
settings-monitor-gpu-permission = Não é possível ler o uso sem permissão
settings-monitor-gpu-unsupported = Não é possível ler o uso desta GPU
settings-monitor-unreadable = Não é possível ler
settings-monitor-disk-space-unreadable = Não é possível ler o espaço usado
settings-monitor-disk-speed-unreadable = Não é possível ler a velocidade de leitura e gravação

## Errors

settings-file-missing = O arquivo de configurações não foi encontrado.
settings-not-saved = Não foi possível salvar: { $error }
settings-refused = O servidor Gasho recusou.
settings-no-answer = Não houve resposta.
