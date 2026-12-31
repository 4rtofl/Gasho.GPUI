# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } saat
visuals-minutes-seconds = { $minutes } minit { $seconds } saat
visuals-minutes = { $minutes } minit
visuals-hours-minutes = { $hours } jam { $minutes } minit
visuals-hours = { $hours } jam

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Tunjukkan jadual
visuals-hide-table = Sembunyikan jadual
visuals-copy-json = Salin JSON
visuals-json-copied = Disalin
visuals-source = Sumber:{ " " }
visuals-being-made = Menyediakan carta…
visuals-being-made-named = Menyediakan carta… ({ $name })
visuals-not-drawn = Tidak dapat melukis carta
visuals-not-drawn-named = Tidak dapat melukis carta ({ $name })
visuals-more-reasons = { $count } lagi
visuals-show-block = Tunjukkan blok asal

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Tiada data
visuals-too-little-data = Data tidak mencukupi
visuals-total = Jumlah
visuals-unit = item
visuals-trend = Trend
visuals-traffic = Trafik
visuals-earnings = Pendapatan
visuals-last-range = tempoh{ " " }
visuals-share-of-total = { $share } daripada jumlah
visuals-point = Titik { $number }
visuals-nth = Titik { $number }
visuals-since-previous-period = berbanding tempoh sebelumnya
visuals-item = Item
visuals-value = Nilai
visuals-previous-value = Sebelumnya
visuals-period = Tempoh
visuals-share = Bahagian
visuals-date = Tarikh
visuals-interval = Selang
visuals-stage = Peringkat
visuals-count = Bilangan
visuals-of-previous-stage = Daripada yang sebelumnya
visuals-of-first-stage = Daripada yang pertama
visuals-revenue-source = Sumber
visuals-amount = Amaun
visuals-since-previous = Berbanding sebelumnya
visuals-open = Buka
visuals-high = Maks
visuals-low = Min
visuals-close = Tutup
visuals-volume = Volum
visuals-conversion = kadar penukaran keseluruhan
visuals-biggest-drop = Penurunan terbesar:{ " " }
visuals-to-next-stage = Ke peringkat berikutnya

## A chart of the prices of a stock

