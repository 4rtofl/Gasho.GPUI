# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Ficheiros
files-new = Novo ficheiro
files-new-tip = Criar um novo ficheiro nesta pasta
files-edit = Editar
files-edit-tip = Editar este ficheiro
files-edit-read-only = Não é possível escrever neste ficheiro (só de leitura)
files-stop-editing = Cancelar
files-save-tip = Guardar (Ctrl+S, ⌘S)

## A new file

files-new-name = Nome do novo ficheiro (é criado nesta pasta)
files-create = Criar
files-creating = A criar…
files-not-created = Não foi possível criar o ficheiro.
files-name-missing = Introduza um nome para o ficheiro.
files-name-spaces = O nome de um ficheiro não pode começar nem terminar com um espaço.
files-name-not-allowed = Não é possível usar este nome.
files-name-slash = O nome não pode conter /. Para criar o ficheiro noutra pasta, abra primeiro essa pasta.
files-name-control = O nome de um ficheiro não pode conter quebras de linha nem caracteres de controlo.
files-name-long = O nome do ficheiro é demasiado longo.

## The files of a folder

files-empty-folder = Esta pasta está vazia.
files-truncated = A mostrar os primeiros { $count } por ordem de nome.
files-read-at = Carregado às { $time }
files-outside = Fora da pasta
files-outside-tip = Não é possível abrir links para fora da pasta da sessão.
files-broken-link = Link quebrado
files-cannot-open = Impossível abrir
files-unsaved = Por guardar

## A file

files-changed = Atualizado { $time }
files-lines = { $count ->
    [one] { $count } linha
   *[other] { $count } linhas
}
files-crlf = As quebras de linha deste ficheiro são CRLF e continuam CRLF ao guardar.
files-read-only = Só de leitura
files-unsaved-changes = Alterações por guardar
files-saved = Guardado ({ $time })
files-view = Pré-visualização
files-source = Texto
files-wrap = Quebrar linhas
files-wrap-tip = Quebrar as linhas longas
files-too-large = Este ficheiro é demasiado grande para ser mostrado ({ $size }). O texto pode ter até 1 MB e as imagens até 5 MB.
files-not-text = Este não é um ficheiro de texto (é binário ou a codificação não é UTF-8), por isso não é mostrado.
files-empty-file = Este ficheiro está vazio.
files-encoding-auto = Automática
files-view-only = Só visualização
files-view-only-tip = Só é possível editar e guardar ficheiros lidos corretamente como UTF-8
files-crlf-view-only = Este ficheiro tem quebras de linha CRLF.
files-loading = A carregar…
files-line-too-long = Uma linha é demasiado longa, por isso o texto não é mostrado. Se a codificação estiver errada, escolha outra no campo acima.
files-not-text-in-encoding = O ficheiro não pode ser lido como texto, por isso não é mostrado. Experimente escolher outra codificação no campo acima.

## Saving a file

files-not-saved = Não foi possível guardar o ficheiro.
files-conflict = Este ficheiro foi alterado depois de ter começado a editar (pode ter sido o Claude). Se o substituir, essas alterações perdem-se.
files-conflict-refused = O ficheiro não foi guardado. Foi alterado depois de ter começado a editar (pode ter sido o Claude). Se o substituir, essas alterações perdem-se.
files-overwrite = Substituir
files-discard-and-reload = Rejeitar edições e recarregar
files-discard-and-reload-question = Rejeitar as suas edições e carregar o ficheiro como está agora?
files-discard-question = Rejeitar as alterações por guardar e deixar de editar?
files-leave-title = Sair do site?
files-leave-detail = As alterações que fez podem não ser guardadas.
files-leave = Sair
files-view-not-kept = Não foi possível guardar o modo de mostrar os ficheiros. { $error }

## A picture

files-image-loading = A carregar a imagem…
files-image-format = Não é possível mostrar imagens deste formato ({ $type }).
files-image-unreadable = Não foi possível ler os dados da imagem.
files-image-not-decoded = Não foi possível descodificar a imagem. { $error }
files-image-not-read = Não foi possível ler este ficheiro como imagem, por isso não é mostrado.
files-image-too-large = Esta imagem é demasiado grande para ser mostrada ({ $size }). As imagens podem ter até 5 MB.
files-image-previous = Imagem anterior (←)
files-image-next = Imagem seguinte (→)
files-image-scale = Zoom
files-image-fit = Ajustar
files-image-fit-tip = Voltar ao tamanho em que a imagem cabe inteira

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Voltar à sessão
files-panel-width-not-kept = Não foi possível guardar a largura do painel. { $error }
files-session-not-found = Não foi possível encontrar esta sessão. Terminou, ou o gasho-daemon em { $name } não está ligado.
files-session-not-found-unnamed = Não foi possível encontrar esta sessão. Terminou, ou o gasho-daemon deste servidor de trabalho não está ligado.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = Terminar shell
files-terminal-opening = A abrir…
files-terminal-reopen = Reabrir
files-terminal-reconnecting = A restabelecer a ligação ao servidor Gasho…
files-terminal-exited = A shell terminou.
files-terminal-exited-code = A shell terminou (código de saída { $code }).
files-terminal-exited-error = O terminal terminou: { $error }
files-terminal-not-opened = Não foi possível abrir o terminal.
files-terminal-hub-old = Este gasho-hub não suporta terminais. Atualize o gasho-hub.
files-terminal-not-permitted = { $plugin } não tem permissão para abrir um terminal (permissions em gasho-plugin.json).
files-terminal-server-unknown = Este servidor de trabalho não é conhecido.
files-terminal-daemon-old = O gasho-daemon deste servidor de trabalho é demasiado antigo para abrir um terminal. Atualize o gasho-daemon.
files-terminal-no-session = Esta sessão não está no servidor de trabalho.
