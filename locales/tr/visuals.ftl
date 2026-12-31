# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } sn
visuals-minutes-seconds = { $minutes } dk { $seconds } sn
visuals-minutes = { $minutes } dk
visuals-hours-minutes = { $hours } sa { $minutes } dk
visuals-hours = { $hours } sa

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Tabloyu göster
visuals-hide-table = Tabloyu gizle
visuals-copy-json = JSON’u kopyala
visuals-json-copied = Kopyalandı
visuals-source = Kaynak:{ " " }
visuals-being-made = Grafik hazırlanıyor…
visuals-being-made-named = Grafik hazırlanıyor… ({ $name })
visuals-not-drawn = Grafik çizilemedi
visuals-not-drawn-named = Grafik çizilemedi ({ $name })
visuals-more-reasons = { $count } tane daha
visuals-show-block = Özgün bloğu göster

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Veri yok
visuals-too-little-data = Yeterli veri yok
visuals-total = Toplam
visuals-unit = öğe
visuals-trend = Eğilim
visuals-traffic = Trafik
visuals-earnings = Kazanç
visuals-last-range = son{ " " }
visuals-share-of-total = toplamdaki payı { $share }
visuals-point = { $number }. nokta
visuals-nth = { $number }. nokta
visuals-since-previous-period = önceki döneme göre
visuals-item = Öğe
visuals-value = Değer
visuals-previous-value = Önceki
visuals-period = Dönem
visuals-share = Pay
visuals-date = Tarih
visuals-interval = Aralık
visuals-stage = Aşama
visuals-count = Sayı
visuals-of-previous-stage = Öncekine göre
visuals-of-first-stage = İlkine göre
visuals-revenue-source = Kaynak
visuals-amount = Tutar
visuals-since-previous = Önceki döneme göre
visuals-open = Açılış
visuals-high = Zirve
visuals-low = Dip
visuals-close = Son
visuals-volume = Hacim
visuals-conversion = toplam dönüşüm
visuals-biggest-drop = En büyük düşüş:{ " " }
visuals-to-next-stage = Sonraki aşamaya

## A chart of the prices of a stock

