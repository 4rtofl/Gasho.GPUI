# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Abrir IntegratedBrowser
browser-close = Fechar IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Nova aba
browser-close-tab = Fechar aba
browser-widen = Expandir sobre a conversa
browser-put-beside = Colocar de volta ao lado da conversa
browser-go-forward = Avançar
browser-stop-loading = Interromper
browser-more-actions = Mais
browser-address-hint = URL ou número da porta

## The menu

browser-page-width = Largura da página
browser-width-of-panel = Largura do painel
browser-width-of-tablet = Tablet
browser-width-of-phone = Celular
browser-open-in-default = Abrir no navegador padrão
browser-clear-site-data = Limpar cookies e dados salvos

## The pages offered

browser-ports = Portas em uso
browser-ports-of = Portas em uso em { $server }
browser-recent-pages = Páginas recentes

## Why there is no page

browser-starting = Abrindo o navegador…
browser-not-opened = Não foi possível abrir o navegador
browser-no-chromium = O Chromium não está instalado
browser-needs-chromium = Para usar o navegador, é preciso baixar o Chromium em { $server }.
browser-fetch-chromium = Baixar o Chromium
browser-fetching-chromium = Baixando o Chromium
browser-unreachable = Não é possível conectar a { $place }
browser-port-unused = Nenhum programa em { $server } está escutando nesta porta.
browser-open-place = Abrir { $place }
browser-reconnecting = Reconectando ao servidor Gasho…
browser-server-unknown = Não há informações sobre este servidor de trabalho.
browser-old-daemon = O gasho-daemon deste servidor de trabalho é antigo demais para abrir um navegador. Atualize o gasho-daemon.
browser-session-gone = Esta sessão não está no servidor de trabalho.

## Errors

browser-only-web = Só é possível abrir endereços http e https.
browser-address-unreadable = Não é possível ler este endereço.
browser-address-too-long = Este endereço é longo demais.
browser-not-copied = Não foi possível copiar. { $error }
browser-copied-in-part = O texto selecionado é longo, então só os primeiros 100.000 caracteres foram copiados.
browser-paste-too-long = O texto a colar é longo demais (no máximo 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Mostrando só a primeira opção
   *[other] Mostrando só as primeiras { $count } opções
}

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Limpar cookies e dados salvos?
browser-data-note = Você sairá dos sites abertos no navegador da sessão “{ $session }”.
browser-data-clear-now = Limpar
browser-data-clearing = Limpando…
browser-data-not-open = O navegador não está aberto.
