# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Concluído
turns-state-ask = Pergunta
turns-state-wait = Aguardando
turns-state-working = Trabalhando
turns-state-progress = Em andamento
turns-state-post = Publicação

## What the message box says while it is empty

turns-placeholder-reaction = Escreva o que ela deve fazer e quando
turns-placeholder-next = Continue com outro prompt
turns-placeholder-next-number = Enviar inicia o turno { $turn } e leva você ao mais recente
turns-placeholder-interrupt = Envie um prompt durante o trabalho
turns-placeholder-interrupt-number = Enviar acrescenta ao trabalho do turno { $turn }
turns-placeholder-after-work = Prompt para enviar depois deste trabalho
turns-placeholder-after-work-number = Enviar inicia o turno { $turn } depois deste trabalho

## The button to the latest turn, over the message box

turns-latest = Voltar ao mais recente (turno { $turn })
turns-latest-working = Trabalhando no turno { $turn } · Ver
turns-latest-waiting = O turno { $turn } está aguardando você · Ver
turns-latest-ask = O turno { $turn } tem uma pergunta para você · Ver
turns-latest-done = O turno { $turn } foi concluído · Ver

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count ->
    [one] { $count } anterior
   *[other] { $count } anteriores
}
turns-preview = Turno { $turn } · { $from } → { $to }
turns-preview-state = Turno { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Você: { $prompt }

## The list of the turns

turns-list = Lista
turns-list-all = { $count ->
    [one] { $count } turno, do mais novo ao mais antigo
   *[other] { $count } turnos, do mais novo ao mais antigo
}
turns-list-found = { $count ->
    [one] { $count } turno
   *[other] { $count } turnos
}
turns-list-none = Nenhum turno corresponde
turns-list-gap = — Nada entre { $from } e { $to }

## A turn's page

turns-heading = Turno { $turn } · Você
turns-heading-at = Turno { $turn } · Você · { $time }
turns-heading-post = Turno { $turn } · Execução de { $name } · { $time }
turns-post-event = Evento: { $event }
turns-post-ran = Execução de { $name }
turns-answers-ask = Responde à pergunta do turno { $turn }
turns-answered-by = Sua resposta: “{ $prompt }” (turno { $turn })
turns-took = { $time } · { $minutes } min
turns-added = Adicionado
turns-added-at = Adicionado · recebido às { $time }
turns-stop-hook = Continuação pelo hook Stop
turns-steps-hidden = Ocultas: { $said ->
    [one] { $said } mensagem intermediária
   *[other] { $said } mensagens intermediárias
} e { $tools ->
    [one] { $tools } chamada de ferramenta
   *[other] { $tools } chamadas de ferramenta
}
turns-steps-show = Mostrar
turns-steps-hide = Ocultar

## A turn just sent, or under way

turns-sent-sending = Enviando…
turns-sent-starting = Iniciando o trabalho…
turns-working-tool = Trabalhando · chamada de ferramenta { $call }
turns-answer-comes = A resposta vai aparecer aqui quando o trabalho terminar.
turns-waiting = Aguardando você
turns-waiting-tip = Responda na caixa de mensagem

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Permitido: { $what }
turns-answer-always = Permitido de agora em diante: { $what }
turns-answer-deny = Negado: { $what }
turns-answer-question = Pergunta respondida: { $what }
turns-answer-approve = Plano aprovado
turns-answer-revise = Alterações no plano solicitadas: { $what }

## Skills

turns-skill = Skill
turns-skill-started = { $skill } iniciada
turns-skills-used = Skills usadas
turns-skill-by-person = Digitada por você
turns-skill-by-claude = Usada pelo Claude
turns-skill-args = Argumentos
turns-skill-tools = { $count ->
    [one] { $count } chamada de ferramenta durante a execução
   *[other] { $count } chamadas de ferramenta durante a execução
}
turns-skill-using = Usando { $skill }
turns-skill-using-since = Usando { $skill } · desde as { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Gerando
turns-reply-complete = Concluído
turns-reply-error = Erro
turns-reply-cancelled = Interrompido
turns-working-since = Trabalhando · desde as { $time }
turns-reply-haiku = Título escrito pelo Haiku
turns-reply-regenerate = Gerar de novo
turns-reply-not-regenerated = Não foi possível gerar a resposta de novo: { $error }
turns-reply-not-sent = Não foi possível enviar o prompt.
turns-reply-maybe-sent = Talvez o prompt não tenha sido enviado. Se ele não estiver na conversa, tente de novo.
turns-cvp = CVP ({ $tier })
turns-cvp-account = O CVP está ativado nas configurações da conta
turns-cvp-on = CVP ativado

## What the agent does while it works

turns-now = Agora
turns-awaiting-what = Aguardando
turns-awaiting-then = Depois disso
turns-told = O que ele escreveu
turns-activity-empty = Nada feito ainda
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
   *[other] { $count } chamadas de ferramenta
}
turns-step-errors = { $count ->
    [one] { $count } erro
   *[other] { $count } erros
}
turns-step-running = Em execução
turns-step-success = Sucesso
turns-step-error = Erro
turns-step-stopped = Interrompido
turns-step-no-result = Sem resultado
turns-step-said = Mensagem intermediária
turns-step-args = Argumentos
turns-step-no-args = (Nenhum)

## What runs in the background

turns-background = Em execução em segundo plano
turns-background-still = Ainda em execução
turns-task-monitor = Monitor
turns-task-agent = Subagente
turns-task-workflow = Fluxo de trabalho
turns-task-shell = Shell
turns-task-since = há { $time }
turns-task-stop = Parar
turns-task-stopping = Parando…
turns-task-stop-tip = Interrompe o item na lista de tarefas do Claude Code e avisa o Claude
