# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Predefinição ({ $model })
composer-model-default-note = Modelo predefinido (recomendado) do Claude Code
composer-model-opus-note = Para trabalhos complexos e tarefas do dia a dia
composer-model-fable-note = Para os problemas mais difíceis
composer-model-sonnet-note = Eficiente em tarefas simples
composer-model-haiku-note = As respostas mais rápidas a perguntas curtas
composer-model-now = Modelo atual
composer-model-api-note = O modelo da ligação API (não pode ser alterado)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Outros modelos
composer-switches-on-send = Muda ao enviar
composer-switches-on-send-simplify = Muda ao enviar (Simplificar respostas: sim)
composer-switches-on-send-to = Muda para { $names } ao enviar
composer-effort-low = Dá prioridade à rapidez
composer-effort-medium = Normal
composer-effort-high = Pensa com cuidado
composer-effort-xhigh = Pensa com ainda mais cuidado
composer-effort-max = Pensa com o máximo cuidado
composer-effort-and-ultracode = Effort e Ultracode
composer-tools-heading = Ferramentas
composer-tools-both = Ultracode e Fast
composer-tools-simplify = Simplificar respostas
composer-tools-simplify-on = Simplificar respostas (sim)
composer-tools-goal = Objetivo
composer-tools-goal-about = Transforma a próxima mensagem no objetivo

## The message box

composer-placeholder = Escreva um prompt para o agente…
composer-chat-placeholder = Escreva uma mensagem…
composer-read-only = Não é possível escrever nesta sessão a partir do Gasho
composer-shell = Shell
composer-shell-tip = O texto que começa por “!” é executado como um comando da shell, no modo shell do Claude Code
composer-send = Enviar
composer-send-run = Executar
composer-send-schedule = Agendar
composer-send-stop = Parar (Esc)
composer-session-starting = À espera de que a sessão comece…
composer-session-ended = Esta sessão terminou

## The line under the message box

composer-hint-send = { $keys } para enviar
composer-hint-run = { $keys } para executar o comando da shell
composer-hint-break = { $keys } para mudar de linha
composer-hint-not-started-here = Esta sessão não foi iniciada a partir do Gasho, por isso não pode escrever nela
composer-too-long = A mensagem é demasiado longa. Use, no máximo, 20{ "\u00A0" }000 caracteres.
composer-waiting-to-send = { $count ->
    [one] { $count } mensagem por enviar. Vai ser enviada quando o trabalho terminar.
   *[other] { $count } mensagens por enviar. Vão ser enviadas por ordem quando o trabalho terminar.
}
composer-waiting-elsewhere = Não é possível responder a este pedido a partir do Gasho. Responda no terminal ou na app oficial.
composer-unsent = A ligação foi perdida, por isso o último prompt pode não ter chegado.
composer-unsent-put-back = Voltar a colocar na caixa de mensagem
composer-unsent-put-back-of = { $count ->
    [one] Voltar a colocar na caixa de mensagem (resta { $count })
   *[other] Voltar a colocar na caixa de mensagem (restam { $count })
}
composer-session-no-model = Não é possível mudar de modelo nesta sessão.
composer-session-no-effort = Não é possível alterar o Effort nesta sessão.
composer-session-no-ultracode = Não é possível usar o Ultracode nesta sessão.
composer-session-no-fast = Não é possível usar o Fast nesta sessão.
composer-model-no-model = Não é possível mudar de modelo com o modelo atual.
composer-model-no-effort = Não é possível alterar o Effort com o modelo atual.
composer-model-no-ultracode = Não é possível usar o Ultracode com o modelo atual.
composer-model-no-fast = Não é possível usar o Fast com o modelo atual.

## Attachments (src/attachment.rs)

