# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Contas
accounts-note = As contas em cada servidor de trabalho: Claude Code, Codex, Antigravity e ligações API.
accounts-note-two-agents = As contas do Claude Code e do Codex em cada servidor de trabalho.
accounts-no-machines = Ainda não há servidores de trabalho.
accounts-awaiting-machines = À espera da lista de servidores de trabalho…
accounts-no-agents = O Claude Code e o Codex não foram encontrados.
accounts-agents-untold = Este gasho-daemon não indica o estado dos agentes.
accounts-daemon-too-old = Este gasho-daemon não permite fazer login nem mudar de conta neste ecrã. Atualize-o para poder fazê-lo.
accounts-log-in-by-command = Para fazer login, execute este comando no servidor de trabalho.
accounts-none = Não há contas.
accounts-none-add = Não há contas. Adicione uma com +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = Ligação API
accounts-how-claude = Fazer login no browser e colar um código
accounts-how-codex = Introduzir um código de dispositivo no browser
accounts-how-antigravity = Fazer login com o Google e colar um código
accounts-how-api = Registar um URL, um modelo e uma chave de API

## An account

accounts-home = Login existente nesta máquina
accounts-no-address = Conta com endereço desconhecido
accounts-this-one = a conta escolhida
accounts-state-ready = Pronta a usar
accounts-state-logged-out = Sem login
accounts-state-unchecked = Não foi possível verificar o estado
accounts-state-unknown = Estado desconhecido
accounts-no-limits = Não é um plano Claude.ai: sem limites de utilização
accounts-reading-usage = A carregar a utilização…

## The buttons of the list

accounts-add = Adicionar conta
accounts-log-in = Fazer login
accounts-log-out = Logout
accounts-make-default = Predefinir

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] Há { $count } turno do Codex em execução. Mudar de conta reinicia o Codex e interrompe esse turno. Mudar mesmo assim?
   *[other] Há { $count } turnos do Codex em execução. Mudar de conta reinicia o Codex e interrompe esses turnos. Mudar mesmo assim?
}
accounts-ask-log-out = Fazer logout desta conta ({ $name })?
accounts-ask-log-out-default = Fazer logout desta conta ({ $name })? É a conta predefinida, por isso a predefinição volta a ser o login existente nesta máquina.
accounts-ask-log-out-of = Fazer logout desta conta do { $provider } ({ $name })?
accounts-ask-log-out-in-use = As sessões abaixo estão a usar esta conta ({ $name }). Se fizer logout, não poderão continuar com ela. Fazer logout mesmo assim?
accounts-ask-remove-api = Remover a ligação API “{ $name }”? A chave também é eliminada desta máquina.
accounts-ask-remove-api-in-use = As sessões abaixo estão a usar a ligação API “{ $name }”. Se a remover, não poderão continuar com ela. Remover mesmo assim?
accounts-switch-now = Interromper e mudar
accounts-log-out-now = Fazer logout
accounts-remove-now = Remover

## What was done, under the accounts

accounts-logged-in = Login efetuado.
accounts-logged-out = Logout efetuado: { $name }.
accounts-removed = Ligação API removida: { $name }.
accounts-added = Conta adicionada: { $name }.
accounts-cvp-on = CVP ativado para { $name }. As sessões com Opus, Sonnet e Mythos desta conta mostram “CVP” junto ao nome do modelo.
accounts-cvp-off = CVP desativado para { $name }.
accounts-switched = A conta em uso é agora { $name }. As novas sessões vão usá-la.
accounts-switched-stopped = { $count ->
    [one] A conta em uso é agora { $name }. { $count } turno do Codex foi interrompido.
   *[other] A conta em uso é agora { $name }. { $count } turnos do Codex foram interrompidos.
}
accounts-default-set = { $name } é agora a conta predefinida do { $provider }. As novas sessões vão usá-la.
accounts-default-set-stopped = { $count ->
    [one] { $name } é agora a conta predefinida do { $provider }. { $count } turno do Codex foi interrompido.
   *[other] { $name } é agora a conta predefinida do { $provider }. { $count } turnos do Codex foram interrompidos.
}
accounts-failed = Não foi possível concluir a operação.

