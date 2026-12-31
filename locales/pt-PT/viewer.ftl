# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Abrir no visualizador
viewer-close = Fechar (Esc)
viewer-open-elsewhere = Abrir noutra aplicação
viewer-open-elsewhere-tip = Guardar neste dispositivo só para leitura e abrir na aplicação predefinida do sistema
viewer-opening = A abrir…
viewer-opened = O ficheiro foi passado a outra aplicação. Se não abrir, abra diretamente o ficheiro guardado: { $file }
viewer-not-opened = Não foi possível abrir o ficheiro noutra aplicação: { $error }
viewer-folder-not-made = Não foi possível criar uma pasta para o guardar: { $error }
viewer-save = Guardar
viewer-save-tip = Guardar neste dispositivo
viewer-save-tip-busy = Está a ser guardado outro ficheiro. Quando terminar, pode guardar este.
viewer-saving = A guardar…
viewer-kind = Ficheiro { $extension }
viewer-kind-unknown = Ficheiro
viewer-loading = A carregar…
viewer-empty = Este ficheiro está vazio.
viewer-offline = O servidor de trabalho está offline, por isso não é possível ler o ficheiro. Abra-o de novo quando o servidor estiver ligado.
viewer-too-large = Este ficheiro tem mais de 50 MB, por isso o conteúdo não é mostrado. Prima “Guardar” para o guardar neste dispositivo.
viewer-text-too-large = Este ficheiro é demasiado grande, por isso o conteúdo não é mostrado. O texto pode ter até 1 MB.
viewer-not-shown = Não é possível mostrar o conteúdo de ficheiros neste formato.
viewer-not-shown-large = Não é possível mostrar o conteúdo de ficheiros neste formato. (Os ficheiros de texto podem ter até 1 MB.)
viewer-not-text = Não é possível mostrar o conteúdo porque não pode ser lido como texto UTF-8. O ficheiro tem outra codificação ou não é texto.
viewer-reader-stopped = Não foi possível abrir o ficheiro. O processo que lê o conteúdo parou a meio.
viewer-timed-out = Não foi possível abrir o ficheiro. Ao fim de 30 segundos, o conteúdo ainda não tinha sido lido, por isso a leitura foi interrompida.
viewer-given-up = A leitura do ficheiro foi interrompida.

## A 3D model

