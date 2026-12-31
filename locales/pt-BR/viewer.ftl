# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Abrir no visualizador
viewer-close = Fechar (Esc)
viewer-open-elsewhere = Abrir em outro app
viewer-open-elsewhere-tip = Salvar neste dispositivo como somente leitura e abrir no app padrão do sistema
viewer-opening = Abrindo…
viewer-opened = O arquivo foi enviado para outro app. Se ele não abrir, abra você mesmo o arquivo salvo: { $file }
viewer-not-opened = Não foi possível abrir o arquivo em outro app: { $error }
viewer-folder-not-made = Não foi possível criar uma pasta para salvar: { $error }
viewer-save = Salvar
viewer-save-tip = Salvar neste dispositivo
viewer-save-tip-busy = Outro arquivo está sendo salvo. Você poderá salvar este quando terminar.
viewer-saving = Salvando…
viewer-kind = Arquivo { $extension }
viewer-kind-unknown = Arquivo
viewer-loading = Carregando…
viewer-empty = Este arquivo está vazio.
viewer-offline = O servidor de trabalho está offline, então não é possível ler o arquivo. Abra de novo quando ele se conectar.
viewer-too-large = Este arquivo tem mais de 50 MB, então o conteúdo não é mostrado. Clique em “Salvar” para salvar neste dispositivo.
viewer-text-too-large = Este arquivo é grande demais, então o conteúdo não é mostrado. O limite para textos é de 1 MB.
viewer-not-shown = Não é possível mostrar o conteúdo de arquivos neste formato.
viewer-not-shown-large = Não é possível mostrar o conteúdo de arquivos neste formato. (O limite para arquivos de texto é de 1 MB.)
viewer-not-text = Não é possível mostrar o conteúdo porque ele não pode ser lido como texto UTF-8. O arquivo tem outra codificação ou não é texto.
viewer-reader-stopped = Não foi possível abrir o arquivo. O processo que lê o conteúdo parou no meio do caminho.
viewer-timed-out = Não foi possível abrir o arquivo. O conteúdo não terminou de ser lido em 30 segundos, então a leitura foi interrompida.
viewer-given-up = A leitura do arquivo foi interrompida.

## A 3D model

