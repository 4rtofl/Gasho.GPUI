# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Otwórz w przeglądarce plików
viewer-close = Zamknij (Esc)
viewer-open-elsewhere = Otwórz w innej aplikacji
viewer-open-elsewhere-tip = Zapisz na tym urządzeniu tylko do odczytu i otwórz w domyślnej aplikacji systemu
viewer-opening = Otwieranie…
viewer-opened = Plik przekazano innej aplikacji. Jeśli się nie otworzy, otwórz zapisany plik samodzielnie: { $file }
viewer-not-opened = Nie udało się otworzyć pliku w innej aplikacji: { $error }
viewer-folder-not-made = Nie udało się utworzyć folderu do zapisu: { $error }
viewer-save = Zapisz
viewer-save-tip = Zapisz na tym urządzeniu
viewer-save-tip-busy = Trwa zapisywanie innego pliku. Ten będzie można zapisać po zakończeniu.
viewer-saving = Zapisywanie…
viewer-kind = Plik { $extension }
viewer-kind-unknown = Plik
viewer-loading = Wczytywanie…
viewer-empty = Ten plik jest pusty.
viewer-offline = Serwer roboczy jest offline, więc nie można odczytać pliku. Otwórz go ponownie, gdy serwer się połączy.
viewer-too-large = Ten plik ma ponad 50 MB, więc jego zawartość nie jest wyświetlana. Naciśnij „Zapisz”, aby zapisać go na tym urządzeniu.
viewer-text-too-large = Ten plik jest za duży, więc jego zawartość nie jest wyświetlana. Tekst może mieć do 1 MB.
viewer-not-shown = Nie można wyświetlić zawartości plików w tym formacie.
viewer-not-shown-large = Nie można wyświetlić zawartości plików w tym formacie. (Pliki tekstowe mogą mieć do 1 MB.)
viewer-not-text = Nie można wyświetlić zawartości, bo nie da się jej odczytać jako tekstu UTF-8. Plik ma inne kodowanie albo nie jest tekstem.
viewer-reader-stopped = Nie udało się otworzyć pliku. Proces odczytujący zawartość zatrzymał się w trakcie.
viewer-timed-out = Nie udało się otworzyć pliku. Zawartości nie odczytano w ciągu 30 sekund, więc odczyt przerwano.
viewer-given-up = Odczyt pliku przerwano.

## A 3D model

