# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orquestração

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Esta sessão passa a ser o orquestrador: atribui trabalho a sessões de outros agentes e modelos e reúne os resultados.
orchestration-commander-model = Modelo do orquestrador
orchestration-launch = Iniciar com orquestração…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } do { $agent }
orchestration-limit-of-account = { $limit } do { $agent } ({ $account })
orchestration-limit-of-model = Limite de utilização ({ $model })
orchestration-reached = { $limit } atingido.
orchestration-used = { $limit }: { $percent }% utilizado.
orchestration-near = { $limit } quase atingido.
orchestration-as-reached = { $limit } atingido
orchestration-as-used = { $limit }: { $percent }% utilizado
orchestration-as-near = { $limit } quase atingido
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }O limite já foi renovado.
orchestration-stays-once-usable = Pode continuar nesta conversa quando o modelo voltar a estar disponível
orchestration-stays-after-reset = Pode continuar nesta conversa depois de o limite ser renovado
orchestration-stays = Pode continuar nesta mesma conversa
orchestration-not-switched = “Não mudar”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Transferência do orquestrador
orchestration-handoff-about = “Transferir” faz do modelo que escolher o novo orquestrador. Este recebe o progresso das etapas e o trabalho em curso, e continua. Esta conversa mantém-se.
orchestration-handoff-none = Neste momento, nenhum modelo pode assumir o trabalho: estão todos indisponíveis ou com pouca utilização restante. Esta conversa mantém-se.
orchestration-handoff-best = Recomendado
orchestration-handoff-keep = Não mudar
orchestration-handoff-go = Transferir
orchestration-handoff-going = A transferir…
orchestration-handoff-failed = Algo correu mal. Tente novamente.
orchestration-handoff-notice = Transferência de “{ $session }”: { $says }
orchestration-rerouted = Modelo alterado de { $from } para { $to }
orchestration-trust = Confiança na pasta
orchestration-trust-asks = Confiar nesta pasta e iniciar “{ $name }”?
orchestration-trust-about = Se confiar nela, o Claude Code pode ler e escrever os ficheiros desta pasta e executar comandos. As definições e os hooks da pasta podem ser executados sem lhe perguntar. O Claude Code memoriza a escolha e não volta a perguntar.
orchestration-trust-changed = Os avisos do Claude Code mudaram, por isso a pasta ainda não é de confiança. Veja os novos avisos e responda novamente.
orchestration-trust-refusing = “Não confiar”: a tarefa não é iniciada e o orquestrador é informado
orchestration-trust-refuse = Não confiar
orchestration-trust-go = Confiar e iniciar
orchestration-trust-going = A iniciar…
orchestration-trust-notice = Confiança na pasta de “{ $name }”: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = O { $agent } não está instalado
orchestration-logged-out = Sem login no { $agent }
orchestration-untold = Não foi possível verificar o estado do { $agent }
orchestration-no-account = Esta ligação API não existe

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } papel · { $changed }
   *[other] { $count } papéis · { $changed }
}
orchestration-value-built-in = predefinições integradas
orchestration-value-changed = com alterações
orchestration-needs-update = Requer uma atualização
orchestration-old-hub = É necessário um servidor Gasho (gasho-hub) que consiga guardar estas definições. Atualize o gasho-hub para as alterar aqui.
orchestration-old-daemon = Nenhum servidor de trabalho tem um gasho-daemon compatível com estas definições. Atualize o gasho-daemon para as alterar aqui.
orchestration-not-saved-yet = O que é mostrado aqui ainda não foi guardado. Os seus outros dispositivos e o gasho-daemon continuam a usar as definições anteriores.
orchestration-not-kept = Não foi possível guardar: { $why }
orchestration-discard = Rejeitar alterações
orchestration-save-again = Guardar novamente
orchestration-reset = Repor predefinições
orchestration-reset-ask = Apagar todas as definições de orquestração e voltar às predefinições integradas? Os papéis que adicionou e os pontos fortes que editou também são apagados.
orchestration-reset-confirm = Voltar às predefinições integradas

