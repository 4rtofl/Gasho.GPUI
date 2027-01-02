# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orquestração

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Esta sessão se torna o orquestrador: ela atribui trabalho a sessões de outros agentes e modelos e reúne os resultados.
orchestration-commander-model = Modelo do orquestrador
orchestration-launch = Iniciar com orquestração…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } do { $agent }
orchestration-limit-of-account = { $limit } do { $agent } ({ $account })
orchestration-limit-of-model = Limite de uso ({ $model })
orchestration-reached = { $limit } atingido.
orchestration-used = { $limit }: { $percent }% usado.
orchestration-near = { $limit } quase atingido.
orchestration-as-reached = { $limit } atingido
orchestration-as-used = { $limit }: { $percent }% usado
orchestration-as-near = { $limit } quase atingido
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }O limite já foi reiniciado.
orchestration-stays-once-usable = Você poderá continuar nesta conversa quando o modelo voltar a ficar disponível
orchestration-stays-after-reset = Você poderá continuar nesta conversa depois que o limite for reiniciado
orchestration-stays = Você pode continuar nesta mesma conversa
orchestration-not-switched = “Não trocar”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Transferência do orquestrador
orchestration-handoff-about = “Transferir” faz do modelo escolhido o novo orquestrador. Ele recebe o andamento das etapas e o trabalho em execução e dá continuidade. Esta conversa é mantida.
orchestration-handoff-none = Nenhum modelo pode assumir o trabalho agora: todos estão indisponíveis ou com pouco uso restante. Esta conversa é mantida.
orchestration-handoff-best = Recomendado
orchestration-handoff-keep = Não trocar
orchestration-handoff-go = Transferir
orchestration-handoff-going = Transferindo…
orchestration-handoff-failed = Algo deu errado. Tente de novo.
orchestration-handoff-notice = Transferência de “{ $session }”: { $says }
orchestration-rerouted = Modelo trocado de { $from } para { $to }
orchestration-trust = Confiança na pasta
orchestration-trust-asks = Confiar nesta pasta e iniciar “{ $name }”?
orchestration-trust-about = Se você confiar nela, o Claude Code poderá ler e gravar os arquivos desta pasta e executar comandos. As configurações e os hooks da pasta podem ser executados sem perguntar a você. O Claude Code guarda sua escolha e não vai perguntar de novo.
orchestration-trust-changed = Os avisos do Claude Code mudaram, então a pasta ainda não é confiável. Confira os novos avisos e responda de novo.
orchestration-trust-refusing = “Não confiar”: a tarefa não é iniciada e o orquestrador fica sabendo
orchestration-trust-refuse = Não confiar
orchestration-trust-go = Confiar e iniciar
orchestration-trust-going = Iniciando…
orchestration-trust-notice = Confiança na pasta de “{ $name }”: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = O { $agent } não está instalado
orchestration-logged-out = Sem login no { $agent }
orchestration-untold = Não foi possível verificar o estado do { $agent }
orchestration-no-account = Esta conexão de API não existe

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } papel · { $changed }
   *[other] { $count } papéis · { $changed }
}
orchestration-value-built-in = padrões integrados
orchestration-value-changed = com alterações
orchestration-needs-update = Requer uma atualização
orchestration-old-hub = É preciso um servidor Gasho (gasho-hub) que consiga salvar estas configurações. Atualize o gasho-hub para alterá-las aqui.
orchestration-old-daemon = Nenhum servidor de trabalho tem um gasho-daemon compatível com estas configurações. Atualize o gasho-daemon para alterá-las aqui.
orchestration-not-saved-yet = O que aparece aqui ainda não foi salvo. Seus outros dispositivos e o gasho-daemon continuam usando as configurações anteriores.
orchestration-not-kept = Não foi possível salvar: { $why }
orchestration-discard = Descartar alterações
orchestration-save-again = Salvar de novo
orchestration-reset = Restaurar padrão
orchestration-reset-ask = Limpar todas as configurações de orquestração e voltar aos padrões integrados? Os papéis que você adicionou e os pontos fortes que você editou também serão apagados.
orchestration-reset-confirm = Voltar aos padrões integrados

