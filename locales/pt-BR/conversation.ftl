# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count ->
    [one] { $count } chamada de ferramenta
   *[other] { $count } chamadas de ferramenta
}
conversation-tool-input = Entrada
conversation-tool-result = { $count ->
    [one] Resultado ({ $count } caractere)
   *[other] Resultado ({ $count } caracteres)
}
conversation-tool-error = { $count ->
    [one] Erro ({ $count } caractere)
   *[other] Erro ({ $count } caracteres)
}
conversation-tool-result-label = Resultado
conversation-tool-no-result = (Nenhum ainda)
conversation-tool-no-output = (Sem saída)
conversation-tool-failed = Erro
conversation-tools-failed = { $count ->
    [one] { $count } erro
   *[other] { $count } erros
}
conversation-subagent = Subagente
conversation-copy = Copiar
conversation-copied = Copiado

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = O servidor de trabalho “{ $server }” está offline. O restante será carregado quando ele se conectar.
conversation-not-loaded = Não foi possível carregar a conversa: { $error }
conversation-empty = Nenhuma mensagem ainda
conversation-loading-older = Carregando mensagens anteriores…

## Lines of the conversation

conversation-unreadable = Não é possível mostrar esta linha
conversation-interrupted = Interrompido
conversation-summarized = Conversa resumida
conversation-link-disabled = Link desativado por segurança

## What the person sent

conversation-sent = Mensagens que você enviou
conversation-image = Imagem
conversation-pending-command = Na fila para execução (quando o trabalho terminar)
conversation-pending-running = Executando…
conversation-pending-message = Na fila para envio (quando o trabalho terminar)
conversation-pending-step = Na fila para envio (depois da etapa atual)

## Files and images

conversation-press-to-show = { $name } (clique para ver)
conversation-press-to-save = { $name } (clique para salvar)
conversation-press-to-enlarge = { $name } (clique para ampliar)
conversation-files-offline = O servidor de trabalho está offline, então não é possível salvar arquivos.
conversation-media-offline = O servidor de trabalho está offline, então não é possível mostrar imagens e vídeos.
conversation-media-files-offline = O servidor de trabalho está offline, então não é possível mostrar imagens e vídeos nem salvar arquivos.
conversation-files-not-sent = Não foi possível enviar: { $error }
conversation-no-reason = (nenhum motivo foi registrado)
conversation-image-named = Imagem: { $name }
conversation-image-unsupported = { $name }: não é possível mostrar este formato ({ $type })
conversation-image-missing = { $name }: não é possível mostrar (o arquivo pode ter sido excluído ou movido)
conversation-type-unknown = tipo desconhecido

## An image over the whole window

conversation-viewer-previous = Anterior (←)
conversation-viewer-next = Próxima (→)
conversation-viewer-unsupported = Não é possível mostrar este formato ({ $type })
conversation-viewer-missing = Não é possível mostrar (o arquivo pode ter sido excluído ou movido)
conversation-viewer-unreadable = Não foi possível ler a imagem. O arquivo pode não existir mais, ou o servidor de trabalho pode não estar conectado.
conversation-viewer-scale = Zoom
conversation-viewer-fit = Ajustar
conversation-viewer-fit-tip = Ajustar para mostrar a imagem inteira
conversation-subtasks = Trabalho atribuído
conversation-subtask-open = Abrir
conversation-subtask-stop = Parar
conversation-subtask-stopping = Parando…
conversation-subtask-stop-tip = Interrompe este trabalho. A conversa continua salva e você pode abri-la depois
conversation-subtask-not-stopped = Não foi possível parar
conversation-subtask-full = Abrir em tela cheia
conversation-subtasks-given = Tarefas delegadas: { $count }
conversation-subtask-working = Trabalhando
conversation-subtask-done = Concluída
conversation-subtask-stopped = Parado
conversation-subtask-unfinished = Não concluído
conversation-subtask-not-started = Não foi possível iniciar: { $error }
conversation-subtasks-used = Agentes com tarefas delegadas
conversation-subtasks-more = Mais { $count }
