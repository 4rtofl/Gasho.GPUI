# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Görüntüleyicide aç
viewer-close = Kapat (Esc)
viewer-open-elsewhere = Başka bir uygulamada aç
viewer-open-elsewhere-tip = Bu cihaza salt okunur olarak kaydet ve işletim sisteminin varsayılan uygulamasında aç
viewer-opening = Açılıyor…
viewer-opened = Dosya başka bir uygulamaya verildi. Açılmazsa kaydedilen dosyayı kendiniz açın: { $file }
viewer-not-opened = Dosya başka bir uygulamada açılamadı: { $error }
viewer-folder-not-made = Kaydetmek için klasör oluşturulamadı: { $error }
viewer-save = Kaydet
viewer-save-tip = Bu cihaza kaydet
viewer-save-tip-busy = Başka bir dosya kaydediliyor. Bitince bunu kaydedebilirsiniz.
viewer-saving = Kaydediliyor…
viewer-kind = { $extension } dosyası
viewer-kind-unknown = Dosya
viewer-loading = Yükleniyor…
viewer-empty = Bu dosya boş.
viewer-offline = İş sunucusu çevrimdışı olduğundan dosya okunamıyor. Sunucu bağlanınca yeniden açın.
viewer-too-large = Bu dosya 50 MB sınırından büyük olduğundan içeriği gösterilmiyor. Bu cihaza kaydetmek için “Kaydet” düğmesine basın.
viewer-text-too-large = Bu dosya çok büyük olduğundan içeriği gösterilmiyor. Metin en fazla 1 MB olabilir.
viewer-not-shown = Bu biçimdeki dosyaların içeriği gösterilemiyor.
viewer-not-shown-large = Bu biçimdeki dosyaların içeriği gösterilemiyor. (Metin dosyaları en fazla 1 MB olabilir.)
viewer-not-text = UTF-8 metni olarak okunamadığından içerik gösterilemiyor. Dosyanın kodlaması farklı ya da dosya metin değil.
viewer-reader-stopped = Dosya açılamadı. İçeriği okuyan işlem yarıda durdu.
viewer-timed-out = Dosya açılamadı. İçerik 30 saniyede okunamadığından okuma durduruldu.
viewer-given-up = Dosyanın okunması durduruldu.

## A 3D model

