# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Abrir IntegratedBrowser
browser-close = Fechar IntegratedBrowser
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = Abrir IntegratedBrowser (o { $agent } tem o controlo)

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Novo separador
browser-close-tab = Fechar separador
browser-widen = Expandir sobre a conversa
browser-put-beside = Voltar a pôr ao lado da conversa
browser-go-forward = Avançar
browser-stop-loading = Parar
browser-more-actions = Mais
browser-address-hint = URL ou número da porta

## The menu

browser-page-width = Largura da página
browser-width-of-panel = Largura do painel
browser-width-of-tablet = Tablet
browser-width-of-phone = Telemóvel
browser-open-in-default = Abrir no browser predefinido
browser-clear-site-data = Limpar cookies e dados guardados

## The pages offered

browser-ports = Portas em uso
browser-ports-of = Portas em uso em { $server }
browser-recent-pages = Páginas recentes

## Why there is no page

browser-starting = A abrir o browser…
browser-not-opened = Não foi possível abrir o browser
browser-no-chromium = O Chromium não está instalado
browser-needs-chromium = Para usar o browser, é preciso descarregar o Chromium para { $server }.
browser-fetch-chromium = Descarregar o Chromium
browser-fetching-chromium = A descarregar o Chromium
browser-unreachable = Não é possível ligar a { $place }
browser-port-unused = Nenhum programa em { $server } está à escuta nesta porta.
browser-open-place = Abrir { $place }
browser-reconnecting = A restabelecer a ligação ao servidor Gasho…
browser-server-unknown = Não há informações sobre este servidor de trabalho.
browser-old-daemon = O gasho-daemon deste servidor de trabalho é demasiado antigo para abrir um browser. Atualize o gasho-daemon.
browser-session-gone = Esta sessão não está no servidor de trabalho.

## Errors

browser-only-web = Só é possível abrir endereços http e https.
browser-address-unreadable = Não é possível ler este endereço.
browser-address-too-long = Este endereço é demasiado longo.
browser-not-copied = Não foi possível copiar. { $error }
browser-copied-in-part = O texto selecionado é longo, por isso só foram copiados os primeiros 100{ "\u00A0" }000 caracteres.
browser-paste-too-long = O texto a colar é demasiado longo (no máximo, 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] A mostrar só a primeira opção
   *[other] A mostrar só as primeiras { $count } opções
}

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Adicionar comentário
browser-comment-end = Terminar (Esc)
browser-comment-hint = Escreva um comentário
browser-comment-post-now = Publicar de imediato
browser-comment-post = Publicar
browser-comment-put = Adicionar
browser-comment-delete = Eliminar
browser-comment-maybe-sent = Pode não ter sido enviado
browser-comments-show = Mostrar pilha de comentários
browser-comments-hide = Fechar pilha de comentários
browser-comments-post-all = Publicar todos os comentários
browser-comments-post-all-now = Publicar todos
browser-comments-count = { $count ->
    [one] { $count } comentário
   *[other] { $count } comentários
}
browser-comments-none = Não há comentários.
browser-comments-not-sent = Não foi possível enviar os comentários
browser-comments-not-sent-why = Não foi possível enviar os comentários. { $why }
browser-session-takes-none = De momento, não é possível enviar nada para esta sessão.
browser-comments-answer-first = Responda primeiro à pergunta ou ao pedido de permissão e depois publique.
browser-comments-too-long = É possível enviar até { $max } caracteres de uma vez. Remova alguns comentários ou encurte-os.
browser-comment-post-now-not-kept = Não foi possível guardar a definição “Publicar de imediato”. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Anexar uma captura de ecrã à conversa
browser-console-attach = Anexar à conversa
browser-console-errors = { $count ->
    [one] Consola ({ $count } erro)
   *[other] Consola ({ $count } erros)
}
browser-console-empty = Ainda não há nada aqui.

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = O { $agent } tem o controlo
browser-agent-held = O controlo é seu. O { $agent } está à espera
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = Assumir o controlo
# The button beside browser-agent-held.
browser-agent-give = Devolver ao { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = Apontar para “{ $name }”
browser-cursor-click-of = Clicar em “{ $name }”
browser-cursor-click = Clicar
browser-cursor-type-of = Escrever em “{ $name }”
browser-cursor-type = Escrever
browser-cursor-key-of = Premir uma tecla em “{ $name }”
browser-cursor-key = Premir uma tecla
browser-cursor-scroll-of = Fazer scroll em “{ $name }”
browser-cursor-scroll = Fazer scroll
browser-cursor-navigate-of = Abrir “{ $name }”
browser-cursor-navigate = Abrir uma página
browser-cursor-read-of = Ler “{ $name }”
browser-cursor-read = Ler a página
browser-cursor-console-of = Ler a consola de “{ $name }”
browser-cursor-console = Ler a consola
browser-cursor-screenshot-of = Capturar “{ $name }”
browser-cursor-screenshot = Fazer uma captura de ecrã

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = Permissão de browser
browser-ask = Controlar { $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = Abrir e controlar { $site } no browser até ao fim desta sessão

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Limpar cookies e dados guardados?
browser-data-note = Será feito logout dos sites abertos no browser da sessão “{ $session }”.
browser-data-clear-now = Limpar
browser-data-clearing = A limpar…
browser-data-not-open = O browser não está aberto.