viewer-model-broken = Nie udało się otworzyć pliku, bo jest uszkodzony.
viewer-model-empty = Nie można wyświetlić, bo plik nie zawiera powierzchni 3D.
viewer-model-too-fine = Nie można wyświetlić, bo model jest zbyt szczegółowy.
viewer-model-too-complex = Nie można wyświetlić, bo model jest zbyt złożony.
viewer-model-version = Nie można wyświetlić plików glTF { $version }. Obsługiwana jest tylko wersja 2.
viewer-model-needs = Nie można wyświetlić, bo plik używa nieobsługiwanego rozszerzenia { $name }.
viewer-model-elsewhere = Nie można wyświetlić, bo część zawartości jest w innym pliku.
viewer-model-size = Głębokość { $depth } × szerokość { $width } × wysokość { $height }
viewer-model-size-meters = Głębokość { $depth } × szerokość { $width } × wysokość { $height } m
viewer-model-size-tip = Plik nie podaje jednostki długości ani tego, gdzie jest góra. Większość programów do druku 3D odczytuje długości w mm. Model jest wyświetlany z osią { $up } w górę.
viewer-model-size-meters-tip = Długości są odczytywane w metrach, jak określa glTF. Niektóre programy eksportują je w mm bez przeliczania.
viewer-model-triangles = Trójkąty: { $count }
viewer-model-pictures-missing = Tekstury, których nie można odczytać, są wyświetlane jako jednolite kolory.
viewer-model-front = Przód
viewer-model-front-tip = Pokaż z przodu, z całym modelem w widoku
viewer-model-top = Góra
viewer-model-top-tip = Pokaż z góry, z całym modelem w widoku
viewer-model-side = Bok
viewer-model-side-tip = Pokaż z prawej, z całym modelem w widoku
viewer-model-flat-tip = Model jest płaski i z tej strony go nie widać

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Nie podano nazwy
viewer-font-weight = Grubość
viewer-font-weights = { $min }–{ $max } (pokazano: { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Autor
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Licencja
viewer-font-not-said = Nie podano
viewer-font-field = Wpisz przykładowy tekst
viewer-font-absent = Brak w tej czcionce: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = litery łacińskie
viewer-font-digits = cyfry
viewer-font-hiragana = hiragana
viewer-font-kanji = kanji
viewer-font-missing = □ oznacza znak, którego nie ma w tej czcionce.
viewer-font-colored = Znaków rysowanych w kolorze lub jako obrazy nie można wyświetlić poprawnie.
viewer-font-broken = Nie udało się otworzyć pliku. Jest uszkodzony albo nie jest plikiem czcionki.
viewer-font-only-images = Nie można wyświetlić czcionek, których znaki są obrazami.
viewer-font-too-detailed = Nie można wyświetlić tej czcionki, bo kształty jej znaków są zbyt szczegółowe.
viewer-font-text-too-long = Nie można wyświetlić tak długiego tekstu, bo kształty znaków czcionki są szczegółowe. Spróbuj z krótszym tekstem.

viewer-book-broken = Nie udało się otworzyć pliku. Jest uszkodzony albo nie jest plikiem EPUB.
viewer-book-drm = Nie można otworzyć tego e-booka, bo jest chroniony przez DRM, który uniemożliwia kopiowanie.
viewer-book-no-chapter = Nie można wyświetlić tekstu, bo pliku tego rozdziału nie da się odczytać.
viewer-book-empty-chapter = W tym rozdziale nie ma tekstu do wyświetlenia.
viewer-book-broken-chapter = Plik tego rozdziału jest uszkodzony, więc widać tylko część, którą udało się odczytać.
viewer-book-long-chapter = Ten rozdział jest długi, więc widać tylko jego pierwszą część.
viewer-book-many-pictures = Niektórych obrazów nie widać, bo w tym rozdziale jest ich dużo lub ich rysowanie trwa zbyt długo.
viewer-book-no-picture = Nie można wyświetlić obrazu
viewer-book-no-picture-named = Nie można wyświetlić obrazu: { $name }
viewer-book-chapter = Rozdział { $number }
viewer-book-contents = Spis treści
viewer-book-text = Tekst
viewer-book-previous = Poprzedni rozdział
viewer-book-next = Następny rozdział
viewer-book-smaller = Zmniejsz tekst
viewer-book-larger = Powiększ tekst

viewer-json-search = Szukaj w nazwach i wartościach
viewer-json-not-found = Nie znaleziono
viewer-json-previous = Poprzedni
viewer-json-next = Następny
viewer-json-copy-path = Kopiuj ścieżkę
viewer-json-copy-value = Kopiuj wartość
viewer-json-copied = Skopiowano
viewer-json-line-broken = Nie można odczytać jako JSON
viewer-json-broken = Błędna składnia JSON w wierszu { $line }. Plik jest wyświetlany jako tekst.
viewer-json-broken-large = Błędna składnia JSON w wierszu { $line }. Jako tekst można wyświetlić tylko pliki do 1 MB.
viewer-json-too-many = Plik ma ponad 600 000 elementów, więc jego zawartość nie jest wyświetlana.
viewer-json-too-large = Plik jest zbyt duży, więc jego zawartość nie jest wyświetlana. JSON może mieć do 10 MB.
viewer-diagram-name = Diagram Mermaid
viewer-diagram-reading = Rysowanie diagramu…
viewer-diagram-scale = Powiększenie
viewer-diagram-fit = Dopasuj
viewer-diagram-fit-tip = Przywróć rozmiar, w którym widać cały diagram
viewer-diagram-large = Powiększ
viewer-diagram-large-tip = Pokaż w całym oknie
viewer-diagram-save = Zapisz jako obraz
viewer-diagram-save-tip = Zapisz diagram na tym urządzeniu jako obraz PNG
viewer-diagram-saved = Zapisano: { $file }
viewer-diagram-not-saved = Nie udało się zapisać: { $error }
viewer-diagram-no-picture = Nie udało się utworzyć z niego obrazu
viewer-diagram-no-dialog = Nie udało się otworzyć okna zapisywania: { $error }
viewer-diagram-not-painted = Nie udało się narysować diagramu.
viewer-diagram-too-large = Diagram jest zbyt duży, aby go narysować. Jest wyświetlany jako tekst.
viewer-diagram-too-long = Rysowanie diagramu trwało zbyt długo, więc je przerwano. Diagram jest wyświetlany jako tekst.
viewer-diagram-failed = Nie udało się narysować diagramu. Jest wyświetlany jako tekst.
viewer-mermaid-no-kind = Nie można narysować diagramu, bo nie zaczyna się od swojego typu, np. flowchart. Jest wyświetlany jako tekst.
viewer-mermaid-other-kind = Można rysować tylko schematy blokowe i diagramy sekwencji. Ten diagram ({ $kind }) jest wyświetlany jako tekst.
viewer-mermaid-not-yet = Nie można narysować diagramu, bo używa składni, która nie jest jeszcze obsługiwana. Jest wyświetlany jako tekst.
viewer-mermaid-broken = Błędna składnia Mermaid. Diagram jest wyświetlany jako tekst.
viewer-mermaid-broken-at = Błędna składnia Mermaid w wierszu { $line }. Diagram jest wyświetlany jako tekst.
viewer-mermaid-too-large = Plik jest zbyt duży, więc jego zawartość nie jest wyświetlana. Diagram Mermaid może mieć do 1 MB.
viewer-notebook-not-one = To nie jest poprawny Jupyter Notebook. Plik jest wyświetlany jako tekst.
viewer-notebook-not-one-large = To nie jest poprawny Jupyter Notebook. Jako tekst można wyświetlić tylko pliki do 1 MB.
viewer-notebook-old = Ten Jupyter Notebook ma stary format (nbformat 3 lub starszy), więc nie można go wyświetlić w komórkach. Plik jest wyświetlany jako tekst.
viewer-notebook-old-large = Ten Jupyter Notebook ma stary format (nbformat 3 lub starszy), więc nie można go wyświetlić w komórkach. Jako tekst można wyświetlić tylko pliki do 1 MB.
viewer-notebook-empty = Ten notatnik nie ma komórek.
viewer-notebook-more-cells = { $count ->
    [one] Notatnik jest duży, więc nie widać jeszcze { $count } komórki.
    [few] Notatnik jest duży, więc nie widać jeszcze { $count } komórek.
    [many] Notatnik jest duży, więc nie widać jeszcze { $count } komórek.
   *[other] Notatnik jest duży, więc nie widać jeszcze { $count } komórki.
}
viewer-notebook-large-cell = Ta komórka jest za duża, więc nie jest wyświetlana.
viewer-notebook-more-results = { $count ->
    [one] Wyników jest za dużo, więc nie widać jeszcze { $count } wyniku.
    [few] Wyników jest za dużo, więc nie widać jeszcze { $count } wyników.
    [many] Wyników jest za dużo, więc nie widać jeszcze { $count } wyników.
   *[other] Wyników jest za dużo, więc nie widać jeszcze { $count } wyniku.
}
viewer-notebook-more-lines = { $count ->
    [one] Tekst jest za długi, więc nie widać jeszcze { $count } wiersza.
    [few] Tekst jest za długi, więc nie widać jeszcze { $count } wierszy.
    [many] Tekst jest za długi, więc nie widać jeszcze { $count } wierszy.
   *[other] Tekst jest za długi, więc nie widać jeszcze { $count } wiersza.
}
viewer-notebook-html-cell = Ta komórka to HTML, więc nie można tego tutaj wyświetlić.
viewer-notebook-html-cell-pictures = Ta komórka to HTML, więc tutaj widać tylko obrazy.
viewer-notebook-html-attachment = Ten załącznik to HTML, więc nie można tego tutaj wyświetlić.
viewer-notebook-html-attachment-pictures = Ten załącznik to HTML, więc tutaj widać tylko obrazy.
viewer-notebook-html-result = Ten wynik to HTML, więc nie można tego tutaj wyświetlić.
viewer-notebook-html-result-pictures = Ten wynik to HTML, więc tutaj widać tylko obrazy.
viewer-notebook-attachment-not-shown = Tego załącznika ({ $type }) nie można tutaj wyświetlić.
viewer-notebook-result-not-shown = Tego wyniku ({ $type }) nie można tutaj wyświetlić.
viewer-notebook-picture-too-large = Obraz jest za duży, aby go wyświetlić.
viewer-notebook-picture-not-read = Nie udało się wyświetlić obrazu.
viewer-frames-play = Odtwórz
viewer-frames-stop = Zatrzymaj
viewer-frame-previous = Poprzednia klatka
viewer-frame-next = Następna klatka

viewer-play = Odtwórz
viewer-pause = Wstrzymaj
viewer-sound-not-played = Nie można odtworzyć dźwięku. { $why }
viewer-sound-broken = Nie można odtworzyć tego dźwięku. Plik jest uszkodzony lub jego format nie jest obsługiwany.
viewer-sound-timed-out = Dźwięku nie odczytano w ciągu 30 sekund, więc odczyt przerwano.
viewer-sound-reader-stopped = Proces odczytujący dźwięk zatrzymał się w trakcie.
viewer-sound-no-device = Nie znaleziono urządzenia wyjściowego audio.
viewer-sound-device-busy = Inna aplikacja używa urządzenia wyjściowego audio.
viewer-sound-device-failed = Nie udało się użyć urządzenia wyjściowego audio ({ $error }).
viewer-sound-no-library = Na tym urządzeniu brakuje biblioteki do odtwarzania dźwięku (libasound.so.2).
viewer-archive-facts = Pliki: { $count } · po rozpakowaniu { $size }
viewer-archive-cut = Plików jest zbyt dużo, więc widać tylko wiersze 1–{ $count }.
viewer-archive-empty = W tym archiwum nie ma plików.
viewer-archive-password = Nie można otworzyć, bo plik jest chroniony hasłem.
viewer-archive-unsupported = Nie można otworzyć, bo plik skompresowano nieobsługiwaną metodą.
viewer-archive-too-much-memory = Nie można otworzyć, bo wymagałoby to zbyt dużo pamięci.
viewer-archive-split = Nie można otworzyć, bo to tylko część podzielonego archiwum.
viewer-archive-broken = Nie udało się otworzyć pliku. Nie da się go odczytać jako archiwum i może być uszkodzony.
viewer-archive-broken-file = Nie udało się wypakować pliku z archiwum. Może być uszkodzony.
viewer-archive-no-file = Nie można otworzyć, bo to link lub inny element bez własnej zawartości.
viewer-mail-facts = Załączniki: { $count }
viewer-mail-no-subject = (Bez tematu)
viewer-mail-from = Od
viewer-mail-to = Do
viewer-mail-cc = Cc
viewer-mail-date = Data
viewer-mail-unnamed = Załącznik { $number }{ $extension }
viewer-mail-no-body = W tej wiadomości e-mail nie ma tekstu.
viewer-mail-only-rtf = Nie można wyświetlić tekstu, bo jest w nieobsługiwanym formacie (RTF).
viewer-mail-sealed = Nie można wyświetlić tekstu, bo jest zaszyfrowany lub podpisany cyfrowo (S/MIME lub PGP).
viewer-mail-cut = Tekst jest długi, więc widać tylko pierwszy 1 MB.
viewer-mail-broken = Nie udało się otworzyć pliku. Nie da się go odczytać jako e-maila i może być uszkodzony.
viewer-mail-broken-file = Nie udało się wyodrębnić pliku z e-maila. Może być uszkodzony.
viewer-mail-no-contents = W e-mailu nie ma zawartości tego pliku.
viewer-mail-embedded = Nie można wyodrębnić, bo to rysunek lub tabela osadzona w tekście.
viewer-image-broken = Nie udało się wyświetlić obrazu. Może być uszkodzony.
viewer-image-too-large = Obraz jest zbyt duży, więc nie jest wyświetlany.
viewer-inner-save-timed-out = Zapisywanie nie skończyło się w ciągu 10 minut, więc je przerwano.
viewer-inner-save-stopped = Proces wypakowujący plik zatrzymał się w trakcie.
viewer-video-press = { $name } (naciśnij, aby odtworzyć)
viewer-full-screen = Pełny ekran
viewer-full-screen-leave = Zamknij pełny ekran
viewer-video-broken = Nie można odtworzyć tego filmu. Plik jest uszkodzony lub jego format nie jest obsługiwany.
viewer-video-no-picture = W tym pliku nie ma obrazu wideo.
viewer-video-codec = Nie można odtworzyć tego filmu. Wideo { $what } nie jest obsługiwane.
viewer-video-codec-in-webm = Nie można odtworzyć tego filmu. Wideo { $what } w pliku webm nie jest obsługiwane.
viewer-video-h264-not-here = Nie można odtworzyć tego filmu. W tym systemie nie można odtwarzać wideo H.264. Być może otworzy je inna aplikacja.
viewer-video-h264-no-media-foundation = Nie można odtworzyć tego filmu. W tym systemie Windows brakuje funkcji odtwarzającej wideo H.264 (Media Foundation).
viewer-video-h264-refused = Nie można odtworzyć tego filmu. macOS nie może odtworzyć zawartego w nim wideo H.264 ({ $what }).
viewer-video-timed-out = Filmu nie odczytano w ciągu 30 sekund, więc odczyt przerwano.
viewer-video-reader-stopped = Proces odczytujący film zatrzymał się w trakcie.
viewer-video-silent = Nie można odtworzyć dźwięku. { $why }
viewer-video-sound-codec = Brak dźwięku. Dźwięk { $what } nie jest obsługiwany.
viewer-video-sound-unknown = Brak dźwięku. Dźwięk w tym formacie nie jest obsługiwany.
viewer-video-sound-aac = Brak dźwięku. Ten rodzaj dźwięku AAC nie jest obsługiwany.
viewer-video-sound-aac-channels = Brak dźwięku. Dźwięk AAC z 3 lub większą liczbą kanałów nie jest obsługiwany.
viewer-video-sound-not-aac = Brak dźwięku. Dźwięk inny niż AAC nie jest obsługiwany.
viewer-video-sound-opus = Brak dźwięku. Ten dźwięk Opus nie jest obsługiwany.
viewer-video-sound-opus-channels = Brak dźwięku. Dźwięk Opus z 3 lub większą liczbą kanałów nie jest obsługiwany.
viewer-video-sound-vorbis = Brak dźwięku. Ten dźwięk Vorbis nie jest obsługiwany.
viewer-video-sound-in-webm = Brak dźwięku. Dźwięk inny niż Opus i Vorbis nie jest obsługiwany.
viewer-part-whole = Serwer Gasho nie pozwolił czytać pliku od środka
viewer-part-changed = Plik zmienił się podczas odczytu
viewer-pdf-broken = Nie udało się otworzyć pliku. Nie da się go odczytać jako PDF i może być uszkodzony.
viewer-pdf-locked = Nie można otworzyć, bo plik jest chroniony hasłem.
viewer-pdf-unknown-lock = Nie można otworzyć tego pliku PDF, bo jego sposób szyfrowania nie jest obsługiwany.
viewer-page-not-shown = Nie można wyświetlić tej strony. { $why }
viewer-page-not-shown-zoomed = Nie można wyświetlić tej strony przy tym powiększeniu. { $why }
viewer-page-timed-out = Strony nie narysowano w ciągu 30 sekund, więc rysowanie przerwano.
viewer-page-stopped = Proces rysujący stronę zatrzymał się w trakcie.
viewer-page-drawing = Rysowanie strony…
viewer-page-not-shown-short = Nie można narysować
viewer-page-drawing-short = Rysowanie…
viewer-word-broken = Nie udało się otworzyć pliku. Nie da się go odczytać jako pliku Worda i może być uszkodzony lub w innym formacie.
viewer-word-no-text = Nie udało się otworzyć pliku. Nie da się odczytać z niego tekstu. Może być uszkodzony lub zawierać tylko obrazy.
viewer-word-95 = Nie udało się otworzyć pliku. Nie da się odczytać tekstu z plików utworzonych w Wordzie 95 po japońsku i w niektórych innych językach.
viewer-word-doc-note = Plik ma stary format Worda, więc widać tylko tekst i tabele. Oryginał wygląda inaczej.
viewer-powerpoint-broken = Nie udało się otworzyć pliku. Nie da się go odczytać jako pliku PowerPointa i może być uszkodzony lub w innym formacie.
viewer-powerpoint-empty = W tym pliku nie ma slajdów.
viewer-powerpoint-ppt-note = Plik ma stary format PowerPointa, więc widać tylko tekst slajdów. Oryginał wygląda inaczej.
viewer-chart-not-shown = Nie można pokazać tego wykresu.
viewer-chart-title = Tytuł wykresu
viewer-chart-axis-title = Tytuł osi
viewer-chart-series = Seria { $number }
viewer-chart-hundreds = Setki
viewer-chart-thousands = Tysiące
viewer-chart-ten-thousands = Dziesiątki tysięcy
viewer-chart-hundred-thousands = Setki tysięcy
viewer-chart-millions = Miliony
viewer-chart-ten-millions = Dziesiątki milionów
viewer-chart-hundred-millions = Setki milionów
viewer-chart-billions = Miliardy
viewer-chart-trillions = Biliony
viewer-zoom = Powiększenie
viewer-zoom-in = Powiększ
viewer-zoom-out = Pomniejsz
viewer-zoom-width = Dopasuj do szerokości
viewer-zoom-width-tip = Dopasuj szerokość stron do ramki
viewer-zoom-whole = Cały slajd
viewer-zoom-whole-tip = Dopasuj cały slajd do ramki
viewer-slide-previous = Poprzedni slajd
viewer-slide-next = Następny slajd
viewer-excel-locked = Nie można otworzyć, bo plik jest chroniony, na przykład hasłem.
viewer-excel-broken = Nie udało się otworzyć pliku. Jest uszkodzony albo nie jest plikiem Excela.
viewer-excel-too-wide = Nie można wyświetlić, bo komórki zajmują zbyt duży zakres. Naciśnij „Otwórz w innej aplikacji”, aby otworzyć plik w Excelu lub podobnej aplikacji.
viewer-sheet-empty = W tym arkuszu nie ma komórek do wyświetlenia.
viewer-sheet-not-read = Nie udało się odczytać tego arkusza. Naciśnij „Otwórz w innej aplikacji”, aby go zobaczyć.
viewer-sheet-timed-out = Tego arkusza nie odczytano w ciągu 30 sekund, więc odczyt przerwano. Naciśnij „Otwórz w innej aplikacji”, aby go zobaczyć.
viewer-table-cut = Tabela jest duża, więc widać tylko wiersze 1–{ $count }.
viewer-table-cut-in-row = Tabela jest duża, więc widać tylko wiersze 1–{ $count }, ostatni częściowo.
viewer-table-cell = Wiersz { $row } · { $column }

viewer-database-not-sqlite = Nie udało się otworzyć pliku. Jest zaszyfrowany albo nie jest bazą danych SQLite.
viewer-database-broken = Nie udało się otworzyć pliku. Jest uszkodzony, więc nie można go odczytać.
viewer-database-no-tables = Ta baza danych nie ma tabel.
viewer-database-table-unread = Nie udało się odczytać wierszy tej tabeli.
viewer-database-wal = Ta baza danych jest w trybie WAL. Dopiero co zapisane wiersze mogą jeszcze nie być widoczne.
viewer-database-rows = { $count ->
    [one] { $count } wiersz
    [few] { $count } wiersze
    [many] { $count } wierszy
   *[other] { $count } wiersza
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ wiersz
    [few] { $count }+ wiersze
    [many] { $count }+ wierszy
   *[other] { $count }+ wiersza
}
viewer-database-rows-cut = Niektóre wiersze nie są wyświetlane, bo zawierają duże wartości.
viewer-database-rows-unread = Niektórych wierszy nie udało się odczytać.
viewer-database-cell-unread = Nie można odczytać
viewer-database-cell-text = Tekst, { $size }
viewer-database-cell-binary = Dane binarne, { $size }