## A login under way

accounts-open-login-page = Abrir página de login
accounts-copy-url = Copiar URL
accounts-login-page = 1. Abra a página de login e faça login.
accounts-login-enter-code = 2. Introduza este código na página.
accounts-login-paste-code = 2. Cole o código que a página mostra depois do login.
accounts-code = Código
accounts-send-code = Enviar
accounts-login-waiting = À espera de que o login termine…
accounts-cancel-login = Cancelar

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Adicionar uma conta do { $provider }
accounts-add-api-title = Registar uma ligação API
accounts-add-saved-on = Vai ser guardada em { $machine }
accounts-add-done = Conta adicionada: { $detail }
accounts-step-page = Abrir a página de login e fazer login
accounts-step-google = Fazer login com a conta Google
accounts-step-enter-code = Introduzir este código na página
accounts-step-paste-code = Colar o código que a página mostra depois do login
accounts-step-paste-code-google = Colar o código de autorização que a página mostra
accounts-step-wait = Esperar que o login termine
accounts-login-starting = A começar o login…
accounts-login-again = Recomeçar
accounts-login-not-started = Não foi possível começar o login.
accounts-code-refused = O código não foi aceite.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = O URL de uma API compatível com a Anthropic
accounts-api-model = Nome do modelo
accounts-api-context = Contexto (opcional)
accounts-api-key = Chave de API
accounts-api-key-note = Só é guardada neste servidor de trabalho. O servidor Gasho não a guarda.
accounts-api-key-show = Mostrar chave
accounts-api-key-hide = Ocultar chave
accounts-api-name-wrong = O nome tem de ter entre 1 e { $max } caracteres, sem caracteres de controlo.
accounts-api-model-wrong = O nome do modelo tem de ter entre 1 e { $max } caracteres, sem caracteres de controlo.
accounts-api-context-wrong = O contexto tem de ter entre 1 e { $max } tokens.
accounts-api-key-wrong = A chave de API tem de ser uma única linha de 1 a { $max } bytes, sem espaços nem caracteres de controlo.
accounts-api-url-wrong = O URL não é válido.
accounts-api-url-scheme = O URL tem de começar por https:// ou http://.
accounts-api-url-login = O URL não pode conter um nome de utilizador nem uma palavra-passe.
accounts-api-url-far = Um URL http só funciona para esta máquina, um endereço privado ou um endereço Tailscale. Para os restantes, use https.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Mudar de conta
accounts-switch-about = Coloca esta sessão em pausa e retoma a mesma conversa com a conta que escolher. A cache do prompt perde-se, por isso a próxima resposta demora mais e consome mais do seu limite.
accounts-switch-about-paused = Esta sessão está em pausa. Quando for retomada, vai usar a conta que escolher.
accounts-switch-current = Conta atual: { $name }
accounts-switch-run = Mudar
accounts-switch-running = A mudar…
accounts-switch-failed = Não foi possível mudar de conta.
accounts-switch-not-claude = Só as sessões do Claude Code podem mudar de conta.
accounts-switch-api-stays = Uma conversa que usa uma ligação API não pode mudar para outra conta (para que o conteúdo não seja enviado para um serviço diferente).
accounts-switch-in-turn = Não é possível mudar de conta durante um turno. Mude quando a sessão estiver pronta para um novo prompt.
accounts-switch-input-waits = Há um prompt à espera de vez para ser enviado. Mude depois de ser enviado, quando a sessão estiver pronta para um novo prompt.
accounts-switch-background = Há trabalho em execução em segundo plano. Mude quando terminar ou depois de o parar.
accounts-switch-no-target = Não há nenhuma conta para onde mudar. Faça login no ecrã Contas.
