# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automações
reactions-automations-list = Todas as automações
reactions-automations-none = Não há automações. Para criar uma, peça em uma sessão, por exemplo: “Quando um PR receber uma revisão, execute /auto-review-triage”.
reactions-with-chrome = Com o Chrome
reactions-with-chrome-tip = As sessões que ela inicia têm o Claude in Chrome
reactions-draft = Rascunho (ainda não foi definido o que ela faz nem quando)
reactions-conditions = Condições: { $conditions }
reactions-folder-undecided = Ainda não definida
reactions-prompt = Prompt
reactions-working-server = Roda em
reactions-last-run = Última vez
reactions-never-ran = Nunca

## The list of the Reactions

reactions-new = Nova Reaction
reactions-group-draft = Rascunhos
reactions-group-enabled = Em operação
reactions-group-paused = Em pausa
reactions-enabled = Em operação
reactions-paused = Em pausa
reactions-none-yet = Nenhuma Reaction ainda
reactions-none-yet-how = Escolha um emoji e um nome para criar uma e, depois, defina na conversa dela o que ela faz e quando.
reactions-older-daemon = O gasho-daemon está desatualizado em { $names }, então as automações de lá não aparecem aqui. Atualize-o para vê-las como Reactions.

## A Reaction and its conversation

reactions-not-found = Não foi possível encontrar esta Reaction. Ela foi excluída, ou o servidor de trabalho dela está offline.
reactions-chat-preparing = Preparando a conversa…
reactions-chat-failed = Não foi possível preparar a conversa.
reactions-offline = { $server } está offline. Quando a conexão voltar, você poderá continuar a conversa.
reactions-intro-draft = Defina nesta conversa o que ela faz e quando. Por exemplo, escreva: “Quando uma revisão solicitar alterações em um PR de 4rtofl/Gasho.Epic, execute /auto-review-triage na worktree dele”.
reactions-intro = Nesta conversa, você pode alterar o evento, as condições e o prompt dela, ou pausá-la. O que ela fez é publicado aqui a cada execução.
reactions-pause = Pausar
reactions-resume = Retomar
reactions-resume-undecided = Você poderá ativá-la quando estiver definido o que ela faz e quando
reactions-run-now = Executar agora
reactions-run-undecided = Você poderá executá-la quando estiver definido o que ela faz e quando
reactions-run-needs-pr = Esta Reaction roda na worktree do branch de um PR, então não pode ser executada agora sem um PR
reactions-run-needs-session = Esta Reaction roda na pasta da sessão que parou, então não pode ser executada agora sem essa sessão
reactions-edit = Alterar nome e emoji
reactions-delete-note = A conversa dela também é excluída.

## Its dialog

reactions-new-note = Escolha o emoji e o nome que aparecem na barra lateral e na lista. Depois de criá-la, você define na conversa dela o que ela faz e quando.
reactions-edit-note = Altere o emoji e o nome que aparecem na barra lateral e na lista.
reactions-emoji = Emoji do ícone
reactions-no-emoji = Sem emoji (as iniciais do nome)
reactions-create = Criar
reactions-creating = Criando…
reactions-name-empty = Digite um nome.
reactions-name-long = O nome pode ter até { $max } caracteres.
reactions-name-taken = Este servidor de trabalho já tem uma Reaction com esse nome.
reactions-not-created = Não foi possível criar.
reactions-not-run = Não foi possível executar.

## What starts it (src/automation.rs)

reactions-when-review = Quando um PR de { $repo } recebe uma revisão
reactions-when-checks = Quando a CI termina em um PR de { $repo }
reactions-when-comment-issue = Quando uma issue de { $repo } recebe um comentário
reactions-when-comment-pr = Quando um PR de { $repo } recebe um comentário
reactions-when-comment = Quando uma issue ou um PR de { $repo } recebe um comentário
reactions-when-review-request = Quando uma revisão é solicitada em um PR de { $repo }
reactions-when-days = Toda semana: { $days } às { $time }
reactions-when-every-day = Todo dia às { $time }
reactions-when-stopped-question = Quando uma sessão para com uma pergunta
reactions-when-stopped-ended = Quando uma sessão termina o turno
reactions-when-stopped-either = Quando uma sessão para com uma pergunta ou termina o turno
reactions-when-stopped = Quando uma sessão para
reactions-when-unknown = Um gatilho que esta versão do Gasho não consegue ler
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = A worktree do branch do PR
reactions-folder-of-stopped = A pasta da sessão que parou

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = revisão de { $author }
reactions-if-approved = aprovado
reactions-if-changes-requested = alterações solicitadas
reactions-if-commented = comentado
reactions-if-verdict = parecer: { $state }
reactions-if-body = texto contém “{ $body }”
reactions-if-success = verificações aprovadas
reactions-if-failure = verificações com falha
reactions-if-result = resultado: { $state }
reactions-if-comment-by = comentário de { $author }
reactions-requested-of = solicitada a { $reviewer }
reactions-requested-of-me = solicitada a você
reactions-pr-of = PR de { $author }
reactions-if-session-in = sessão em { $folder }
reactions-if-question = pergunta contém “{ $body }”
reactions-if-last-reply = última resposta contém “{ $body }”
reactions-if-question-or-reply = pergunta ou última resposta contém “{ $body }”

## The event that ran it

reactions-event-review = Revisão
reactions-event-checks = CI concluída
reactions-event-comment = Comentário
reactions-event-review-request = Solicitação de revisão
reactions-event-question = Pergunta da sessão
reactions-event-turn-ended = Turno concluído
reactions-event-stopped = Sessão parada
reactions-event-schedule = Agendamento: { $time }
reactions-event-manual = Execução manual
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = aprovado
reactions-verdict-changes-requested = alterações solicitadas
reactions-verdict-commented = comentado
reactions-result-success = sucesso
reactions-result-failure = falha

## What came of a run

reactions-skipped-no-worktree = Ignorada porque não há worktree
reactions-skipped-daily-limit = Ignorada porque o limite diário foi atingido
reactions-not-started = Não foi possível iniciar
reactions-running = Em execução
reactions-no-reply = Sem texto de resposta
reactions-open-session = Abrir sessão
reactions-session-ended = Sessão encerrada

## The records of the runs

reactions-history = Histórico
reactions-history-note = O que as Reactions fizeram a cada execução
reactions-filter-automations = Filtrar automações por nome ou evento
reactions-filter = Filtrar Reactions por nome ou evento
reactions-runs = { $count ->
    [one] { $count } execução
   *[other] { $count } execuções
}
reactions-no-runs = Nenhuma execução ainda.
reactions-runs-shown = Mostrando { $shown } de { $total }
reactions-runs-more = Mostrar mais { $count }
reactions-column-time = Horário
reactions-column-automation = Automação
reactions-column-event = Evento
reactions-column-result = Resultado
reactions-sort-none = Ordenar: ordem padrão
reactions-sort-time = Ordenar: horário
reactions-sort-automation = Ordenar: automação
reactions-sort-reaction = Ordenar: Reaction
reactions-name-deleted = { $name } (excluída)
reactions-history-not-loaded = Não foi possível carregar o histórico.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Evento:{ " " }
reactions-post-skipped = Ignorada
reactions-post-done = Concluída
reactions-post-working = Trabalhando…
reactions-post-no-reply = Não há texto de resposta.