## Its orchestrator

orchestration-commander = Orquestrador
orchestration-commander-about = O modelo que aparece escolhido quando ativa “Orquestração” ao iniciar uma nova sessão
orchestration-commander-none = Não definido (escolher ao iniciar uma nova sessão)
orchestration-own-model = Modelo predefinido
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (ligação API)
orchestration-api-of = Ligação API para o { $agent }

## Its roles

orchestration-roles = Modelos para cada papel
orchestration-roles-about = Os papéis do trabalho que o orquestrador atribui. De cima para baixo, o primeiro candidato que puder ser usado assume o papel. Igual em todos os dispositivos.
orchestration-role = Papel
orchestration-role-model = Modelo
orchestration-role-and-model = Papel e modelo
orchestration-role-own = Personalizado
orchestration-role-changed = Alterado
orchestration-role-no-model = Nenhum modelo disponível neste momento
orchestration-role-others = e mais { $count }
orchestration-passed = { $model }: { $why }
orchestration-unread = O gasho-daemon lê a lista de modelos do { $agent } quando lhe atribui trabalho pela primeira vez
orchestration-unread-short = Ainda não se sabe se pode ser usado
orchestration-role-reset = Repor este papel
orchestration-role-delete = Eliminar este papel
orchestration-candidate-add = Adicionar um modelo…
orchestration-candidate-remove = Remover dos candidatos
orchestration-role-new = Adicionar um papel
orchestration-role-new-name = Nome do papel (exemplo: Tradução)
orchestration-role-new-model = Modelo…
orchestration-role-new-add = Adicionar
orchestration-role-no-name = Introduza um nome para o papel.
orchestration-role-there = “{ $name }” já existe.
orchestration-role-pick-model = Escolha um modelo para o papel.
orchestration-role-too-many = Pode alterar ou adicionar até { $max } papéis no total.

## The Effort of a role

orchestration-effort-recommended = Recomendado
orchestration-effort-recommended-of = Recomendado ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Fixo
orchestration-effort-as-role = Igual ao do papel
orchestration-effort-fixed-about = O trabalho é executado neste nível, seja qual for a decisão do orquestrador, ou num nível próximo, se o modelo não o tiver.
orchestration-effort-about = O orquestrador decide de acordo com a dificuldade do trabalho.
orchestration-effort-usual-about = Normalmente, { $usual }. O orquestrador pode mudar o nível de acordo com o trabalho.
orchestration-effort-range-about = Normalmente, { $usual }; para trabalhos difíceis, { $hard }. O orquestrador pode mudar o nível.

## What the models are good at

orchestration-models = Pontos fortes dos modelos
orchestration-models-about = O orquestrador consulta estes pontos ao escolher um modelo para o trabalho. Igual em todos os dispositivos.
orchestration-models-others = Outros modelos ({ $count })
orchestration-models-none = Ainda não há nada escrito
orchestration-tags = Pontos fortes (separados por vírgulas)
orchestration-tags-example = Exemplo: rápido, pesquisa
orchestration-tags-too-many = Pode introduzir até { $max } pontos fortes.
orchestration-tag-too-long = Cada ponto forte pode ter até { $max } caracteres.
orchestration-note = Notas
orchestration-note-example = Exemplo: bom a rever Rust
orchestration-model-reset = Repor predefinição
orchestration-model-clear = Apagar

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Quando resta pouca utilização
orchestration-limits-about = Que parte de um limite pode ser utilizada antes de o trabalho passar para outro modelo, para que não pare. O trabalho atribuído muda de modelo automaticamente; no caso do orquestrador, é-lhe perguntado primeiro. Igual em todos os dispositivos.
orchestration-limits-worker = Trabalho atribuído
orchestration-limits-worker-about = Quando esta percentagem é atingida, o trabalho passa automaticamente para o candidato seguinte do papel
orchestration-limits-commander-about = Quando esta percentagem é atingida, é-lhe perguntado na conversa se quer transferir o trabalho para outro modelo
orchestration-limits-default = { $share }% (predefinição)