viewer-model-broken = Não foi possível abrir o arquivo porque ele está corrompido.
viewer-model-empty = Não é possível mostrar porque o arquivo não contém superfícies 3D.
viewer-model-too-fine = Não é possível mostrar porque o modelo é detalhado demais.
viewer-model-too-complex = Não é possível mostrar porque o modelo é complexo demais.
viewer-model-version = Não é possível mostrar arquivos glTF { $version }. Somente a versão 2 é compatível.
viewer-model-needs = Não é possível mostrar porque o arquivo usa { $name }, que não é compatível.
viewer-model-elsewhere = Não é possível mostrar porque parte do conteúdo está em outro arquivo.
viewer-model-size = Profundidade { $depth } × largura { $width } × altura { $height }
viewer-model-size-meters = Profundidade { $depth } × largura { $width } × altura { $height } m
viewer-model-size-tip = O arquivo não informa a unidade dos comprimentos nem qual lado fica para cima. A maioria dos programas de impressão 3D os lê em mm. O modelo é mostrado com { $up } para cima.
viewer-model-size-meters-tip = Os comprimentos são lidos em metros, como define o glTF. Alguns programas os exportam em mm sem converter.
viewer-model-triangles = Triângulos: { $count }
viewer-model-pictures-missing = As texturas que não podem ser lidas são mostradas como cores lisas.
viewer-model-front = Frente
viewer-model-front-tip = Ver de frente, com o modelo inteiro visível
viewer-model-top = Cima
viewer-model-top-tip = Ver de cima, com o modelo inteiro visível
viewer-model-side = Lado
viewer-model-side-tip = Ver da direita, com o modelo inteiro visível
viewer-model-flat-tip = O modelo é plano e não pode ser visto deste lado

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Nome não informado
viewer-font-weight = Peso
viewer-font-weights = { $min }–{ $max } (mostrado em { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Criada por
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Licença
viewer-font-not-said = Não informado
viewer-font-field = Digite um texto de exemplo
viewer-font-absent = Não estão nesta fonte: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = letras latinas
viewer-font-digits = números
viewer-font-hiragana = hiragana
viewer-font-kanji = kanji
viewer-font-missing = □ indica um caractere que esta fonte não tem.
viewer-font-colored = Não é possível mostrar corretamente os caracteres desenhados em cores ou como imagens.
viewer-font-broken = Não foi possível abrir o arquivo. Ele está corrompido ou não é um arquivo de fonte.
viewer-font-only-images = Não é possível mostrar fontes cujos caracteres são imagens.
viewer-font-too-detailed = Não é possível mostrar esta fonte porque os caracteres dela são detalhados demais.
viewer-font-text-too-long = Não é possível mostrar um texto tão longo porque os caracteres da fonte são detalhados. Tente um texto mais curto.

viewer-book-broken = Não foi possível abrir o arquivo. Ele está corrompido ou não é um arquivo EPUB.
viewer-book-drm = Não é possível abrir este e-book porque ele está protegido por DRM, que impede a cópia.
viewer-book-no-chapter = Não é possível mostrar o texto porque não dá para ler o arquivo deste capítulo.
viewer-book-empty-chapter = Este capítulo não tem texto para mostrar.
viewer-book-broken-chapter = O arquivo deste capítulo está corrompido, então só a parte que pôde ser lida é mostrada.
viewer-book-long-chapter = Este capítulo é longo, então só a primeira parte é mostrada.
viewer-book-many-pictures = Algumas imagens não são mostradas porque este capítulo tem muitas ou elas demoram demais para ser desenhadas.
viewer-book-no-picture = Não é possível mostrar a imagem
viewer-book-no-picture-named = Não é possível mostrar a imagem: { $name }
viewer-book-chapter = Capítulo { $number }
viewer-book-contents = Sumário
viewer-book-text = Texto
viewer-book-previous = Capítulo anterior
viewer-book-next = Próximo capítulo
viewer-book-smaller = Diminuir o texto
viewer-book-larger = Aumentar o texto

viewer-json-search = Pesquisar nomes e valores
viewer-json-not-found = Não encontrado
viewer-json-previous = Anterior
viewer-json-next = Próximo
viewer-json-copy-path = Copiar caminho
viewer-json-copy-value = Copiar valor
viewer-json-copied = Copiado
viewer-json-line-broken = Não é possível ler como JSON
viewer-json-broken = A sintaxe JSON está errada na linha { $line }. O arquivo é mostrado como texto.
viewer-json-broken-large = A sintaxe JSON está errada na linha { $line }. Só arquivos de até 1 MB podem ser mostrados como texto.
viewer-json-too-many = Este arquivo tem mais de 600.000 itens, então o conteúdo não é mostrado.
viewer-json-too-large = Este arquivo é grande demais, então o conteúdo não é mostrado. Um JSON pode ter até 10 MB.
viewer-notebook-not-one = Este não é um Jupyter Notebook válido. O arquivo é mostrado como texto.
viewer-notebook-not-one-large = Este não é um Jupyter Notebook válido. Só arquivos de até 1 MB podem ser mostrados como texto.
viewer-notebook-old = Este Jupyter Notebook está em um formato antigo (nbformat 3 ou anterior), então não pode ser mostrado em células. O arquivo é mostrado como texto.
viewer-notebook-old-large = Este Jupyter Notebook está em um formato antigo (nbformat 3 ou anterior), então não pode ser mostrado em células. Só arquivos de até 1 MB podem ser mostrados como texto.
viewer-notebook-empty = Este notebook não tem células.
viewer-notebook-more-cells = { $count ->
    [one] O notebook é grande, então mais { $count } célula não é mostrada.
   *[other] O notebook é grande, então mais { $count } células não são mostradas.
}
viewer-notebook-large-cell = Esta célula é grande demais, então não é mostrada.
viewer-notebook-more-results = { $count ->
    [one] Há resultados demais, então mais { $count } não é mostrado.
   *[other] Há resultados demais, então mais { $count } não são mostrados.
}
viewer-notebook-more-lines = { $count ->
    [one] O texto é longo demais, então mais { $count } linha não é mostrada.
   *[other] O texto é longo demais, então mais { $count } linhas não são mostradas.
}
viewer-notebook-html-cell = Esta célula é HTML, então não é possível mostrar o conteúdo aqui.
viewer-notebook-html-cell-pictures = Esta célula é HTML, então só as imagens são mostradas aqui.
viewer-notebook-html-attachment = Este anexo é HTML, então não é possível mostrar o conteúdo aqui.
viewer-notebook-html-attachment-pictures = Este anexo é HTML, então só as imagens são mostradas aqui.
viewer-notebook-html-result = Este resultado é HTML, então não é possível mostrar o conteúdo aqui.
viewer-notebook-html-result-pictures = Este resultado é HTML, então só as imagens são mostradas aqui.
viewer-notebook-attachment-not-shown = Este anexo ({ $type }) não pode ser mostrado aqui.
viewer-notebook-result-not-shown = Este resultado ({ $type }) não pode ser mostrado aqui.
viewer-notebook-picture-too-large = A imagem é grande demais para ser mostrada.
viewer-notebook-picture-not-read = Não foi possível mostrar a imagem.
viewer-frames-play = Reproduzir
viewer-frames-stop = Parar
viewer-frame-previous = Quadro anterior
viewer-frame-next = Próximo quadro

viewer-play = Reproduzir
viewer-pause = Pausar
viewer-sound-not-played = Não é possível reproduzir o som. { $why }
viewer-sound-broken = Não é possível reproduzir este som. O arquivo está corrompido ou o formato não é compatível.
viewer-sound-timed-out = O som não terminou de ser lido em 30 segundos, então a leitura foi interrompida.
viewer-sound-reader-stopped = O processo que lê o som parou no meio.
viewer-sound-no-device = Nenhum dispositivo de saída de áudio foi encontrado.
viewer-sound-device-busy = Outro app está usando o dispositivo de saída de áudio.
viewer-sound-device-failed = Não foi possível usar o dispositivo de saída de áudio ({ $error }).
viewer-sound-no-library = Este dispositivo não tem a biblioteca para reproduzir som (libasound.so.2).
viewer-archive-facts = Arquivos: { $count } · { $size } ao descompactar
viewer-archive-cut = Há arquivos demais, então só as linhas 1–{ $count } são mostradas.
viewer-archive-empty = Não há nenhum arquivo neste arquivo compactado.
viewer-archive-password = Não é possível abrir porque está protegido por senha.
viewer-archive-unsupported = Não é possível abrir porque foi compactado com um método não compatível.
viewer-archive-too-much-memory = Não é possível abrir porque usaria memória demais.
viewer-archive-split = Não é possível abrir porque é só uma parte de um arquivo compactado dividido.
viewer-archive-broken = Não foi possível abrir o arquivo. Ele não pode ser lido como arquivo compactado e pode estar corrompido.
viewer-archive-broken-file = Não foi possível extrair do arquivo compactado. Ele pode estar corrompido.
viewer-archive-no-file = Não é possível abrir porque é um link ou outro item sem conteúdo próprio.
viewer-mail-facts = Anexos: { $count }
viewer-mail-no-subject = (Sem assunto)
viewer-mail-from = De
viewer-mail-to = Para
viewer-mail-cc = Cc
viewer-mail-date = Data
viewer-mail-unnamed = Anexo { $number }{ $extension }
viewer-mail-no-body = Não há texto neste e-mail.
viewer-mail-only-rtf = Não é possível mostrar o texto porque ele está em um formato não compatível (RTF).
viewer-mail-sealed = Não é possível mostrar o texto porque ele está criptografado ou assinado digitalmente (S/MIME ou PGP).
viewer-mail-cut = O texto é longo, então só o primeiro 1 MB é mostrado.
viewer-mail-broken = Não foi possível abrir o arquivo. Ele não pode ser lido como e-mail e pode estar corrompido.
viewer-mail-broken-file = Não foi possível extrair o arquivo do e-mail. Ele pode estar corrompido.
viewer-mail-no-contents = O conteúdo deste arquivo não está no e-mail.
viewer-mail-embedded = Não é possível extrair porque é uma figura ou tabela incorporada ao texto.
viewer-image-broken = Não foi possível mostrar a imagem. Ela pode estar corrompida.
viewer-image-too-large = A imagem é grande demais, então não é mostrada.
viewer-inner-save-timed-out = O salvamento não terminou em 10 minutos, então foi interrompido.
viewer-inner-save-stopped = O processo que extrai o arquivo parou no meio.
viewer-video-press = { $name } (pressione para reproduzir)
viewer-full-screen = Tela cheia
viewer-full-screen-leave = Sair da tela cheia
viewer-video-broken = Não é possível reproduzir este vídeo. O arquivo está corrompido ou o formato não é compatível.
viewer-video-no-picture = Este arquivo não contém vídeo.
viewer-video-codec = Não é possível reproduzir este vídeo. O vídeo { $what } não é compatível.
viewer-video-codec-in-webm = Não é possível reproduzir este vídeo. O vídeo { $what } em um arquivo webm não é compatível.
viewer-video-h264-not-here = Não é possível reproduzir este vídeo. Não é possível reproduzir vídeo H.264 neste sistema operacional. Talvez outro app consiga abri-lo.
viewer-video-h264-no-media-foundation = Não é possível reproduzir este vídeo. Este Windows não tem o recurso que reproduz vídeo H.264 (Media Foundation).
viewer-video-h264-refused = Não é possível reproduzir este vídeo. O macOS não consegue reproduzir o vídeo H.264 dele ({ $what }).
viewer-video-timed-out = O vídeo não terminou de ser lido em 30 segundos, então a leitura foi interrompida.
viewer-video-reader-stopped = O processo que lê o vídeo parou no meio.
viewer-video-silent = Não é possível reproduzir o som. { $why }
viewer-video-sound-codec = Sem som. O áudio { $what } não é compatível.
viewer-video-sound-unknown = Sem som. O áudio neste formato não é compatível.
viewer-video-sound-aac = Sem som. Este tipo de áudio AAC não é compatível.
viewer-video-sound-aac-channels = Sem som. O áudio AAC com 3 ou mais canais não é compatível.
viewer-video-sound-not-aac = Sem som. Só o áudio AAC é compatível.
viewer-video-sound-opus = Sem som. Este áudio Opus não é compatível.
viewer-video-sound-opus-channels = Sem som. O áudio Opus com 3 ou mais canais não é compatível.
viewer-video-sound-vorbis = Sem som. Este áudio Vorbis não é compatível.
viewer-video-sound-in-webm = Sem som. Só o áudio Opus e Vorbis é compatível.
viewer-part-whole = O servidor Gasho não permitiu ler o arquivo a partir do meio
viewer-part-changed = O arquivo mudou durante a leitura
viewer-pdf-broken = Não foi possível abrir o arquivo. Ele não pode ser lido como PDF e pode estar corrompido.
viewer-pdf-locked = Não é possível abrir porque está protegido por senha.
viewer-pdf-unknown-lock = Não é possível abrir este PDF porque o tipo de criptografia dele não é compatível.
viewer-page-not-shown = Não é possível mostrar esta página. { $why }
viewer-page-not-shown-zoomed = Não é possível mostrar esta página com este zoom. { $why }
viewer-page-timed-out = A página não terminou de ser desenhada em 30 segundos, então o desenho foi interrompido.
viewer-page-stopped = O processo que desenha a página parou no meio.
viewer-page-drawing = Desenhando a página…
viewer-page-not-shown-short = Sem exibição
viewer-page-drawing-short = Desenhando…
viewer-word-broken = Não foi possível abrir o arquivo. Ele não pode ser lido como arquivo do Word e pode estar corrompido ou em outro formato.
viewer-word-no-text = Não foi possível abrir o arquivo. Não é possível ler nenhum texto. Ele pode estar corrompido ou conter só imagens.
viewer-word-95 = Não foi possível abrir o arquivo. Não é possível ler o texto de arquivos criados no Word 95 em japonês e em alguns outros idiomas.
viewer-word-doc-note = Este arquivo está em um formato antigo do Word, então só o texto e as tabelas são mostrados. O original tem outra aparência.
viewer-powerpoint-broken = Não foi possível abrir o arquivo. Ele não pode ser lido como arquivo do PowerPoint e pode estar corrompido ou em outro formato.
viewer-powerpoint-empty = Este arquivo não tem slides.
viewer-powerpoint-ppt-note = Este arquivo está em um formato antigo do PowerPoint, então só o texto dos slides é mostrado. O original tem outra aparência.
viewer-chart-not-shown = Não é possível mostrar este gráfico.
viewer-chart-title = Título do Gráfico
viewer-chart-axis-title = Título do Eixo
viewer-chart-series = Série { $number }
viewer-chart-hundreds = Centenas
viewer-chart-thousands = Milhares
viewer-chart-ten-thousands = Dezenas de milhares
viewer-chart-hundred-thousands = Centenas de milhares
viewer-chart-millions = Milhões
viewer-chart-ten-millions = Dezenas de milhões
viewer-chart-hundred-millions = Centenas de milhões
viewer-chart-billions = Bilhões
viewer-chart-trillions = Trilhões
viewer-zoom = Zoom
viewer-zoom-in = Aumentar zoom
viewer-zoom-out = Diminuir zoom
viewer-zoom-width = Ajustar à largura
viewer-zoom-width-tip = Ajustar a largura das páginas à do quadro
viewer-zoom-whole = Ajustar slide
viewer-zoom-whole-tip = Ajustar o slide inteiro ao quadro
viewer-slide-previous = Slide anterior
viewer-slide-next = Próximo slide
viewer-excel-locked = Não é possível abrir porque está protegido, por exemplo com senha.
viewer-excel-broken = Não foi possível abrir o arquivo. Ele está corrompido ou não é um arquivo do Excel.
viewer-excel-too-wide = Não é possível mostrar porque as células ocupam um intervalo grande demais. Clique em “Abrir em outro app” para abrir no Excel ou em um app parecido.
viewer-sheet-empty = Esta planilha não tem células para mostrar.
viewer-sheet-not-read = Não foi possível ler esta planilha. Clique em “Abrir em outro app” para ver.
viewer-sheet-timed-out = Esta planilha não terminou de ser lida em 30 segundos, então a leitura foi interrompida. Clique em “Abrir em outro app” para ver.
viewer-table-cut = A tabela é grande, então só as linhas 1–{ $count } são mostradas.
viewer-table-cut-in-row = A tabela é grande, então só as linhas 1–{ $count } são mostradas, a última em parte.
viewer-table-cell = Linha { $row } · { $column }

viewer-database-not-sqlite = Não foi possível abrir o arquivo. Ele está criptografado ou não é um banco de dados SQLite.
viewer-database-broken = Não foi possível abrir o arquivo. Ele está danificado e não pode ser lido.
viewer-database-no-tables = Este banco de dados não tem tabelas.
viewer-database-table-unread = Não foi possível ler as linhas desta tabela.
viewer-database-wal = Este banco de dados está no modo WAL. Linhas recém-gravadas podem ainda não aparecer.
viewer-database-rows = { $count ->
    [one] { $count } linha
   *[other] { $count } linhas
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ linha
   *[other] { $count }+ linhas
}
viewer-database-rows-cut = Algumas linhas não são exibidas porque têm valores grandes.
viewer-database-rows-unread = Não foi possível ler algumas linhas.
viewer-database-cell-unread = Não é possível ler
viewer-database-cell-text = Texto, { $size }
viewer-database-cell-binary = Binário, { $size }
