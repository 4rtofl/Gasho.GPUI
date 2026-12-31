# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count ->
    [one] { $count } chamada de ferramenta
   *[other] { $count } chamadas de ferramentas
}
conversation-tool-input = Entrada
conversation-tool-result = { $count ->
    [one] Resultado ({ $count } caráter)
   *[other] Resultado ({ $count } caracteres)
}
conversation-tool-error = { $count ->
    [one] Erro ({ $count } caráter)
   *[other] Erro ({ $count } caracteres)
}
conversation-tool-result-label = Resultado
conversation-tool-no-result = (Ainda sem resultado)
conversation-tool-no-output = (Saída vazia)
conversation-tool-failed = Erro
conversation-tools-failed = { $count ->
    [one] { $count } erro
   *[other] { $count } erros
}
conversation-subagent = Subagente
conversation-copy = Copiar
conversation-copied = Copiado

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = O servidor de trabalho “{ $server }” está offline. O resto será carregado quando voltar a estar ligado.
conversation-not-loaded = Não foi possível carregar a conversa: { $error }
conversation-empty = Ainda não há mensagens
conversation-loading-older = A carregar as mensagens anteriores…

## Lines of the conversation

conversation-unreadable = Não é possível mostrar esta linha
conversation-interrupted = Interrompido
conversation-summarized = Conversa resumida
conversation-link-disabled = Link desativado por segurança

## What the person sent

conversation-sent = Mensagens que enviou
conversation-image = Imagem
conversation-pending-command = À espera de execução (quando o trabalho terminar)
conversation-pending-running = A executar…
conversation-pending-message = À espera de envio (quando o trabalho terminar)
conversation-pending-step = À espera de envio (depois da etapa atual)

## Files and images

conversation-press-to-show = { $name } (clicar para ver)
conversation-press-to-save = { $name } (clicar para guardar)
conversation-press-to-enlarge = { $name } (clicar para ampliar)
conversation-files-offline = O servidor de trabalho está offline, por isso não é possível guardar ficheiros.
conversation-media-offline = O servidor de trabalho está offline, por isso não é possível mostrar imagens nem vídeos.
conversation-media-files-offline = O servidor de trabalho está offline, por isso não é possível mostrar imagens e vídeos nem guardar ficheiros.
conversation-files-not-sent = Não foi possível enviar: { $error }
conversation-no-reason = (não foi registado nenhum motivo)
conversation-image-named = Imagem: { $name }
conversation-image-unsupported = { $name }: Não é possível mostrar este formato ({ $type })
conversation-image-missing = { $name }: Não é possível mostrar (o ficheiro pode ter sido eliminado ou movido)
conversation-type-unknown = tipo desconhecido

## An image over the whole window

conversation-viewer-previous = Anterior (←)
conversation-viewer-next = Seguinte (→)
conversation-viewer-unsupported = Não é possível mostrar este formato ({ $type })
conversation-viewer-missing = Não é possível mostrar (o ficheiro pode ter sido eliminado ou movido)
conversation-viewer-unreadable = Não foi possível ler a imagem. O ficheiro pode já não existir ou o servidor de trabalho pode não estar ligado.
conversation-viewer-scale = Zoom
conversation-viewer-fit = Ajustar
conversation-viewer-fit-tip = Voltar ao tamanho em que a imagem cabe inteira
conversation-subtasks = Trabalho atribuído
conversation-subtask-open = Abrir
conversation-subtask-stop = Parar
conversation-subtask-stopping = A parar…
conversation-subtask-stop-tip = Interrompe este trabalho. A conversa mantém-se e pode abri-la mais tarde
conversation-subtask-not-stopped = Não foi possível parar
conversation-subtask-full = Abrir em ecrã inteiro
conversation-subtasks-given = Tarefas delegadas: { $count }
conversation-subtask-working = A trabalhar
conversation-subtask-done = Concluído
conversation-subtask-stopped = Parado
conversation-subtask-unfinished = Não concluído
conversation-subtask-not-started = Não foi possível iniciar: { $error }
conversation-subtasks-used = Agentes com tarefas delegadas
conversation-subtasks-more = Mais { $count }