visuals-candles-no-price = Veri yok
visuals-candles-as-of = { $date } itibarıyla
visuals-candles-volume = { " " }· Hacim { $volume }
visuals-candles-waiting = Veri bekleniyor
visuals-candles-no-readout = OHLCV verisi yok
visuals-candles-loading = Veri yükleniyor…
visuals-candles-error = Grafik çizilemiyor
visuals-candles-all = Tümü
visuals-candles-zoom = Yakınlaştırmak için kaydır
visuals-candles-pan = Taşımak için sürükle
visuals-candles-reset = Sıfırlamak için çift tıkla
visuals-candles-reset-zoom = Yakınlaştırmayı sıfırla

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Toplam { $total }
visuals-table-range = Tabloda “{ $range }” aralığı gösteriliyor (diğerleri: { $others })
visuals-table-latest = { $count } noktadan yalnızca son { $shown } tanesi
visuals-table-range-latest = Tabloda “{ $range }” aralığı gösteriliyor (diğerleri: { $others }), { $count } noktadan yalnızca son { $shown } tanesi
visuals-table-days = { $from } – { $to }: toplam { $total }, { $count } gün etkin (tabloda en yoğun { $top } gün gösteriliyor)
visuals-table-tab = Tabloda “{ $range }” gösteriliyor
visuals-table-earnings = { $period }: toplam { $total }
visuals-table-earnings-previous = { $period }: toplam { $total } (önceki dönem: { $previous })
visuals-table-bars = Tabloda { $count } çubuktan son { $shown } tanesi gösteriliyor

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Satırlarda ara…
visuals-rows-count = { $count } satır
visuals-rows-selected = { $count } satır seçildi
visuals-rows-clear-selection = Temizle
visuals-rows-default-order = Sıralama: varsayılan sıra
visuals-rows-sort-by = Sıralama: { $column }
visuals-rows-no-results = Sonuç yok
visuals-rows-empty = Burada henüz bir şey yok.
visuals-rows-no-matches = “{ $query }” ile eşleşen satır yok.
visuals-rows-clear-search = Aramayı temizle
visuals-rows-showing = { $shown } / { $total } gösteriliyor
visuals-rows-show-more = { $count } tane daha göster

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Bir dize gerekli.
visuals-check-text = Boş olmayan bir dize olmalıdır.
visuals-check-number-missing = Bir sayı gerekli.
visuals-check-number = Sayı olmalıdır.
visuals-check-number-quoted = Bu sayı dize olarak yazılmış. Tırnak işaretlerini kaldırın.
visuals-check-number-from-zero = 0 veya daha büyük bir sayı olmalıdır.
visuals-check-amount = 0 veya daha büyük olmalıdır.
visuals-check-negative = Negatif değer içeremez.
visuals-check-text-or-number = Dize veya sayı olmalıdır.
visuals-check-flag = true veya false olmalıdır.
visuals-check-list-missing = Bir dizi gerekli.
visuals-check-list = Dizi olmalıdır.
visuals-check-list-short = En az { $count } öğe gerekir.
visuals-check-numbers = Sayılardan oluşan bir dizi olmalıdır.
visuals-check-texts = Dizelerden oluşan bir dizi olmalıdır.
visuals-check-object = Nesne olmalıdır.
visuals-check-shape = { $shape } biçiminde yazılmalıdır.
visuals-check-one-of = Şunlardan biri olmalıdır: { $values }.
visuals-check-unit = En fazla 8 karakterlik bir dize olmalıdır.
visuals-check-currency = JPY veya USD gibi üç harfli bir ISO 4217 kodu olmalıdır.
visuals-check-currency-unused = style değeri currency olmadığından para birimi kullanılmıyor.
visuals-check-digits = 0 ile 6 arasında bir tam sayı olmalıdır.
visuals-check-sorted = Tarihe göre sıralandı.
visuals-check-same-date = { $count } yinelenen tarih vardı, sonraki değerler tutuldu.
visuals-check-trend-short = { $count } sayıdan az olduğundan küçük çizgi çizilmiyor.
visuals-check-trend-labels = trend ile aynı sayıda öğe içermelidir.
visuals-check-trend-missing = Eğilim için sayılardan oluşan bir dizi gerekli.
visuals-check-bad-metric = “{ $name }”, artması kötü olan bir ölçüme benziyor. Öyleyse "goodWhen": "down" olarak ayarlayın.
visuals-check-bad-amount = “{ $name }”, artması kötü olan bir miktara benziyor. Öyleyse "goodWhen": "down" olarak ayarlayın.
visuals-check-bad-money = “{ $name }”, artması kötü olan bir para tutarına benziyor. Öyleyse "goodWhen": "down" olarak ayarlayın.
visuals-check-too-many = Hiçbir rengin iki kez kullanılmaması için en fazla 8 tane olabilir. Küçükleri “Diğer” altında toplayın.
visuals-check-many-stats = { $count } tane var. 5 veya daha fazlası tabloda daha kolay okunur.
visuals-check-many-series = 5’ten fazla seriyi renkle ayırt etmek zordur.
visuals-check-many-channels = 5’ten fazla kaynağı renkle ayırt etmek zordur.
visuals-check-many-bars = { $count } öğe var. 24’ten fazla öğe olunca grafiğin altındaki bazı etiketler gösterilmez.
visuals-check-many-slices = { $count } öğe var. 6 veya daha fazla öğenin açılarını ayırt etmek zor olduğundan bar-chart daha iyi bir seçimdir.
visuals-check-many-ranges = 5 veya daha fazla aralığın düğmeleri dar bir ekrana sığmaz.
visuals-check-many-points = { $count } nokta var. En fazla { $most } olabilir.
visuals-check-key-twice = “{ $key }” anahtarı iki kez kullanılmış.
visuals-check-no-value = Değer olmadığından 0 olarak çizilir.
visuals-check-no-series = Bu anahtar series içinde olmadığından çizilmez.
visuals-check-negative-bars = { $count } negatif değer var. Çubuk grafik bunları 0 olarak çizer; artış ve azalışları metinde veya tabloda gösterin.
visuals-check-negative-as-zero = Negatif değerler 0 olarak çizilir.
visuals-check-one-slice = Yalnızca 1 öğe var. Bir pay göstermek için kalanı da öğe yapın.
visuals-check-total-zero = Toplam 0 olduğundan çizilemez.
visuals-check-more-than-before = Bu, önceki aşamadan ({ $stage }) fazla olduğundan kayıp oranı negatif olur. Her aşamada azalan bir akış değilse bar-chart daha iyi bir seçimdir.
visuals-check-ranges = Şu biçimde yazılmalıdır: { "{" } "<aralık>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = “{ $range }” ranges içinde olmadığından ilk aralık gösterilir.
visuals-check-point = Şu biçimde yazılmalıdır: { "{" } "label", "values": { "{" } "<id>": sayı { "}" } { "}" }.
visuals-check-heatmap-unit = unit alanında neyin sayıldığı (“commit” veya “oturum” gibi) yazılırsa araç ipuçları daha kolay okunur.
visuals-check-heatmap-long = Yalnızca son 53 hafta çizilir.
visuals-check-heatmap-short = 2 haftadan kısa bir sürede örüntü görünmez. bar-chart daha iyi bir seçimdir.
visuals-check-candle = En yüksek değer açılış veya kapanıştan düşük ya da en düşük değer bunlardan birinden yüksek.
visuals-check-more-candles = Fiyatları tutarsız { $count } çubuk daha var.
visuals-check-many-columns = En fazla { $count } sütun olabilir.
visuals-check-many-rows = En fazla { $count } satır olabilir.
visuals-check-many-cells = { $count } hücre var. En fazla { $most } olabilir.
visuals-check-format-unused = Bu bir number veya sparkline sütunu olmadığından format kullanılmıyor.
visuals-check-good-when-unused = Bu bir delta sütunu olmadığından goodWhen kullanılmıyor.
visuals-check-no-column = Bu anahtar columns içinde olmadığından gösterilmez.
visuals-check-no-sort-column = “{ $key }” columns içinde olmadığından satırlar sıralanmaz.
visuals-check-sort-sparkline = sparkline sütununa göre sıralanamaz.
visuals-check-json-too-large = JSON { $size } KB sınırını aşıyor. Daha az nokta kullanın veya noktaları gruplayın.
visuals-check-json = JSON olarak okunamıyor: { $error }
visuals-check-json-trailing-comma = JSON olarak okunamıyor. Son öğeden sonraki “,” işaretini kaldırın.
visuals-check-json-comment = JSON olarak okunamıyor. JSON yorum içeremez.
visuals-check-json-object = Bir JSON nesnesi ({ "{" } … { "}" }) olmalıdır.
visuals-check-no-component = Bir bileşen adı gerekli ({ $names }).
visuals-check-unknown-component = “{ $component }” adlı bir bileşen yok ({ $names }).
visuals-check-live-line-chart = { $component }: sürekli veri gönderen bir kaynak gerektirdiğinden yanıtlarda kullanılamaz (3. aşamada ayrıca tasarlanacak). Geçmiş veriler için interactive-area-chart kullanın.
visuals-check-pull-to-refresh = { $component }: veri göstermek için değil, yenilemek üzere aşağı çekmek içindir.
visuals-check-version = Biçimin sürümü 1’dir.
visuals-check-title = Başlık olursa grafiğin ne gösterdiği metin okunmadan anlaşılır.
visuals-check-source = Sayıların kaynağı yazılırsa okuyanlar bunları doğrulayabilir.
visuals-check-key-unused = Bu bileşen bunu kullanmadığından yok sayılır.
