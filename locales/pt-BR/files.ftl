# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Arquivos
files-new = Novo arquivo
files-new-tip = Criar um novo arquivo nesta pasta
files-edit = Editar
files-edit-tip = Editar este arquivo
files-edit-read-only = Não é possível gravar neste arquivo (somente leitura)
files-stop-editing = Cancelar
files-save-tip = Salvar (Ctrl+S, ⌘S)

## A new file

files-new-name = Nome do novo arquivo (ele é criado nesta pasta)
files-create = Criar
files-creating = Criando…
files-not-created = Não foi possível criar o arquivo.
files-name-missing = Digite um nome para o arquivo.
files-name-spaces = O nome de um arquivo não pode começar nem terminar com espaço.
files-name-not-allowed = Não é possível usar este nome.
files-name-slash = O nome não pode conter /. Para criar o arquivo em outra pasta, abra essa pasta primeiro.
files-name-control = O nome de um arquivo não pode conter quebras de linha nem caracteres de controle.
files-name-long = O nome do arquivo é longo demais.

## The files of a folder

files-empty-folder = Esta pasta está vazia.
files-truncated = { $count ->
    [one] Mostrando só o primeiro item ({ $count }) por ordem de nome.
   *[other] Mostrando os primeiros { $count } itens por ordem de nome.
}
files-read-at = Carregado às { $time }
files-outside = Fora da pasta
files-outside-tip = Não é possível abrir links que apontam para fora da pasta da sessão.
files-broken-link = Link quebrado
files-cannot-open = Não é possível abrir
files-unsaved = Não salvo

## A file

files-changed = Atualizado { $time }
files-lines = { $count ->
    [one] { $count } linha
   *[other] { $count } linhas
}
files-crlf = As quebras de linha deste arquivo são CRLF. Elas continuam CRLF quando ele é salvo.
files-read-only = Somente leitura
files-unsaved-changes = Alterações não salvas
files-saved = Salvo ({ $time })
files-view = Visualização
files-source = Texto
files-wrap = Quebrar linhas
files-wrap-tip = Quebrar linhas longas
files-too-large = Este arquivo é grande demais para ser mostrado ({ $size }). O limite é de 1 MB para textos e 5 MB para imagens.
files-not-text = Este não é um arquivo de texto (é binário ou a codificação não é UTF-8), então não é mostrado.
files-empty-file = Este arquivo está vazio.
files-encoding-auto = Automática
files-view-only = Só visualização
files-view-only-tip = Só é possível editar e salvar arquivos lidos corretamente como UTF-8
files-crlf-view-only = Este arquivo tem quebras de linha CRLF.
files-loading = Carregando…
files-line-too-long = Uma linha é longa demais, então o texto não é mostrado. Se a codificação estiver errada, escolha outra no campo acima.
files-not-text-in-encoding = O arquivo não pode ser lido como texto, então não é mostrado. Tente escolher outra codificação no campo acima.

## Saving a file

files-not-saved = Não foi possível salvar o arquivo.
files-conflict = Este arquivo mudou desde que você começou a editar (talvez o Claude o tenha alterado). Se você sobrescrevê-lo, essas alterações serão perdidas.
files-conflict-refused = O arquivo não foi salvo. Ele mudou desde que você começou a editar (talvez o Claude o tenha alterado). Se você sobrescrevê-lo, essas alterações serão perdidas.
files-overwrite = Sobrescrever
files-discard-and-reload = Descartar edições e recarregar
files-discard-and-reload-question = Descartar suas edições e carregar o arquivo como está agora?
files-discard-question = Descartar as alterações não salvas e parar de editar?
files-leave-title = Sair do site?
files-leave-detail = É possível que as alterações feitas não sejam salvas.
files-leave = Sair
files-view-not-kept = Não foi possível salvar o modo de exibição dos arquivos. { $error }

## A picture

files-image-loading = Carregando a imagem…
files-image-format = Não é possível mostrar imagens neste formato ({ $type }).
files-image-unreadable = Não foi possível ler os dados da imagem.
files-image-not-decoded = Não foi possível decodificar a imagem. { $error }
files-image-not-read = Não foi possível ler este arquivo como imagem, então ele não é mostrado.
files-image-too-large = Esta imagem é grande demais para ser mostrada ({ $size }). O limite para imagens é de 5 MB.
files-image-previous = Imagem anterior (←)
files-image-next = Próxima imagem (→)
files-image-scale = Zoom
files-image-fit = Ajustar
files-image-fit-tip = Voltar ao tamanho em que a imagem inteira aparece

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Voltar à sessão
files-panel-width-not-kept = Não foi possível salvar a largura do painel. { $error }
files-session-not-found = Não foi possível encontrar esta sessão. Ela foi encerrada, ou o gasho-daemon em { $name } não está conectado.
files-session-not-found-unnamed = Não foi possível encontrar esta sessão. Ela foi encerrada, ou o gasho-daemon deste servidor de trabalho não está conectado.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = Encerrar shell
files-terminal-opening = Abrindo…
files-terminal-reopen = Reabrir
files-terminal-reconnecting = Reconectando ao servidor Gasho…
files-terminal-exited = O shell foi encerrado.
files-terminal-exited-code = O shell foi encerrado (código de saída { $code }).
files-terminal-exited-error = O terminal foi encerrado: { $error }
files-terminal-not-opened = Não foi possível abrir o terminal.
files-terminal-hub-old = Este gasho-hub não é compatível com terminais. Atualize o gasho-hub.
files-terminal-not-permitted = { $plugin } não tem permissão para abrir um terminal (permissions em gasho-plugin.json).
files-terminal-server-unknown = Este servidor de trabalho é desconhecido.
files-terminal-daemon-old = O gasho-daemon deste servidor de trabalho é antigo demais para abrir um terminal. Atualize o gasho-daemon.
files-terminal-no-session = Esta sessão não está no servidor de trabalho.