composer-attach = Anexar ficheiros
composer-plus-tip = Anexar ficheiros e outras opções
composer-drop = Largar para anexar
composer-attach-not-to-shell = Não é possível anexar ficheiros a um comando da shell
composer-attach-shell = Não é possível anexar ficheiros a um comando da shell.
composer-attach-shell-remove = Não é possível anexar ficheiros a um comando da shell. Remova os anexos.
composer-attach-too-many = { $count ->
    [one] Só pode anexar { $count } ficheiro
   *[other] Pode anexar até { $count } ficheiros
}
composer-attach-too-large = { $name } tem mais de { $size } MB
composer-attach-too-large-together = Os anexos podem ter até { $size } MB no total
composer-attach-too-large-to-send = Os anexos podem ter até { $size } MB no total.
composer-attach-unreadable = Não foi possível ler { $name }: { $error }
composer-attach-folder = Não é possível anexar { $name } porque é uma pasta
composer-attach-not-a-file = Não é possível anexar { $name } porque não é um ficheiro normal
composer-attach-problems = { $first } (e mais { $count })

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] { $count } prompt enviado
   *[other] { $count } prompts enviados
}
composer-waiting-cancel = Cancelar
composer-waiting-sending = A enviar…
composer-waiting-until-done = Vai ser enviado quando o trabalho terminar
composer-waiting-until-done-turn = Vai ser enviado quando o trabalho terminar · passa a ser o turno { $turn }
composer-waiting-for-step = Vai chegar depois da etapa atual · não pode ser cancelado
composer-waiting-until-step = Vai chegar depois da etapa atual
composer-waiting-for-answer = Vai chegar quando responder ao pedido
composer-waiting-to-join = Vai juntar-se ao trabalho do prompt anterior

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Agendar uma mensagem
composer-schedule-at = { $date }, às { $hour }:{ $minute }
composer-schedule-sending = Envio agendado: { $time } ({ $left })
composer-schedule-soon = dentro de instantes
composer-schedule-in-minutes = daqui a { $count } min
composer-schedule-in-hours = daqui a { $count } h
composer-schedule-in-hours-minutes = daqui a { $hours } h { $minutes } min
composer-schedule-in-days = { $count ->
    [one] daqui a { $count } dia
   *[other] daqui a { $count } dias
}
composer-schedule-in-days-hours = { $days ->
    [one] daqui a { $days } dia e { $hours } h
   *[other] daqui a { $days } dias e { $hours } h
}
composer-schedule-sends-note = { $sending }. A mensagem é enviada mesmo com este ecrã fechado.
composer-schedule-failed = O envio agendado falhou: { $time }
composer-schedule-change = Alterar
composer-schedule-cancel = Cancelar
composer-schedule-dismiss = Ignorar
composer-schedule-no-files = Não é possível agendar uma mensagem com anexos. Remova-os ou não agende a mensagem.
composer-schedule-no-goal = Não é possível agendar um objetivo. Desative Objetivo ou não agende a mensagem.
composer-schedule-past = A hora de envio já passou. Escolha outra hora.
composer-schedule-not-kept = Não foi possível agendar.
composer-schedule-not-canceled = Não foi possível cancelar.
composer-schedule-heading = Agendar uma mensagem
composer-schedule-edit-heading = Alterar a data e a hora de envio
composer-schedule-time = Hora
composer-schedule-pick-later = Não é possível escolher uma hora no passado.
composer-schedule-confirm = Confirmar
composer-schedule-not-changed = Não foi possível alterar a hora.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Turno { $turn } · { $heading }
composer-next-if-stopped = Se parar sem responder, segue-se o primeiro prompt que enviou
composer-next-if-denied = Se recusar, segue-se o primeiro prompt que enviou

## A permission request

composer-permission-heading = Pedido de permissão
composer-permission-input = Entrada
composer-permission-allow = Permitir
composer-permission-always = Permitir sempre ({ $what })
composer-permission-always-tip = A partir de agora, permite sem perguntar: { $what }
composer-permission-deny = Recusar
composer-permission-deny-claude = O Claude para de trabalhar e espera pelo próximo prompt
composer-permission-deny-agent = Informa o { $agent } de que recusou, e o { $agent } responde em função disso
composer-permission-old-daemon = Não é possível responder a partir do Gasho porque o gasho-daemon deste servidor de trabalho é demasiado antigo. Responda no terminal ou na app oficial.

## A question

composer-question-from = Pergunta do { $agent }
composer-question-many = Escolha as que quiser
composer-question-as-message = Não é possível responder a esta pergunta diretamente a partir do Gasho. Quando responder, a pergunta no terminal é fechada e a resposta é enviada ao Claude como a mensagem seguinte.
composer-question-answered = { $answered } de { $total } respondidas
composer-question-sent = Enviado
composer-question-answer = Responder
composer-question-answer-all = Responda a todas as perguntas
composer-question-stop = Parar sem responder
composer-question-stop-claude = Interrompe o Claude sem responder. O Claude espera pelo próximo prompt.
composer-question-stop-agent = Devolve a pergunta ao { $agent } sem resposta
composer-question-bubble = ✋ Pergunta

## A question to answer in the terminal

composer-terminal-badge = Responder no terminal
composer-terminal-expired = O tempo da pergunta esgotou-se, por isso já não é possível responder a partir do Gasho. Responda no terminal.
composer-terminal-undelivered = Esta pergunta não chegou ao Gasho, por isso não é possível responder aqui. Responda no terminal.
composer-terminal-unanswerable = Já não é possível responder a esta pergunta a partir do Gasho. Responda no terminal.
composer-terminal-attach = Execute este comando no servidor de trabalho para abrir o terminal desta sessão (Ctrl+] para sair).
composer-terminal-list = Execute este comando no servidor de trabalho para listar os terminais das sessões.
composer-terminal-pick = Encontre na lista o nome correspondente à pasta desta sessão ({ $folder }) e abra-o com { $command } (Ctrl+] para sair).
composer-terminal-pick-command = gasho-daemon attach <nome>
composer-open-official-app = Abrir na app oficial

## A plan to approve

composer-plan-heading = Aprovação do plano
composer-plan-question = O { $agent } fez um plano. Avançar com ele?
composer-plan-auto = Sim, no modo auto
composer-plan-edits = Sim, e aprovar cada edição
composer-plan-edits-tip = Pede permissão sempre que um ficheiro é editado
composer-plan-revise = Dizer o que mudar
composer-plan-send = Enviar
composer-plan-stop = Parar
composer-plan-stop-tip = Interrompe o Claude sem aprovar o plano. O Claude espera pelo próximo prompt.

## The work running in the background

composer-background-heading = Em execução em segundo plano
composer-background-show = Mostrar o que está em execução em segundo plano
composer-background-hide = Ocultar o que está em execução em segundo plano
composer-background-stop = Parar
composer-background-stop-tip = Termina a tarefa na lista de tarefas do Claude Code. O Claude é informado de que foi parada.
composer-background-stop-all = Parar tudo
composer-background-stop-all-tip = Termina tudo o que está em execução em segundo plano
composer-background-stopping = A parar…

## A paused session coming back

composer-resuming = A retomar o { $agent }.
composer-not-resumed = Não foi possível retomar: { $error }
composer-resume-again = Tentar novamente