viewer-model-broken = Dosya bozuk olduğundan açılamadı.
viewer-model-empty = Dosyada 3D yüzey olmadığından gösterilemiyor.
viewer-model-too-fine = Model çok ayrıntılı olduğundan gösterilemiyor.
viewer-model-too-complex = Model çok karmaşık olduğundan gösterilemiyor.
viewer-model-version = glTF { $version } dosyaları gösterilemiyor. Yalnızca sürüm 2 destekleniyor.
viewer-model-needs = Dosya, desteklenmeyen { $name } uzantısını kullandığından gösterilemiyor.
viewer-model-elsewhere = İçeriğin bir bölümü başka bir dosyada olduğundan gösterilemiyor.
viewer-model-size = Derinlik { $depth } × genişlik { $width } × yükseklik { $height }
viewer-model-size-meters = Derinlik { $depth } × genişlik { $width } × yükseklik { $height } m
viewer-model-size-tip = Dosyada uzunlukların birimi de hangi yönün yukarı olduğu da belirtilmiyor. 3D baskı yazılımlarının çoğu uzunlukları mm olarak okur. Model, { $up } ekseni yukarı bakacak şekilde gösteriliyor.
viewer-model-size-meters-tip = Uzunluklar, glTF’nin belirttiği gibi metre olarak okunur. Bazı yazılımlar bunları dönüştürmeden mm olarak dışa aktarır.
viewer-model-triangles = Üçgen: { $count }
viewer-model-pictures-missing = Okunamayan dokular düz renk olarak gösteriliyor.
viewer-model-front = Ön
viewer-model-front-tip = Önden, modelin tamamı görünecek şekilde göster
viewer-model-top = Üst
viewer-model-top-tip = Üstten, modelin tamamı görünecek şekilde göster
viewer-model-side = Yan
viewer-model-side-tip = Sağdan, modelin tamamı görünecek şekilde göster
viewer-model-flat-tip = Model düz olduğundan bu yönden görünmez

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Ad belirtilmemiş
viewer-font-weight = Kalınlık
viewer-font-weights = { $min }–{ $max } (gösterilen: { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Hazırlayan
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Lisans
viewer-font-not-said = Belirtilmemiş
viewer-font-field = Örnek metin yazın
viewer-font-absent = Bu yazı tipinde yok: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = Latin harfleri
viewer-font-digits = rakamlar
viewer-font-hiragana = hiragana
viewer-font-kanji = kanji
viewer-font-missing = □, bu yazı tipinde olmayan bir karakteri gösterir.
viewer-font-colored = Renkli ya da görüntü olarak çizilen karakterler doğru gösterilemiyor.
viewer-font-broken = Dosya açılamadı. Dosya bozuk ya da bir yazı tipi dosyası değil.
viewer-font-only-images = Karakterleri görüntü olan yazı tipleri gösterilemiyor.
viewer-font-too-detailed = Karakterleri çok ayrıntılı olduğundan bu yazı tipi gösterilemiyor.
viewer-font-text-too-long = Yazı tipinin karakterleri ayrıntılı olduğundan bu uzunlukta bir metin gösterilemiyor. Daha kısa bir metin deneyin.

viewer-book-broken = Dosya açılamadı. Dosya bozuk ya da bir EPUB dosyası değil.
viewer-book-drm = Bu e-kitap, kopyalamayı engelleyen DRM ile korunduğundan açılamıyor.
viewer-book-no-chapter = Bu bölümün dosyası okunamadığından metin gösterilemiyor.
viewer-book-empty-chapter = Bu bölümde gösterilecek metin yok.
viewer-book-broken-chapter = Bu bölümün dosyası bozuk olduğundan yalnızca okunabilen kısmı gösteriliyor.
viewer-book-long-chapter = Bu bölüm uzun olduğundan yalnızca ilk kısmı gösteriliyor.
viewer-book-many-pictures = Bu bölümde çok görsel olduğundan ya da çizilmeleri çok uzun sürdüğünden bazı görseller gösterilmiyor.
viewer-book-no-picture = Görsel gösterilemiyor
viewer-book-no-picture-named = Görsel gösterilemiyor: { $name }
viewer-book-chapter = Bölüm { $number }
viewer-book-contents = İçindekiler
viewer-book-text = Metin
viewer-book-previous = Önceki bölüm
viewer-book-next = Sonraki bölüm
viewer-book-smaller = Metni küçült
viewer-book-larger = Metni büyüt

viewer-json-search = Adlarda ve değerlerde ara
viewer-json-not-found = Bulunamadı
viewer-json-previous = Önceki
viewer-json-next = Sonraki
viewer-json-copy-path = Yolu kopyala
viewer-json-copy-value = Değeri kopyala
viewer-json-copied = Kopyalandı
viewer-json-line-broken = JSON olarak okunamıyor
viewer-json-broken = { $line }. satırda JSON söz dizimi hatalı. Dosya metin olarak gösteriliyor.
viewer-json-broken-large = { $line }. satırda JSON söz dizimi hatalı. Yalnızca 1 MB’a kadar olan dosyalar metin olarak gösterilebilir.
viewer-json-too-many = Bu dosyada 600.000’den fazla öğe var, bu yüzden içeriği gösterilmiyor.
viewer-json-too-large = Bu dosya çok büyük, bu yüzden içeriği gösterilmiyor. JSON en fazla 10 MB olabilir.
viewer-notebook-not-one = Bu, geçerli bir Jupyter Notebook değil. Dosya metin olarak gösteriliyor.
viewer-notebook-not-one-large = Bu, geçerli bir Jupyter Notebook değil. Yalnızca 1 MB’a kadar olan dosyalar metin olarak gösterilebilir.
viewer-notebook-old = Bu Jupyter Notebook eski bir biçimde (nbformat 3 veya öncesi) olduğundan hücreler hâlinde gösterilemiyor. Dosya metin olarak gösteriliyor.
viewer-notebook-old-large = Bu Jupyter Notebook eski bir biçimde (nbformat 3 veya öncesi) olduğundan hücreler hâlinde gösterilemiyor. Yalnızca 1 MB’a kadar olan dosyalar metin olarak gösterilebilir.
viewer-notebook-empty = Bu not defterinde hücre yok.
viewer-notebook-more-cells = { $count ->
    [one] Not defteri büyük olduğundan { $count } hücre daha gösterilmiyor.
   *[other] Not defteri büyük olduğundan { $count } hücre daha gösterilmiyor.
}
viewer-notebook-large-cell = Bu hücre çok büyük olduğundan gösterilmiyor.
viewer-notebook-more-results = { $count ->
    [one] Çok fazla sonuç olduğundan { $count } sonuç daha gösterilmiyor.
   *[other] Çok fazla sonuç olduğundan { $count } sonuç daha gösterilmiyor.
}
viewer-notebook-more-lines = { $count ->
    [one] Metin çok uzun olduğundan { $count } satır daha gösterilmiyor.
   *[other] Metin çok uzun olduğundan { $count } satır daha gösterilmiyor.
}
viewer-notebook-html-cell = Bu hücre HTML olduğundan burada gösterilemiyor.
viewer-notebook-html-cell-pictures = Bu hücre HTML olduğundan burada yalnızca görselleri gösteriliyor.
viewer-notebook-html-attachment = Bu ek HTML olduğundan burada gösterilemiyor.
viewer-notebook-html-attachment-pictures = Bu ek HTML olduğundan burada yalnızca görselleri gösteriliyor.
viewer-notebook-html-result = Bu sonuç HTML olduğundan burada gösterilemiyor.
viewer-notebook-html-result-pictures = Bu sonuç HTML olduğundan burada yalnızca görselleri gösteriliyor.
viewer-notebook-attachment-not-shown = Bu ek ({ $type }) burada gösterilemiyor.
viewer-notebook-result-not-shown = Bu sonuç ({ $type }) burada gösterilemiyor.
viewer-notebook-picture-too-large = Görsel, gösterilemeyecek kadar büyük.
viewer-notebook-picture-not-read = Görsel gösterilemedi.
viewer-frames-play = Oynat
viewer-frames-stop = Durdur
viewer-frame-previous = Önceki kare
viewer-frame-next = Sonraki kare

viewer-play = Oynat
viewer-pause = Duraklat
viewer-sound-not-played = Ses oynatılamıyor. { $why }
viewer-sound-broken = Bu ses oynatılamıyor. Dosya bozuk ya da biçimi desteklenmiyor.
viewer-sound-timed-out = Ses 30 saniyede okunamadığından okuma durduruldu.
viewer-sound-reader-stopped = Sesi okuyan işlem yarıda durdu.
viewer-sound-no-device = Ses çıkış aygıtı bulunamadı.
viewer-sound-device-busy = Ses çıkış aygıtını başka bir uygulama kullanıyor.
viewer-sound-device-failed = Ses çıkış aygıtı kullanılamadı ({ $error }).
viewer-sound-no-library = Ses oynatma kitaplığı (libasound.so.2) bu cihazda yok.
viewer-archive-facts = Dosya: { $count } · açıldığında { $size }
viewer-archive-cut = Çok fazla dosya olduğundan yalnızca 1–{ $count } arası satırlar gösteriliyor.
viewer-archive-empty = Bu arşivde hiç dosya yok.
viewer-archive-password = Parolayla korunduğundan açılamıyor.
viewer-archive-unsupported = Desteklenmeyen bir yöntemle sıkıştırıldığından açılamıyor.
viewer-archive-too-much-memory = Çok fazla bellek gerektireceğinden açılamıyor.
viewer-archive-split = Bölünmüş bir arşivin yalnızca bir parçası olduğundan açılamıyor.
viewer-archive-broken = Dosya açılamadı. Arşiv olarak okunamıyor, bozuk olabilir.
viewer-archive-broken-file = Dosya arşivden çıkarılamadı. Bozuk olabilir.
viewer-archive-no-file = Bağlantı gibi kendi içeriği olmayan bir öğe olduğundan açılamıyor.
viewer-mail-facts = Ekler: { $count }
viewer-mail-no-subject = (Konu yok)
viewer-mail-from = Kimden
viewer-mail-to = Kime
viewer-mail-cc = Cc
viewer-mail-date = Tarih
viewer-mail-unnamed = Ek { $number }{ $extension }
viewer-mail-no-body = Bu e-postada metin yok.
viewer-mail-only-rtf = Metin desteklenmeyen bir biçimde (RTF) olduğundan gösterilemiyor.
viewer-mail-sealed = Metin şifreli ya da dijital imzalı (S/MIME veya PGP) olduğundan gösterilemiyor.
viewer-mail-cut = Metin uzun olduğundan yalnızca ilk 1 MB gösteriliyor.
viewer-mail-broken = Dosya açılamadı. E-posta olarak okunamıyor, bozuk olabilir.
viewer-mail-broken-file = Dosya e-postadan çıkarılamadı. Bozuk olabilir.
viewer-mail-no-contents = Bu dosyanın içeriği e-postada yok.
viewer-mail-embedded = Metne gömülü bir şekil ya da tablo olduğundan çıkarılamıyor.
viewer-image-broken = Görsel gösterilemedi. Bozuk olabilir.
viewer-image-too-large = Görsel çok büyük olduğundan gösterilmiyor.
viewer-inner-save-timed-out = Kaydetme 10 dakikada bitmediğinden durduruldu.
viewer-inner-save-stopped = Dosyayı çıkaran işlem yarıda durdu.
viewer-video-press = { $name } (oynatmak için basın)
viewer-full-screen = Tam ekran
viewer-full-screen-leave = Tam ekrandan çık
viewer-video-broken = Bu video oynatılamıyor. Dosya bozuk ya da biçimi desteklenmiyor.
viewer-video-no-picture = Bu dosyada görüntü yok.
viewer-video-codec = Bu video oynatılamıyor. { $what } videosu desteklenmiyor.
viewer-video-codec-in-webm = Bu video oynatılamıyor. webm dosyasındaki { $what } videosu desteklenmiyor.
viewer-video-h264-not-here = Bu video oynatılamıyor. Bu işletim sisteminde H.264 videosu oynatılamıyor. Başka bir uygulama açabilir.
viewer-video-h264-no-media-foundation = Bu video oynatılamıyor. Bu Windows’ta H.264 videosunu oynatan özellik (Media Foundation) yok.
viewer-video-h264-refused = Bu video oynatılamıyor. macOS, dosyadaki H.264 videosunu oynatamıyor ({ $what }).
viewer-video-timed-out = Video 30 saniyede okunamadığından okuma durduruldu.
viewer-video-reader-stopped = Videoyu okuyan işlem yarıda durdu.
viewer-video-silent = Ses oynatılamıyor. { $why }
viewer-video-sound-codec = Ses yok. { $what } sesi desteklenmiyor.
viewer-video-sound-unknown = Ses yok. Bu biçimdeki ses desteklenmiyor.
viewer-video-sound-aac = Ses yok. Bu tür AAC sesi desteklenmiyor.
viewer-video-sound-aac-channels = Ses yok. 3 veya daha fazla kanallı AAC sesi desteklenmiyor.
viewer-video-sound-not-aac = Ses yok. AAC dışındaki sesler desteklenmiyor.
viewer-video-sound-opus = Ses yok. Bu Opus sesi desteklenmiyor.
viewer-video-sound-opus-channels = Ses yok. 3 veya daha fazla kanallı Opus sesi desteklenmiyor.
viewer-video-sound-vorbis = Ses yok. Bu Vorbis sesi desteklenmiyor.
viewer-video-sound-in-webm = Ses yok. Opus ve Vorbis dışındaki sesler desteklenmiyor.
viewer-part-whole = Gasho sunucusu dosyanın ortadan okunmasına izin vermedi
viewer-part-changed = Dosya okunurken değişti
viewer-pdf-broken = Dosya açılamadı. PDF olarak okunamıyor, bozuk olabilir.
viewer-pdf-locked = Parolayla korunduğundan açılamıyor.
viewer-pdf-unknown-lock = Şifreleme yöntemi desteklenmediğinden bu PDF açılamıyor.
viewer-page-not-shown = Bu sayfa gösterilemiyor. { $why }
viewer-page-not-shown-zoomed = Bu sayfa bu yakınlaştırma düzeyinde gösterilemiyor. { $why }
viewer-page-timed-out = Sayfa 30 saniyede çizilemediğinden çizim durduruldu.
viewer-page-stopped = Sayfayı çizen işlem yarıda durdu.
viewer-page-drawing = Sayfa çiziliyor…
viewer-page-not-shown-short = Çizilemiyor
viewer-page-drawing-short = Çiziliyor…
viewer-word-broken = Dosya açılamadı. Word dosyası olarak okunamıyor, bozuk ya da başka bir biçimde olabilir.
viewer-word-no-text = Dosya açılamadı. İçinden metin okunamıyor. Bozuk olabilir ya da yalnızca resim içeriyor olabilir.
viewer-word-95 = Dosya açılamadı. Word 95 ile Japonca ve bazı başka dillerde oluşturulan dosyaların metni okunamıyor.
viewer-word-doc-note = Bu dosya eski bir Word biçiminde olduğundan yalnızca metin ve tablolar gösteriliyor. Aslı farklı görünür.
viewer-powerpoint-broken = Dosya açılamadı. PowerPoint dosyası olarak okunamıyor, bozuk ya da başka bir biçimde olabilir.
viewer-powerpoint-empty = Bu dosyada hiç slayt yok.
viewer-powerpoint-ppt-note = Bu dosya eski bir PowerPoint biçiminde olduğundan yalnızca slaytların metni gösteriliyor. Aslı farklı görünür.
viewer-chart-not-shown = Bu grafik gösterilemiyor.
viewer-chart-title = Grafik Başlığı
viewer-chart-axis-title = Eksen Başlığı
viewer-chart-series = Seri { $number }
viewer-chart-hundreds = Yüzler
viewer-chart-thousands = Binler
viewer-chart-ten-thousands = On binler
viewer-chart-hundred-thousands = Yüz binler
viewer-chart-millions = Milyonlar
viewer-chart-ten-millions = On milyonlar
viewer-chart-hundred-millions = Yüz milyonlar
viewer-chart-billions = Milyarlar
viewer-chart-trillions = Trilyonlar
viewer-zoom = Yakınlaştırma düzeyi
viewer-zoom-in = Yakınlaştır
viewer-zoom-out = Uzaklaştır
viewer-zoom-width = Genişliğe sığdır
viewer-zoom-width-tip = Sayfaların genişliğini çerçeveye sığdır
viewer-zoom-whole = Slaydı sığdır
viewer-zoom-whole-tip = Slaydın tamamını çerçeveye sığdır
viewer-slide-previous = Önceki slayt
viewer-slide-next = Sonraki slayt
viewer-excel-locked = Dosya parola gibi bir yolla korunduğundan açılamıyor.
viewer-excel-broken = Dosya açılamadı. Dosya bozuk ya da bir Excel dosyası değil.
viewer-excel-too-wide = Hücreler çok geniş bir aralığı kapladığından gösterilemiyor. Excel’de veya benzer bir uygulamada açmak için “Başka bir uygulamada aç” düğmesine basın.
viewer-sheet-empty = Bu sayfada gösterilecek hücre yok.
viewer-sheet-not-read = Bu sayfa okunamadı. Görmek için “Başka bir uygulamada aç” düğmesine basın.
viewer-sheet-timed-out = Bu sayfa 30 saniyede okunamadığından okuma durduruldu. Görmek için “Başka bir uygulamada aç” düğmesine basın.
viewer-table-cut = Tablo büyük olduğundan yalnızca 1–{ $count } arası satırlar gösteriliyor.
viewer-table-cut-in-row = Tablo büyük olduğundan yalnızca 1–{ $count } arası satırlar gösteriliyor, son satır eksik.
viewer-table-cell = Satır { $row } · { $column }

viewer-database-not-sqlite = Dosya açılamadı. Şifrelenmiş ya da bir SQLite veritabanı değil.
viewer-database-broken = Dosya açılamadı. Hasarlı olduğu için okunamıyor.
viewer-database-no-tables = Bu veritabanında tablo yok.
viewer-database-table-unread = Bu tablonun satırları okunamadı.
viewer-database-wal = Bu veritabanı WAL modunda. Az önce yazılan satırlar henüz görünmeyebilir.
viewer-database-rows = { $count ->
    [one] { $count } satır
   *[other] { $count } satır
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ satır
   *[other] { $count }+ satır
}
viewer-database-rows-cut = Bazı satırlar büyük değerler içerdiği için gösterilmiyor.
viewer-database-rows-unread = Bazı satırlar okunamadı.
viewer-database-cell-unread = Okunamıyor
viewer-database-cell-text = Metin, { $size }
viewer-database-cell-binary = İkili, { $size }
