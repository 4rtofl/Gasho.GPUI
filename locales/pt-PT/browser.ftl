# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Abrir IntegratedBrowser
browser-close = Fechar IntegratedBrowser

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

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Limpar cookies e dados guardados?
browser-data-note = Será feito logout dos sites abertos no browser da sessão “{ $session }”.
browser-data-clear-now = Limpar
browser-data-clearing = A limpar…
browser-data-not-open = O browser não está aberto.
