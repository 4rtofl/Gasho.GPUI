# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Padrão ({ $model })
composer-model-default-note = Modelo padrão (recomendado) do Claude Code
composer-model-default-note-checked = Modelo padrão (recomendado) do Claude Code (verificado { $ago })
composer-model-opus-note = Para trabalhos complexos e tarefas do dia a dia
composer-model-fable-note = Para os problemas mais difíceis
composer-model-sonnet-note = Eficiente em tarefas simples
composer-model-haiku-note = As respostas mais rápidas a perguntas curtas
composer-model-now = Modelo atual
composer-model-now-note = O modelo que esta sessão está usando agora
composer-model-api-note = O modelo da conexão de API (não pode ser trocado)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Outros modelos
composer-now = Atual
composer-tool-on-now = Ativo agora
composer-switches-on-send = Troca ao enviar
composer-switches-on-send-to = Troca para { $names } ao enviar
composer-effort-low = Prioriza a velocidade
composer-effort-medium = Normal
composer-effort-high = Pensa com cuidado
composer-effort-xhigh = Pensa com mais cuidado ainda
composer-effort-max = Pensa com o máximo de cuidado
composer-effort-and-ultracode = Effort e Ultracode
composer-tools-heading = Ferramentas
composer-tools-both = Ultracode e Fast
composer-ultracode-note = Usa vários agentes em todas as tarefas (só nesta sessão)
composer-fast-note = Acelera a saída (só nesta sessão; usa créditos de uso)

## The message box

composer-placeholder = Escreva um prompt para o agente…
composer-chat-placeholder = Escreva uma mensagem…
composer-read-only = Não é possível escrever nesta sessão pelo Gasho
composer-shell = Shell
composer-send = Enviar
composer-send-run = Executar
composer-send-schedule = Agendar
composer-send-stop = Parar (Esc)
composer-session-starting = Aguardando o início da sessão…
composer-session-ended = Esta sessão foi encerrada

## The line under the message box

composer-hint-send = { $keys } para enviar
composer-hint-run = { $keys } para executar o comando do shell
composer-hint-break = { $keys } para nova linha
composer-hint-not-started-here = Esta sessão não foi iniciada pelo Gasho, então não é possível enviar para ela
composer-not-sent = Não foi possível enviar. O que você escreveu voltou para a caixa de mensagem.
composer-too-long = Sua mensagem é longa demais
composer-waiting-to-send = { $count ->
    [one] { $count } mensagem na fila. Ela será enviada quando o trabalho terminar.
   *[other] { $count } mensagens na fila. Elas serão enviadas em ordem quando o trabalho terminar.
}
composer-question-not-arrived = Esta pergunta não chegou ao Gasho, então responda no terminal ou no app oficial. (Isso acontece quando o gasho-daemon reinicia ou o tempo se esgota antes da resposta, ou quando a sessão foi iniciada antes de uma atualização.)
composer-waiting-elsewhere = Aguardando você. Responda no terminal ou no app oficial.
composer-unsent-put-back = Devolver à caixa de mensagem
composer-unsent-put-back-of = { $count ->
    [one] Devolver à caixa de mensagem (resta { $count })
   *[other] Devolver à caixa de mensagem (restam { $count })
}
composer-unsent-dismiss = Dispensar

## Attachments (src/attachment.rs)

composer-attach = Anexar arquivos
composer-plus-tip = Anexar arquivos e mais
composer-drop = Solte para anexar
composer-attach-not-to-shell = Não é possível anexar arquivos a um comando do shell
composer-attach-shell = Não é possível anexar arquivos a um comando do shell.
composer-attach-shell-remove = Não é possível anexar arquivos a um comando do shell. Remova os anexos.
composer-attach-too-many = { $count ->
    [one] Só é possível anexar { $count } arquivo
   *[other] É possível anexar até { $count } arquivos
}
composer-attach-too-large = { $name } tem mais de { $size } MB
composer-attach-too-large-together = Os anexos podem ter até { $size } MB no total
composer-attach-too-large-to-send = Os anexos podem ter até { $size } MB no total.
composer-attach-unreadable = Não foi possível ler { $name }: { $error }
composer-attach-folder = Não é possível anexar { $name } porque é uma pasta
composer-attach-not-a-file = Não é possível anexar { $name } porque não é um arquivo comum
composer-attach-problems = { $first } (e mais { $count })

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] { $count } prompt enviado
   *[other] { $count } prompts enviados
}
composer-waiting-cancel = Cancelar
composer-waiting-sending = Enviando…
composer-waiting-until-done = Será enviado quando o trabalho terminar
composer-waiting-until-done-turn = Será enviado quando o trabalho terminar · será o turno { $turn }
composer-waiting-for-step = Vai chegar depois da etapa atual · não pode ser cancelado
composer-waiting-for-answer = Vai chegar quando você responder à solicitação
composer-waiting-to-join = Vai entrar no trabalho do prompt anterior

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Agendar uma mensagem
composer-schedule-at = { $hour ->
    [one] { $date } à { $hour }:{ $minute }
   *[other] { $date } às { $hour }:{ $minute }
}
composer-schedule-sends = Será enviada em { $time }
composer-schedule-failed = A mensagem de { $time } falhou
composer-schedule-change = Alterar
composer-schedule-cancel = Cancelar
composer-schedule-dismiss = Dispensar
composer-schedule-clear = Não agendar
composer-schedule-no-files = Não é possível agendar uma mensagem com anexos. Remova os anexos ou não agende a mensagem.
composer-schedule-past = O horário de envio já passou. Escolha outro horário.
composer-schedule-not-kept = Não foi possível agendar.
composer-schedule-not-kept-why = Não foi possível agendar: { $error }
composer-schedule-not-canceled = Não foi possível cancelar.
composer-schedule-not-canceled-why = Não foi possível cancelar: { $error }
composer-schedule-heading = Agendar uma mensagem
composer-schedule-edit-heading = Alterar o horário de envio
composer-schedule-note = O gasho-daemon envia a mensagem para esta sessão no horário que você escolher, mesmo com o Gasho fechado.
composer-schedule-time = Horário
composer-schedule-pick-later = Não é possível escolher um horário no passado.
composer-schedule-confirm = Confirmar
composer-schedule-not-changed = Não foi possível alterar o horário.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Turno { $turn } · { $heading }
composer-next-if-stopped = Se você parar sem responder, o primeiro prompt que você enviou será o próximo
composer-next-if-denied = Se você negar, o primeiro prompt que você enviou será o próximo
composer-write-instead = Escrever um prompt

