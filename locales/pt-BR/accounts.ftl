# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Contas
accounts-note = As contas em cada servidor de trabalho: Claude Code, Codex, Antigravity e conexões de API.
accounts-note-two-agents = As contas do Claude Code e do Codex em cada servidor de trabalho.
accounts-no-machines = Nenhum servidor de trabalho ainda.
accounts-awaiting-machines = Aguardando a lista de servidores de trabalho…
accounts-no-agents = Não foi possível encontrar o Claude Code nem o Codex.
accounts-agents-untold = Este gasho-daemon não informa o estado dos agentes.
accounts-daemon-too-old = Este gasho-daemon não permite fazer login nem trocar de conta por esta tela. Atualize-o para usar esses recursos.
accounts-log-in-by-command = Para fazer login, execute este comando no servidor de trabalho.
accounts-none = Nenhuma conta.
accounts-none-add = Nenhuma conta. Adicione uma com +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = Conexão de API
accounts-how-claude = Faça login no navegador e cole um código
accounts-how-codex = Digite um código de dispositivo no navegador
accounts-how-antigravity = Faça login com o Google e cole um código
accounts-how-api = Registre uma URL, um modelo e uma chave de API

## An account

accounts-home = Login existente nesta máquina
accounts-no-address = Conta com endereço desconhecido
accounts-this-one = em questão
accounts-state-ready = Pronta para uso
accounts-state-logged-out = Sem login
accounts-state-unchecked = Não foi possível verificar o estado
accounts-state-unknown = Estado desconhecido
accounts-no-limits = Não é um plano do Claude.ai: sem limites de uso
accounts-reading-usage = Carregando o uso…

## The buttons of the list

accounts-add = Adicionar conta
accounts-log-in = Fazer login
accounts-log-out = Sair
accounts-make-default = Tornar padrão

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] { $count } turno do Codex está em execução agora. Trocar de conta reinicia o Codex, o que interrompe esse turno. Trocar mesmo assim?
   *[other] { $count } turnos do Codex estão em execução agora. Trocar de conta reinicia o Codex, o que interrompe esses turnos. Trocar mesmo assim?
}
accounts-ask-log-out = Sair da conta { $name }?
accounts-ask-log-out-default = Sair da conta { $name }? Ela é a conta padrão, então o padrão volta a ser o login existente nesta máquina.
accounts-ask-log-out-of = Sair da conta { $name } ({ $provider })?
accounts-ask-log-out-in-use = As sessões abaixo estão usando a conta { $name }. Se você sair, elas não poderão continuar com essa conta. Sair mesmo assim?
accounts-ask-remove-api = Remover a conexão de API “{ $name }”? A chave dela também será excluída desta máquina.
accounts-ask-remove-api-in-use = As sessões abaixo estão usando a conexão de API “{ $name }”. Se você a remover, elas não poderão continuar com essa conexão. Remover mesmo assim?
accounts-switch-now = Interromper e trocar
accounts-log-out-now = Sair
accounts-remove-now = Remover

## What was done, under the accounts

accounts-logged-in = Login concluído.
accounts-logged-out = Você saiu da conta { $name }.
accounts-removed = { $name } foi removida.
accounts-added = { $name } foi adicionada.
accounts-cvp-on = CVP ativado para { $name }. As sessões com Opus, Sonnet e Mythos desta conta mostram “CVP” ao lado do nome do modelo.
accounts-cvp-off = CVP desativado para { $name }.
accounts-switched = A conta agora é { $name }. As novas sessões vão usá-la.
accounts-switched-stopped = { $count ->
    [one] A conta agora é { $name }. { $count } turno do Codex foi interrompido.
   *[other] A conta agora é { $name }. { $count } turnos do Codex foram interrompidos.
}
accounts-default-set = { $name } agora é a conta padrão do { $provider }. As novas sessões vão usá-la.
accounts-default-set-stopped = { $count ->
    [one] { $name } agora é a conta padrão do { $provider }. { $count } turno do Codex foi interrompido.
   *[other] { $name } agora é a conta padrão do { $provider }. { $count } turnos do Codex foram interrompidos.
}
accounts-failed = Não deu certo.

