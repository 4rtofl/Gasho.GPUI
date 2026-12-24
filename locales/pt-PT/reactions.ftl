# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automatizações
reactions-automations-list = Todas as automatizações
reactions-automations-none = Não há automatizações. Para criar uma, peça-a numa sessão, por exemplo: “Quando um PR for revisto, executa /auto-review-triage.”
reactions-with-chrome = Com o Chrome
reactions-with-chrome-tip = As sessões iniciadas por ela têm o Claude in Chrome
reactions-draft = Rascunho (ainda não está decidido o que faz nem quando)
reactions-conditions = Condições: { $conditions }
reactions-folder-undecided = Ainda por decidir
reactions-prompt = Prompt
reactions-working-server = Corre em
reactions-last-run = Última vez
reactions-never-ran = Nunca

## The list of the Reactions

reactions-new = Nova Reaction
reactions-group-draft = Rascunhos
reactions-group-enabled = Ativas
reactions-group-paused = Em pausa
reactions-enabled = Ativa
reactions-paused = Em pausa
reactions-none-yet = Ainda não há Reactions
reactions-none-yet-how = Escolha um emoji e um nome para criar uma e, depois, decida na respetiva conversa o que ela faz e quando.
reactions-older-daemon = O gasho-daemon está desatualizado em { $names }, por isso as automatizações desses servidores não são mostradas aqui. Atualize-o para as ver como Reactions.

## A Reaction and its conversation

reactions-not-found = Não foi possível encontrar esta Reaction. Foi eliminada, ou o respetivo servidor de trabalho está offline.
reactions-chat-preparing = A preparar a conversa…
reactions-chat-failed = Não foi possível preparar a conversa.
reactions-offline = { $server } está offline. Quando voltar a estar ligado, pode continuar a conversa.
reactions-intro-draft = Decida nesta conversa o que a Reaction faz e quando. Por exemplo, escreva “Quando uma revisão pedir alterações num PR de 4rtofl/Gasho.Epic, executa /auto-review-triage na respetiva worktree.”
reactions-intro = Nesta conversa, pode mudar o evento, as condições e o prompt, ou pausar a Reaction. O que ela fez é publicado aqui sempre que corre.
reactions-pause = Pausar
reactions-resume = Retomar
reactions-resume-undecided = Pode ativá-la depois de decidir o que ela faz e quando
reactions-run-now = Executar agora
reactions-run-undecided = Pode executá-la depois de decidir o que ela faz e quando
reactions-run-needs-pr = Esta Reaction corre na worktree do ramo de um PR, por isso não pode ser executada agora sem um PR
reactions-run-needs-session = Esta Reaction corre na pasta da sessão que parou, por isso não pode ser executada agora sem essa sessão
reactions-edit = Mudar o nome e o emoji
reactions-delete-note = Também elimina a conversa.

## Its dialog

reactions-new-note = Escolha o emoji e o nome mostrados na barra lateral e na lista. Depois de criar a Reaction, decide na respetiva conversa o que ela faz e quando.
reactions-edit-note = Mude o emoji e o nome mostrados na barra lateral e na lista.
reactions-emoji = Emoji do ícone
reactions-no-emoji = Sem emoji (iniciais do nome)
reactions-create = Criar
reactions-creating = A criar…
reactions-name-empty = Introduza um nome.
reactions-name-long = Os nomes podem ter até { $max } caracteres.
reactions-name-taken = Este servidor de trabalho já tem uma Reaction com esse nome.
reactions-not-created = Não foi possível criar.
reactions-not-run = Não foi possível executar.

## What starts it (src/automation.rs)

reactions-when-review = Quando um PR de { $repo } é revisto
reactions-when-checks = Quando a CI termina num PR de { $repo }
reactions-when-comment-issue = Quando uma issue de { $repo } recebe um comentário
reactions-when-comment-pr = Quando um PR de { $repo } recebe um comentário
reactions-when-comment = Quando uma issue ou um PR de { $repo } recebe um comentário
reactions-when-review-request = Quando é pedida uma revisão num PR de { $repo }
reactions-when-days = Todas as semanas ({ $days }) às { $time }
reactions-when-every-day = Todos os dias às { $time }
reactions-when-stopped-question = Quando uma sessão para com uma pergunta
reactions-when-stopped-ended = Quando uma sessão termina o turno
reactions-when-stopped-either = Quando uma sessão para com uma pergunta ou termina o turno
reactions-when-stopped = Quando uma sessão para
reactions-when-unknown = Um acionador que esta versão do Gasho não consegue ler
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = A worktree do ramo do PR
reactions-folder-of-stopped = A pasta da sessão que parou

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = revisto por { $author }
reactions-if-approved = aprovado
reactions-if-changes-requested = alterações pedidas
reactions-if-commented = comentado
reactions-if-verdict = o veredito é { $state }
reactions-if-body = o texto contém “{ $body }”
reactions-if-success = verificações com êxito
reactions-if-failure = verificações com falha
reactions-if-result = o resultado é { $state }
reactions-if-comment-by = comentário de { $author }
reactions-requested-of = pedida a { $reviewer }
reactions-requested-of-me = pedida a si
reactions-pr-of = PR de { $author }
reactions-if-session-in = sessão em { $folder }
reactions-if-question = a pergunta contém “{ $body }”
reactions-if-last-reply = a última resposta contém “{ $body }”
reactions-if-question-or-reply = a pergunta ou a última resposta contém “{ $body }”

## The event that ran it

reactions-event-review = Revisão
reactions-event-checks = CI terminada
reactions-event-comment = Comentário
reactions-event-review-request = Pedido de revisão
reactions-event-question = Pergunta da sessão
reactions-event-turn-ended = Turno terminado
reactions-event-stopped = Sessão parada
reactions-event-schedule = Horário: { $time }
reactions-event-manual = Executada manualmente
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = aprovado
reactions-verdict-changes-requested = alterações pedidas
reactions-verdict-commented = comentado
reactions-result-success = êxito
reactions-result-failure = falha

## What came of a run

reactions-skipped-no-worktree = Ignorada porque não há worktree
reactions-skipped-daily-limit = Ignorada porque o limite diário foi atingido
reactions-not-started = Não foi possível iniciar
reactions-running = Em execução
reactions-no-reply = Sem texto de resposta
reactions-open-session = Abrir sessão
reactions-session-ended = Sessão terminada

## The records of the runs

reactions-history = Histórico
reactions-history-note = O que as Reactions fizeram sempre que correram
reactions-filter-automations = Filtrar por nome ou evento
reactions-filter = Filtrar por nome ou evento
reactions-runs = { $count ->
    [one] { $count } execução
   *[other] { $count } execuções
}
reactions-no-runs = Ainda não há execuções.
reactions-runs-shown = A mostrar { $shown } de { $total }
reactions-runs-more = Mostrar mais { $count }
reactions-column-time = Hora
reactions-column-automation = Automatização
reactions-column-event = Evento
reactions-column-result = Resultado
reactions-sort-none = Ordenar: ordem predefinida
reactions-sort-time = Ordenar: hora
reactions-sort-automation = Ordenar: automatização
reactions-sort-reaction = Ordenar: Reaction
reactions-name-deleted = { $name } (eliminada)
reactions-history-not-loaded = Não foi possível carregar o histórico.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Evento:{ " " }
reactions-post-skipped = Ignorada
reactions-post-done = Concluído
reactions-post-working = A trabalhar…
reactions-post-no-reply = Não há texto de resposta.