## Its orchestrator

orchestration-commander = Orquestrador
orchestration-commander-about = O modelo que já vem escolhido quando você ativa “Orquestração” ao iniciar uma sessão
orchestration-commander-none = Não definido (escolher ao iniciar a sessão)
orchestration-own-model = Modelo padrão
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (conexão de API)
orchestration-api-of = Conexão de API para o { $agent }

## Its roles

orchestration-roles = Modelos para cada papel
orchestration-roles-about = Os papéis do trabalho que o orquestrador atribui. De cima para baixo, o primeiro candidato que puder ser usado assume o papel. Igual em todos os dispositivos.
orchestration-role = Papel
orchestration-role-model = Modelo
orchestration-role-and-model = Papel e modelo
orchestration-role-own = Personalizado
orchestration-role-changed = Alterado
orchestration-role-no-model = Nenhum modelo disponível agora
orchestration-role-others = e mais { $count }
orchestration-passed = { $model }: { $why }
orchestration-unread = O gasho-daemon lê a lista de modelos do { $agent } quando atribui trabalho a ele pela primeira vez
orchestration-unread-short = Ainda não se sabe se pode ser usado
orchestration-role-reset = Restaurar este papel
orchestration-role-delete = Excluir este papel
orchestration-candidate-add = Adicionar um modelo…
orchestration-candidate-remove = Remover dos candidatos
orchestration-role-new = Adicionar um papel
orchestration-role-new-name = Nome do papel (exemplo: Tradução)
orchestration-role-new-model = Modelo…
orchestration-role-new-add = Adicionar
orchestration-role-no-name = Digite um nome para o papel.
orchestration-role-there = “{ $name }” já existe.
orchestration-role-pick-model = Escolha um modelo para o papel.
orchestration-role-too-many = Você pode alterar ou adicionar até { $max } papéis no total.

## The Effort of a role

orchestration-effort-recommended = Recomendado
orchestration-effort-recommended-of = Recomendado ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Fixo
orchestration-effort-as-role = Igual ao do papel
orchestration-effort-fixed-about = Roda neste nível, seja qual for a decisão do orquestrador, ou em um nível próximo se o modelo não o tiver.
orchestration-effort-about = O orquestrador decide de acordo com a dificuldade do trabalho.
orchestration-effort-usual-about = Normalmente, { $usual }. O orquestrador pode mudar o nível de acordo com o trabalho.
orchestration-effort-range-about = Normalmente, { $usual }; para trabalhos difíceis, { $hard }. O orquestrador pode mudar o nível.

## What the models are good at

orchestration-models = Pontos fortes dos modelos
orchestration-models-about = O orquestrador consulta esses pontos ao escolher um modelo para o trabalho. Igual em todos os dispositivos.
orchestration-models-others = Outros modelos ({ $count })
orchestration-models-none = Nada escrito ainda
orchestration-tags = Pontos fortes (separados por vírgulas)
orchestration-tags-example = Exemplo: rápido, pesquisa
orchestration-tags-too-many = Você pode digitar até { $max } pontos fortes.
orchestration-tag-too-long = Cada ponto forte pode ter até { $max } caracteres.
orchestration-note = Notas
orchestration-note-example = Exemplo: bom em revisar Rust
orchestration-model-reset = Restaurar padrão
orchestration-model-clear = Limpar

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Quando resta pouco uso
orchestration-limits-about = Quanto de um limite pode ser usado antes que o trabalho passe para outro modelo, para que ele não pare. O trabalho atribuído troca de modelo automaticamente; no caso do orquestrador, você é consultado antes. Igual em todos os dispositivos.
orchestration-limits-worker = Trabalho atribuído
orchestration-limits-worker-about = Quando esta porcentagem é atingida, o trabalho passa automaticamente para o próximo candidato do papel
orchestration-limits-commander-about = Quando esta porcentagem é atingida, a conversa pergunta se você quer transferir o trabalho para outro modelo
orchestration-limits-default = { $share }% (padrão)