visuals-candles-no-price = Tiada data
visuals-candles-as-of = Setakat { $date }
visuals-candles-volume = { " " }· Vol { $volume }
visuals-candles-waiting = Menunggu data
visuals-candles-no-readout = Tiada data OHLCV
visuals-candles-loading = Memuatkan data…
visuals-candles-error = Tidak dapat melukis carta
visuals-candles-all = Semua
visuals-candles-zoom = Tatal untuk mengezum
visuals-candles-pan = Seret untuk menggerakkan
visuals-candles-reset = Dwiklik untuk menetapkan semula
visuals-candles-reset-zoom = Tetapkan semula zum

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Jumlah { $total }
visuals-table-range = Jadual ini memaparkan julat “{ $range }” (lain-lain: { $others })
visuals-table-latest = Hanya { $shown } titik terkini daripada { $count }
visuals-table-range-latest = Jadual ini memaparkan julat “{ $range }” (lain-lain: { $others }), hanya { $shown } titik terkini daripada { $count }
visuals-table-days = { $from } – { $to }: jumlah { $total }, aktif pada { $count } hari (jadual ini memaparkan { $top } hari tertinggi)
visuals-table-tab = Jadual ini memaparkan “{ $range }”
visuals-table-earnings = { $period }: jumlah { $total }
visuals-table-earnings-previous = { $period }: jumlah { $total } (tempoh sebelumnya: { $previous })
visuals-table-bars = Jadual ini memaparkan { $shown } bar terkini daripada { $count }

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Cari baris…
visuals-rows-count = { $count } baris
visuals-rows-selected = { $count } dipilih
visuals-rows-clear-selection = Nyahpilih
visuals-rows-default-order = Isih: susunan lalai
visuals-rows-sort-by = Isih: { $column }
visuals-rows-no-results = Tiada hasil
visuals-rows-empty = Belum ada apa-apa di sini.
visuals-rows-no-matches = Tiada baris yang sepadan dengan “{ $query }”.
visuals-rows-clear-search = Kosongkan carian
visuals-rows-showing = Memaparkan { $shown } daripada { $total }
visuals-rows-show-more = Tunjukkan { $count } lagi

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Rentetan diperlukan.
visuals-check-text = Mestilah rentetan yang tidak kosong.
visuals-check-number-missing = Nombor diperlukan.
visuals-check-number = Mestilah nombor.
visuals-check-number-quoted = Nombor ini ditulis sebagai rentetan. Buang tanda petikannya.
visuals-check-number-from-zero = Mestilah nombor 0 atau lebih.
visuals-check-amount = Mestilah 0 atau lebih.
visuals-check-negative = Nilai negatif tidak dibenarkan.
visuals-check-text-or-number = Mestilah rentetan atau nombor.
visuals-check-flag = Mestilah true atau false.
visuals-check-list-missing = Tatasusunan diperlukan.
visuals-check-list = Mestilah tatasusunan.
visuals-check-list-short = Memerlukan sekurang-kurangnya { $count } item.
visuals-check-numbers = Mestilah tatasusunan nombor.
visuals-check-texts = Mestilah tatasusunan rentetan.
visuals-check-object = Mestilah objek.
visuals-check-shape = Mestilah ditulis sebagai { $shape }.
visuals-check-one-of = Mestilah salah satu daripada ini: { $values }.
visuals-check-unit = Mestilah rentetan yang tidak melebihi 8 aksara.
visuals-check-currency = Mestilah kod tiga huruf ISO 4217, seperti JPY atau USD.
visuals-check-currency-unused = Mata wang tidak digunakan, kerana style bukan currency.
visuals-check-digits = Mestilah nombor bulat, 0–6.
visuals-check-sorted = Diisih mengikut tarikh.
visuals-check-same-date = { $count } tarikh berulang, jadi entri yang terakhir dikekalkan.
visuals-check-trend-short = Garis kecil tidak dilukis, kerana nombornya kurang daripada { $count }.
visuals-check-trend-labels = Bilangan itemnya mestilah sama dengan trend.
visuals-check-trend-missing = Tatasusunan nombor untuk trend diperlukan.
visuals-check-bad-metric = “{ $name }” kelihatan seperti metrik yang lebih buruk apabila meningkat. Jika ya, tetapkan "goodWhen": "down".
visuals-check-bad-amount = “{ $name }” kelihatan seperti jumlah yang lebih buruk apabila meningkat. Jika ya, tetapkan "goodWhen": "down".
visuals-check-bad-money = “{ $name }” kelihatan seperti amaun wang yang lebih buruk apabila meningkat. Jika ya, tetapkan "goodWhen": "down".
visuals-check-too-many = Tidak boleh melebihi 8, supaya tiada warna digunakan dua kali. Gabungkan yang kecil sebagai “Lain-lain”.
visuals-check-many-stats = Ada { $count }. Jika 5 atau lebih, jadual lebih mudah dibaca.
visuals-check-many-series = Lebih daripada 5 siri sukar dibezakan melalui warna.
visuals-check-many-channels = Lebih daripada 5 sumber sukar dibezakan melalui warna.
visuals-check-many-bars = Ada { $count } item. Jika melebihi 24, sesetengah label di bawah carta tidak dipaparkan.
visuals-check-many-slices = Ada { $count } item. Sudut bagi 6 item atau lebih sukar dibezakan, jadi bar-chart lebih sesuai.
visuals-check-many-ranges = Butang untuk 5 julat atau lebih tidak muat pada skrin yang sempit.
visuals-check-many-points = Ada { $count } titik. Hadnya ialah { $most }.
visuals-check-key-twice = Kunci “{ $key }” digunakan dua kali.
visuals-check-no-value = Dilukis sebagai 0, kerana tiada nilai.
visuals-check-no-series = Kunci ini tiada dalam series, jadi tidak dilukis.
visuals-check-negative-bars = Ada { $count } nilai negatif. Carta bar melukisnya sebagai 0, jadi tunjukkan kenaikan dan penurunan dalam teks atau jadual.
visuals-check-negative-as-zero = Nilai negatif dilukis sebagai 0.
visuals-check-one-slice = Hanya ada 1 item. Untuk menunjukkan bahagian, jadikan bakinya satu item juga.
visuals-check-total-zero = Tidak dapat dilukis, kerana jumlahnya 0.
visuals-check-more-than-before = Nilai ini lebih besar daripada peringkat sebelumnya ({ $stage }), jadi bahagian yang hilang menjadi negatif. Jika nilainya tidak menurun pada setiap peringkat, bar-chart lebih sesuai.
visuals-check-ranges = Mestilah ditulis sebagai { "{" } "<julat>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = “{ $range }” tiada dalam ranges, jadi julat pertama dipaparkan.
visuals-check-point = Mestilah ditulis sebagai { "{" } "label", "values": { "{" } "<id>": nombor { "}" } { "}" }.
visuals-check-heatmap-unit = Petua alat lebih mudah dibaca apabila unit menyatakan perkara yang dikira, seperti “commit” atau “sesi”.
visuals-check-heatmap-long = Hanya 53 minggu terkini dilukis.
visuals-check-heatmap-short = Dalam tempoh kurang daripada 2 minggu, tiada corak kelihatan. bar-chart lebih sesuai.
visuals-check-candle = Harga tinggi lebih rendah daripada harga buka atau tutup, atau harga rendah lebih tinggi daripada salah satunya.
visuals-check-more-candles = Harga bagi { $count } bar lagi juga tidak selaras.
visuals-check-many-columns = Bilangan lajur tidak boleh melebihi { $count }.
visuals-check-many-rows = Bilangan baris tidak boleh melebihi { $count }.
visuals-check-many-cells = Ada { $count } sel. Hadnya ialah { $most }.
visuals-check-format-unused = format tidak digunakan, kerana ini bukan lajur number atau sparkline.
visuals-check-good-when-unused = goodWhen tidak digunakan, kerana ini bukan lajur delta.
visuals-check-no-column = Kunci ini tiada dalam columns, jadi tidak dipaparkan.
visuals-check-no-sort-column = “{ $key }” tiada dalam columns, jadi baris tidak diisih.
visuals-check-sort-sparkline = Tidak boleh diisih mengikut lajur sparkline.
visuals-check-json-too-large = JSON melebihi { $size } KB. Kurangkan titik, atau kumpulkannya.
visuals-check-json = Tidak dapat dibaca sebagai JSON: { $error }
visuals-check-json-trailing-comma = Tidak dapat dibaca sebagai JSON. Buang “,” selepas item terakhir.
visuals-check-json-comment = Tidak dapat dibaca sebagai JSON. JSON tidak boleh mengandungi komen.
visuals-check-json-object = Mestilah objek JSON ({ "{" } … { "}" }).
visuals-check-no-component = Nama komponen diperlukan ({ $names }).
visuals-check-unknown-component = Tiada komponen “{ $component }” ({ $names }).
visuals-check-live-line-chart = { $component }: tidak boleh digunakan dalam balasan, kerana memerlukan sumber yang sentiasa menghantar data (akan direka bentuk secara berasingan, pada peringkat 3). Untuk data lampau, gunakan interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: ini untuk menarik ke bawah bagi menyegarkan semula, bukan untuk memaparkan data.
visuals-check-version = Versi format ini ialah 1.
visuals-check-title = Dengan tajuk (title), jelas apa yang ditunjukkan oleh carta tanpa membaca teks.
visuals-check-source = Dengan sumber (source) nombor itu, pembaca boleh menyemaknya.
visuals-check-key-unused = Komponen ini tidak menggunakan item ini, jadi item ini diabaikan.