## A login under way

accounts-open-login-page = Abrir página de login
accounts-copy-url = Copiar URL
accounts-login-page = 1. Abra a página de login e faça login.
accounts-login-enter-code = 2. Digite este código na página.
accounts-login-paste-code = 2. Cole o código que a página mostra depois do login.
accounts-code = Código
accounts-send-code = Enviar
accounts-login-waiting = Aguardando o fim do login…
accounts-cancel-login = Cancelar

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Adicionar uma conta do { $provider }
accounts-add-api-title = Registrar uma conexão de API
accounts-add-saved-on = Será salva em { $machine }
accounts-add-done = Adicionado: { $detail }
accounts-step-page = Abra a página de login e faça login
accounts-step-google = Faça login com sua conta do Google
accounts-step-enter-code = Digite este código na página
accounts-step-paste-code = Cole o código que a página mostra depois do login
accounts-step-paste-code-google = Cole o código de autorização que a página mostra
accounts-step-wait = Aguarde o fim do login
accounts-login-starting = Iniciando o login…
accounts-login-again = Começar de novo
accounts-login-not-started = Não foi possível iniciar o login.
accounts-code-refused = O código não funcionou.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = A URL de uma API compatível com a da Anthropic
accounts-api-model = Nome do modelo
accounts-api-context = Contexto (opcional)
accounts-api-key = Chave de API
accounts-api-key-note = Salva apenas neste servidor de trabalho. O servidor Gasho não a guarda.
accounts-api-key-show = Mostrar chave
accounts-api-key-hide = Ocultar chave
accounts-api-name-wrong = O nome precisa ter de 1 a { $max } caracteres, sem caracteres de controle.
accounts-api-model-wrong = O nome do modelo precisa ter de 1 a { $max } caracteres, sem caracteres de controle.
accounts-api-context-wrong = O contexto precisa ter de 1 a { $max } tokens.
accounts-api-key-wrong = A chave de API precisa ser uma única linha de 1 a { $max } bytes, sem espaços nem caracteres de controle.
accounts-api-url-wrong = A URL não é válida.
accounts-api-url-scheme = A URL precisa começar com https:// ou http://.
accounts-api-url-login = A URL não pode conter nome de usuário nem senha.
accounts-api-url-far = Uma URL http só funciona para esta máquina, um endereço privado ou um endereço do Tailscale. Para qualquer outro caso, use https.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Trocar de conta
accounts-switch-about = Pausa esta sessão e retoma a mesma conversa com a conta que você escolher. O cache do prompt é perdido, então a próxima resposta demora mais e consome mais do seu limite.
accounts-switch-about-paused = Esta sessão está pausada. Quando for retomada, ela vai usar a conta que você escolher.
accounts-switch-current = Conta atual: { $name }
accounts-switch-run = Trocar
accounts-switch-running = Trocando…
accounts-switch-failed = Não foi possível trocar de conta.
accounts-switch-not-claude = Só as sessões do Claude Code podem trocar de conta.
accounts-switch-api-stays = Uma conversa em uma conexão de API não pode trocar de conta (para que o conteúdo dela não seja enviado a outro serviço).
accounts-switch-in-turn = Não é possível trocar de conta durante um turno. Troque quando a sessão estiver pronta para o próximo prompt.
accounts-switch-input-waits = Há um prompt na fila para envio. Troque depois que ele for enviado e a sessão estiver pronta para o próximo prompt.
accounts-switch-background = Há trabalho em execução em segundo plano. Troque quando ele terminar ou depois de interrompê-lo.
accounts-switch-no-target = Não há outra conta para usar. Faça login na tela Contas.