## A permission request

composer-permission-heading = Solicitação de permissão
composer-permission-input = Entrada
composer-permission-allow = Permitir
composer-permission-always = Permitir sempre ({ $what })
composer-permission-always-tip = Permite de agora em diante sem perguntar: { $what }
composer-permission-deny = Negar
composer-permission-deny-claude = O Claude interrompe o trabalho e aguarda seu próximo prompt
composer-permission-deny-agent = Informa ao { $agent } que você negou, e o { $agent } responde a isso
composer-permission-old-daemon = Não é possível responder pelo Gasho porque o gasho-daemon deste servidor de trabalho é antigo demais. Responda no terminal ou no app oficial.

## A question

composer-question-from = Pergunta do { $agent }
composer-question-many = Escolha quantas quiser
composer-question-as-message = Não é possível responder a esta pergunta diretamente pelo Gasho. Quando você responder, a pergunta no terminal será fechada, e sua resposta será enviada ao Claude como a próxima mensagem.
composer-question-answered = { $answered } de { $total } respondidas
composer-question-sent = Enviado
composer-question-answer = Responder
composer-question-answer-all = Responda a todas as perguntas
composer-question-stop = Parar sem responder
composer-question-stop-claude = Interrompe o Claude sem responder. O Claude aguarda seu próximo prompt.
composer-question-stop-agent = Devolve a pergunta ao { $agent } sem resposta
composer-question-bubble = ✋ Pergunta

## A question to answer in the terminal

composer-terminal-badge = Responder no terminal
composer-terminal-expired = O tempo da pergunta se esgotou, então não é mais possível responder pelo Gasho. Responda no terminal.
composer-terminal-undelivered = Esta pergunta não chegou ao Gasho, então não é possível responder por aqui. Responda no terminal.
composer-terminal-unanswerable = Não é mais possível responder a esta pergunta pelo Gasho. Responda no terminal.
composer-terminal-attach = Execute este comando no servidor de trabalho para abrir o terminal desta sessão (Ctrl+] para sair).
composer-terminal-list = Execute este comando no servidor de trabalho para listar os terminais das sessões.
composer-terminal-pick = Encontre na lista o nome correspondente à pasta desta sessão ({ $folder }) e abra-o com { $command } (Ctrl+] para sair).
composer-terminal-pick-command = gasho-daemon attach <nome>
composer-open-official-app = Abrir no app oficial

## A plan to approve

composer-plan-heading = Aprovação do plano
composer-plan-question = O { $agent } fez um plano. Quer seguir com ele?
composer-plan-auto = Sim, no modo auto
composer-plan-edits = Sim, e aprovar cada edição
composer-plan-edits-tip = Pede permissão sempre que um arquivo é editado
composer-plan-revise = Dizer o que mudar
composer-plan-send = Enviar
composer-plan-stop = Parar
composer-plan-stop-tip = Interrompe o Claude sem aprovar o plano. O Claude aguarda seu próximo prompt.

## The work running in the background

composer-background-heading = Em execução em segundo plano
composer-background-show = Mostrar o que está em execução em segundo plano
composer-background-hide = Ocultar o que está em execução em segundo plano
composer-background-stop = Parar
composer-background-stop-tip = Interrompe o item na lista de tarefas do Claude Code. O Claude é avisado da interrupção.
composer-background-stop-all = Parar tudo
composer-background-stop-all-tip = Interrompe tudo o que está em execução em segundo plano
composer-background-stopping = Parando…

## A paused session coming back

composer-resuming = Retomando o { $agent }.
composer-not-resumed = Não foi possível retomar: { $error }
composer-resume-again = Tentar de novo
