# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Concluído
turns-state-ask = Pergunta
turns-state-wait = À espera
turns-state-working = A trabalhar
turns-state-progress = Em curso
turns-state-post = Publicação

## What the message box says while it is empty

turns-placeholder-reaction = Escreva o que a Reaction deve fazer e quando
turns-placeholder-next = Envie um prompt para continuar
turns-placeholder-next-number = Ao enviar, começa o turno { $turn } e passa para o mais recente
turns-placeholder-interrupt = Envie um prompt enquanto o agente trabalha
turns-placeholder-interrupt-number = O prompt junta-se ao trabalho do turno { $turn }
turns-placeholder-after-work = Prompt a enviar depois deste trabalho
turns-placeholder-after-work-number = Ao enviar, começa o turno { $turn } depois deste trabalho

## The button to the latest turn, over the message box

turns-latest = Voltar ao mais recente (turno { $turn })
turns-latest-working = A trabalhar no turno { $turn } · Ver
turns-latest-waiting = O turno { $turn } está à sua espera · Ver
turns-latest-ask = O turno { $turn } tem uma pergunta para si · Ver
turns-latest-done = O turno { $turn } está concluído · Ver

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count ->
    [one] { $count } anterior
   *[other] { $count } anteriores
}
turns-preview = Turno { $turn } · { $from } → { $to }
turns-preview-state = Turno { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Eu: { $prompt }

## The list of the turns

turns-list = Lista
turns-list-all = { $count ->
    [one] { $count } turno, mais recentes primeiro
   *[other] { $count } turnos, mais recentes primeiro
}
turns-list-found = { $count ->
    [one] { $count } turno
   *[other] { $count } turnos
}
turns-list-none = Nenhum turno correspondente
turns-list-gap = — Nada entre { $from } e { $to }

## A turn's page

turns-heading = Turno { $turn } · Eu
turns-heading-at = Turno { $turn } · Eu · { $time }
turns-heading-post = Turno { $turn } · { $name } correu · { $time }
turns-post-event = Evento: { $event }
turns-post-ran = { $name } correu
turns-answers-ask = Responde à pergunta do turno { $turn }
turns-answered-by = A sua resposta: “{ $prompt }” (turno { $turn })
turns-took = { $time } · { $minutes } min
turns-added = Adicionado
turns-added-at = Adicionado · recebido às { $time }
turns-stop-hook = Continuado pelo hook Stop
turns-steps-hidden = Não mostrado: { $said ->
    [one] { $said } mensagem intermédia
   *[other] { $said } mensagens intermédias
} e { $tools ->
    [one] { $tools } chamada de ferramenta
   *[other] { $tools } chamadas de ferramentas
}
turns-steps-show = Mostrar
turns-steps-hide = Ocultar

## A turn just sent, or under way

turns-sent-sending = A enviar…
turns-sent-starting = A começar o trabalho…
turns-working-tool = A trabalhar · chamada de ferramenta { $call }
turns-answer-comes = A resposta aparece aqui quando o trabalho terminar.
turns-waiting = À sua espera
turns-waiting-tip = Responda na caixa de mensagem

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Permitido: { $what }
turns-answer-always = Permitido a partir de agora: { $what }
turns-answer-deny = Recusado: { $what }
turns-answer-question = Pergunta respondida: { $what }
turns-answer-approve = Plano aprovado
turns-answer-revise = Alterações ao plano pedidas: { $what }

## Skills

turns-skill = Skill
turns-skill-started = Skill iniciada: { $skill }
turns-skills-used = Skills usadas
turns-skill-by-person = Escrita por si
turns-skill-by-claude = Usada pelo Claude
turns-skill-args = Argumentos
turns-skill-tools = { $count ->
    [one] { $count } chamada de ferramenta enquanto correu
   *[other] { $count } chamadas de ferramentas enquanto correu
}
turns-skill-using = A usar { $skill }
turns-skill-using-since = A usar { $skill } · desde as { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = A gerar
turns-reply-complete = Concluído
turns-reply-error = Erro
turns-reply-cancelled = Interrompido
turns-working-since = A trabalhar · desde as { $time }
turns-reply-haiku = Título escrito pelo Haiku
turns-reply-regenerate = Gerar novamente
turns-reply-not-regenerated = Não foi possível gerar novamente a resposta: { $error }
turns-reply-not-sent = Não foi possível enviar o prompt.
turns-reply-maybe-sent = O prompt pode não ter sido enviado. Se não estiver na conversa, tente novamente.
turns-cvp = CVP ({ $tier })
turns-cvp-account = O CVP está ativado nas definições da conta
turns-cvp-on = O CVP está ativado

## What the agent does while it works

turns-now = Neste momento
turns-awaiting-what = À espera de
turns-awaiting-then = Depois disso
turns-told = O que o agente escreveu
turns-activity-empty = Ainda sem atividade
turns-activity-waiting = Em espera
turns-activity-more = { $count ->
    [one] Mais { $count } etapa
   *[other] Mais { $count } etapas
}
turns-activity-less = Mostrar menos

## Its steps, and the tool calls in them

turns-steps = Etapas
turns-steps-done = { $done } de { $count } concluídas
turns-waiting-steps = Etapas
turns-waiting-steps-at = Etapa { $step } / { $steps }
turns-step-tools = { $count ->
    [one] { $count } chamada de ferramenta
   *[other] { $count } chamadas de ferramentas
}
turns-step-errors = { $count ->
    [one] { $count } erro
   *[other] { $count } erros
}
turns-step-running = Em execução
turns-step-success = Êxito
turns-step-error = Erro
turns-step-stopped = Parado
turns-step-no-result = Sem resultado
turns-step-said = Mensagem intermédia
turns-step-args = Argumentos
turns-step-no-args = (Nenhum)

## What runs in the background

turns-background = Em execução em segundo plano
turns-background-still = Ainda em execução
turns-task-monitor = Monitorização
turns-task-agent = Subagente
turns-task-workflow = Fluxo de trabalho
turns-task-shell = Shell
turns-task-since = há { $time }
turns-task-stop = Parar
turns-task-stopping = A parar…
turns-task-stop-tip = Termina a tarefa na lista de tarefas do Claude Code e informa o Claude