viewer-model-broken = Não foi possível abrir o ficheiro porque está danificado.
viewer-model-empty = Não é possível mostrar porque o ficheiro não contém superfícies 3D.
viewer-model-too-fine = Não é possível mostrar porque o modelo é demasiado detalhado.
viewer-model-too-complex = Não é possível mostrar porque o modelo é demasiado complexo.
viewer-model-version = Não é possível mostrar ficheiros glTF { $version }. Só a versão 2 é suportada.
viewer-model-needs = Não é possível mostrar porque o ficheiro utiliza { $name }, que não é suportado.
viewer-model-elsewhere = Não é possível mostrar porque parte do conteúdo está noutro ficheiro.
viewer-model-size = Profundidade { $depth } × largura { $width } × altura { $height }
viewer-model-size-meters = Profundidade { $depth } × largura { $width } × altura { $height } m
viewer-model-size-tip = O ficheiro não indica a unidade dos comprimentos nem qual é o lado de cima. A maioria dos programas de impressão 3D lê-os em mm. O modelo é mostrado com { $up } para cima.
viewer-model-size-meters-tip = Os comprimentos são lidos em metros, como define o glTF. Alguns programas exportam-nos em mm sem os converter.
viewer-model-triangles = Triângulos: { $count }
viewer-model-pictures-missing = As texturas que não podem ser lidas são mostradas como cores lisas.
viewer-model-front = Frente
viewer-model-front-tip = Ver de frente, com o modelo inteiro visível
viewer-model-top = Cima
viewer-model-top-tip = Ver de cima, com o modelo inteiro visível
viewer-model-side = Lado
viewer-model-side-tip = Ver da direita, com o modelo inteiro visível
viewer-model-flat-tip = O modelo é plano e não se vê deste lado

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Nome não indicado
viewer-font-weight = Espessura
viewer-font-weights = { $min }–{ $max } (mostrado em { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Criado por
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Licença
viewer-font-not-said = Não indicado
viewer-font-field = Escreva um texto de exemplo
viewer-font-absent = Não existem neste tipo de letra: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = letras latinas
viewer-font-digits = algarismos
viewer-font-hiragana = hiragana
viewer-font-kanji = kanji
viewer-font-missing = □ indica um carácter que este tipo de letra não tem.
viewer-font-colored = Não é possível mostrar corretamente os caracteres desenhados a cores ou como imagens.
viewer-font-broken = Não foi possível abrir o ficheiro. Está danificado ou não é um ficheiro de tipo de letra.
viewer-font-only-images = Não é possível mostrar tipos de letra cujos caracteres são imagens.
viewer-font-too-detailed = Não é possível mostrar este tipo de letra porque os seus caracteres são demasiado detalhados.
viewer-font-text-too-long = Não é possível mostrar um texto tão longo porque os caracteres do tipo de letra são detalhados. Experimente um texto mais curto.

viewer-book-broken = Não foi possível abrir o ficheiro. Está danificado ou não é um ficheiro EPUB.
viewer-book-drm = Não é possível abrir este e-book porque está protegido por DRM, que impede a cópia.
viewer-book-no-chapter = Não é possível mostrar o texto porque não se consegue ler o ficheiro deste capítulo.
viewer-book-empty-chapter = Este capítulo não tem texto para mostrar.
viewer-book-broken-chapter = O ficheiro deste capítulo está danificado, por isso só é mostrada a parte que foi possível ler.
viewer-book-long-chapter = Este capítulo é longo, por isso só é mostrada a primeira parte.
viewer-book-many-pictures = Algumas imagens não são mostradas porque este capítulo tem muitas ou porque demoram demasiado a desenhar.
viewer-book-no-picture = Não é possível mostrar a imagem
viewer-book-no-picture-named = Não é possível mostrar a imagem: { $name }
viewer-book-chapter = Capítulo { $number }
viewer-book-contents = Índice
viewer-book-text = Texto
viewer-book-previous = Capítulo anterior
viewer-book-next = Capítulo seguinte
viewer-book-smaller = Diminuir o texto
viewer-book-larger = Aumentar o texto

viewer-json-search = Procurar nomes e valores
viewer-json-not-found = Não encontrado
viewer-json-previous = Anterior
viewer-json-next = Seguinte
viewer-json-copy-path = Copiar caminho
viewer-json-copy-value = Copiar valor
viewer-json-copied = Copiado
viewer-json-line-broken = Não é possível ler como JSON
viewer-json-broken = A sintaxe JSON está errada na linha { $line }. O ficheiro é mostrado como texto.
viewer-json-broken-large = A sintaxe JSON está errada na linha { $line }. Só ficheiros até 1 MB podem ser mostrados como texto.
viewer-json-too-many = Este ficheiro tem mais de 600 000 elementos, por isso o conteúdo não é mostrado.
viewer-json-too-large = Este ficheiro é demasiado grande, por isso o conteúdo não é mostrado. Um JSON pode ter até 10 MB.
viewer-notebook-not-one = Este não é um Jupyter Notebook válido. O ficheiro é mostrado como texto.
viewer-notebook-not-one-large = Este não é um Jupyter Notebook válido. Só ficheiros até 1 MB podem ser mostrados como texto.
viewer-notebook-old = Este Jupyter Notebook está num formato antigo (nbformat 3 ou anterior), por isso não pode ser mostrado em células. O ficheiro é mostrado como texto.
viewer-notebook-old-large = Este Jupyter Notebook está num formato antigo (nbformat 3 ou anterior), por isso não pode ser mostrado em células. Só ficheiros até 1 MB podem ser mostrados como texto.
viewer-notebook-empty = Este notebook não tem células.
viewer-notebook-more-cells = { $count ->
    [one] O notebook é grande, por isso mais { $count } célula não é mostrada.
   *[other] O notebook é grande, por isso mais { $count } células não são mostradas.
}
viewer-notebook-large-cell = Esta célula é demasiado grande, por isso não é mostrada.
viewer-notebook-more-results = { $count ->
    [one] Há demasiados resultados, por isso mais { $count } não é mostrado.
   *[other] Há demasiados resultados, por isso mais { $count } não são mostrados.
}
viewer-notebook-more-lines = { $count ->
    [one] O texto é demasiado longo, por isso mais { $count } linha não é mostrada.
   *[other] O texto é demasiado longo, por isso mais { $count } linhas não são mostradas.
}
viewer-notebook-html-cell = Esta célula é HTML, por isso não é possível mostrar o conteúdo aqui.
viewer-notebook-html-cell-pictures = Esta célula é HTML, por isso só as imagens são mostradas aqui.
viewer-notebook-html-attachment = Este anexo é HTML, por isso não é possível mostrar o conteúdo aqui.
viewer-notebook-html-attachment-pictures = Este anexo é HTML, por isso só as imagens são mostradas aqui.
viewer-notebook-html-result = Este resultado é HTML, por isso não é possível mostrar o conteúdo aqui.
viewer-notebook-html-result-pictures = Este resultado é HTML, por isso só as imagens são mostradas aqui.
viewer-notebook-attachment-not-shown = Este anexo ({ $type }) não pode ser mostrado aqui.
viewer-notebook-result-not-shown = Este resultado ({ $type }) não pode ser mostrado aqui.
viewer-notebook-picture-too-large = A imagem é demasiado grande para ser mostrada.
viewer-notebook-picture-not-read = Não foi possível mostrar a imagem.
viewer-frames-play = Reproduzir
viewer-frames-stop = Parar
viewer-frame-previous = Fotograma anterior
viewer-frame-next = Fotograma seguinte

viewer-play = Reproduzir
viewer-pause = Colocar em pausa
viewer-sound-not-played = Não é possível reproduzir o som. { $why }
viewer-sound-broken = Não é possível reproduzir este som. O ficheiro está danificado ou o formato não é suportado.
viewer-sound-timed-out = Ao fim de 30 segundos, o som ainda não tinha sido lido, por isso a leitura foi interrompida.
viewer-sound-reader-stopped = O processo que lê o som parou a meio.
viewer-sound-no-device = Não foi encontrado nenhum dispositivo de saída de áudio.
viewer-sound-device-busy = Outra aplicação está a usar o dispositivo de saída de áudio.
viewer-sound-device-failed = Não foi possível usar o dispositivo de saída de áudio ({ $error }).
viewer-sound-no-library = Este dispositivo não tem a biblioteca para reproduzir som (libasound.so.2).
viewer-archive-facts = Ficheiros: { $count } · { $size } após a extração
viewer-archive-cut = Há demasiados ficheiros, por isso só são mostradas as linhas 1–{ $count }.
viewer-archive-empty = Não há ficheiros neste arquivo.
viewer-archive-password = Não é possível abrir porque está protegido por palavra-passe.
viewer-archive-unsupported = Não é possível abrir porque foi comprimido com um método não suportado.
viewer-archive-too-much-memory = Não é possível abrir porque usaria demasiada memória.
viewer-archive-split = Não é possível abrir porque é apenas uma parte de um arquivo dividido.
viewer-archive-broken = Não foi possível abrir o ficheiro. Não pode ser lido como arquivo e pode estar danificado.
viewer-archive-broken-file = Não foi possível extrair o ficheiro do arquivo. Pode estar danificado.
viewer-archive-no-file = Não é possível abrir porque é uma ligação ou outro item sem conteúdo próprio.
viewer-mail-facts = Anexos: { $count }
viewer-mail-no-subject = (Sem assunto)
viewer-mail-from = De
viewer-mail-to = Para
viewer-mail-cc = Cc
viewer-mail-date = Data
viewer-mail-unnamed = Anexo { $number }{ $extension }
viewer-mail-no-body = Este e-mail não tem texto.
viewer-mail-only-rtf = Não é possível mostrar o texto porque está num formato não suportado (RTF).
viewer-mail-sealed = Não é possível mostrar o texto porque está encriptado ou assinado digitalmente (S/MIME ou PGP).
viewer-mail-cut = O texto é longo, por isso só é mostrado o primeiro 1 MB.
viewer-mail-broken = Não foi possível abrir o ficheiro. Não pode ser lido como e-mail e pode estar danificado.
viewer-mail-broken-file = Não foi possível extrair o ficheiro do e-mail. Pode estar danificado.
viewer-mail-no-contents = O conteúdo deste ficheiro não está no e-mail.
viewer-mail-embedded = Não é possível extrair porque é uma figura ou tabela incorporada no texto.
viewer-image-broken = Não foi possível mostrar a imagem. Pode estar danificada.
viewer-image-too-large = A imagem é demasiado grande, por isso não é mostrada.
viewer-inner-save-timed-out = Ao fim de 10 minutos, ainda não tinha terminado de guardar, por isso foi interrompido.
viewer-inner-save-stopped = O processo que extrai o ficheiro parou a meio.
viewer-video-press = { $name } (prima para reproduzir)
viewer-full-screen = Ecrã inteiro
viewer-full-screen-leave = Sair do ecrã inteiro
viewer-video-broken = Não é possível reproduzir este vídeo. O ficheiro está danificado ou o formato não é suportado.
viewer-video-no-picture = Este ficheiro não contém vídeo.
viewer-video-codec = Não é possível reproduzir este vídeo. O vídeo { $what } não é suportado.
viewer-video-codec-in-webm = Não é possível reproduzir este vídeo. O vídeo { $what } num ficheiro webm não é suportado.
viewer-video-h264-not-here = Não é possível reproduzir este vídeo. Não é possível reproduzir vídeo H.264 neste sistema operativo. Outra aplicação talvez consiga abri-lo.
viewer-video-h264-no-media-foundation = Não é possível reproduzir este vídeo. Este Windows não tem a funcionalidade que reproduz vídeo H.264 (Media Foundation).
viewer-video-h264-refused = Não é possível reproduzir este vídeo. O macOS não consegue reproduzir o vídeo H.264 deste ficheiro ({ $what }).
viewer-video-timed-out = Ao fim de 30 segundos, o vídeo ainda não tinha sido lido, por isso a leitura foi interrompida.
viewer-video-reader-stopped = O processo que lê o vídeo parou a meio.
viewer-video-silent = Não é possível reproduzir o som. { $why }
viewer-video-sound-codec = Sem som. O áudio { $what } não é suportado.
viewer-video-sound-unknown = Sem som. O áudio neste formato não é suportado.
viewer-video-sound-aac = Sem som. Este tipo de áudio AAC não é suportado.
viewer-video-sound-aac-channels = Sem som. O áudio AAC com 3 ou mais canais não é suportado.
viewer-video-sound-not-aac = Sem som. Só é suportado áudio AAC.
viewer-video-sound-opus = Sem som. Este áudio Opus não é suportado.
viewer-video-sound-opus-channels = Sem som. O áudio Opus com 3 ou mais canais não é suportado.
viewer-video-sound-vorbis = Sem som. Este áudio Vorbis não é suportado.
viewer-video-sound-in-webm = Sem som. Só é suportado áudio Opus e Vorbis.
viewer-part-whole = O servidor Gasho não permitiu ler o ficheiro a partir do meio
viewer-part-changed = O ficheiro mudou durante a leitura
viewer-pdf-broken = Não foi possível abrir o ficheiro. Não pode ser lido como PDF e pode estar danificado.
viewer-pdf-locked = Não é possível abrir porque está protegido por palavra-passe.
viewer-pdf-unknown-lock = Não é possível abrir este PDF porque o seu tipo de encriptação não é suportado.
viewer-page-not-shown = Não é possível mostrar esta página. { $why }
viewer-page-not-shown-zoomed = Não é possível mostrar esta página com este zoom. { $why }
viewer-page-timed-out = Ao fim de 30 segundos, a página ainda não estava desenhada, por isso o desenho foi interrompido.
viewer-page-stopped = O processo que desenha a página parou a meio.
viewer-page-drawing = A desenhar a página…
viewer-page-not-shown-short = Sem imagem
viewer-page-drawing-short = A desenhar…
viewer-word-broken = Não foi possível abrir o ficheiro. Não pode ser lido como ficheiro do Word e pode estar danificado ou noutro formato.
viewer-word-no-text = Não foi possível abrir o ficheiro. Não é possível ler nenhum texto. Pode estar danificado ou conter apenas imagens.
viewer-word-95 = Não foi possível abrir o ficheiro. Não é possível ler o texto de ficheiros criados no Word 95 em japonês e em alguns outros idiomas.
viewer-word-doc-note = Este ficheiro está num formato antigo do Word, por isso só são mostrados o texto e as tabelas. O original tem outro aspeto.
viewer-powerpoint-broken = Não foi possível abrir o ficheiro. Não pode ser lido como ficheiro do PowerPoint e pode estar danificado ou noutro formato.
viewer-powerpoint-empty = Este ficheiro não tem diapositivos.
viewer-powerpoint-ppt-note = Este ficheiro está num formato antigo do PowerPoint, por isso só é mostrado o texto dos diapositivos. O original tem outro aspeto.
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
viewer-chart-billions = Milhares de milhões
viewer-chart-trillions = Biliões
viewer-zoom = Zoom
viewer-zoom-in = Ampliar
viewer-zoom-out = Reduzir
viewer-zoom-width = Ajustar à largura
viewer-zoom-width-tip = Ajustar a largura das páginas à da moldura
viewer-zoom-whole = Ajustar diapositivo
viewer-zoom-whole-tip = Ajustar o diapositivo inteiro à moldura
viewer-slide-previous = Diapositivo anterior
viewer-slide-next = Diapositivo seguinte
viewer-excel-locked = Não é possível abrir porque está protegido, por exemplo com palavra-passe.
viewer-excel-broken = Não foi possível abrir o ficheiro. Está danificado ou não é um ficheiro do Excel.
viewer-excel-too-wide = Não é possível mostrar porque as células ocupam um intervalo demasiado grande. Prima “Abrir noutra aplicação” para o abrir no Excel ou numa aplicação semelhante.
viewer-sheet-empty = Esta folha não tem células para mostrar.
viewer-sheet-not-read = Não foi possível ler esta folha. Prima “Abrir noutra aplicação” para a ver.
viewer-sheet-timed-out = Ao fim de 30 segundos, esta folha ainda não tinha sido lida, por isso a leitura foi interrompida. Prima “Abrir noutra aplicação” para a ver.
viewer-table-cut = A tabela é grande, por isso só são mostradas as linhas 1–{ $count }.
viewer-table-cut-in-row = A tabela é grande, por isso só são mostradas as linhas 1–{ $count }, a última em parte.
viewer-table-cell = Linha { $row } · { $column }

viewer-database-not-sqlite = Não foi possível abrir o ficheiro. Está encriptado ou não é uma base de dados SQLite.
viewer-database-broken = Não foi possível abrir o ficheiro. Está danificado e não pode ser lido.
viewer-database-no-tables = Esta base de dados não tem tabelas.
viewer-database-table-unread = Não foi possível ler as linhas desta tabela.
viewer-database-wal = Esta base de dados está no modo WAL. As linhas acabadas de escrever podem ainda não aparecer.
viewer-database-rows = { $count ->
    [one] { $count } linha
   *[other] { $count } linhas
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ linha
   *[other] { $count }+ linhas
}
viewer-database-rows-cut = Algumas linhas não são mostradas porque têm valores grandes.
viewer-database-rows-unread = Não foi possível ler algumas linhas.
viewer-database-cell-unread = Não é possível ler
viewer-database-cell-text = Texto, { $size }
viewer-database-cell-binary = Binário, { $size }
