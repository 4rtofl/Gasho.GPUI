# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } dtk
visuals-minutes-seconds = { $minutes } mnt { $seconds } dtk
visuals-minutes = { $minutes } mnt
visuals-hours-minutes = { $hours } jam { $minutes } mnt
visuals-hours = { $hours } jam

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Tampilkan tabel
visuals-hide-table = Sembunyikan tabel
visuals-copy-json = Salin JSON
visuals-json-copied = Disalin
visuals-source = Sumber:{ " " }
visuals-being-made = Menyiapkan grafik…
visuals-being-made-named = Menyiapkan grafik… ({ $name })
visuals-not-drawn = Gagal menggambar grafik
visuals-not-drawn-named = Gagal menggambar grafik ({ $name })
visuals-more-reasons = { $count } lagi
visuals-show-block = Tampilkan blok aslinya

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Tidak ada data
visuals-too-little-data = Data tidak cukup
visuals-total = Total
visuals-unit = item
visuals-trend = Tren
visuals-traffic = Trafik
visuals-earnings = Pendapatan
visuals-last-range = periode{ " " }
visuals-share-of-total = { $share } dari total
visuals-point = Titik { $number }
visuals-nth = Titik { $number }
visuals-since-previous-period = vs. periode sebelumnya
visuals-item = Item
visuals-value = Nilai
visuals-previous-value = Sebelumnya
visuals-period = Periode
visuals-share = Porsi
visuals-date = Tanggal
visuals-interval = Interval
visuals-stage = Tahap
visuals-count = Jumlah
visuals-of-previous-stage = Dari sebelumnya
visuals-of-first-stage = Dari tahap awal
visuals-revenue-source = Sumber
visuals-amount = Nominal
visuals-since-previous = Vs. sebelumnya
visuals-open = Buka
visuals-high = Maks
visuals-low = Min
visuals-close = Tutup
visuals-volume = Volume
visuals-conversion = konversi keseluruhan
visuals-biggest-drop = Penurunan terbesar:{ " " }
visuals-to-next-stage = Ke tahap berikutnya

## A chart of the prices of a stock

visuals-candles-no-price = Tidak ada data
visuals-candles-as-of = Per { $date }
visuals-candles-volume = { " " }· Vol { $volume }
visuals-candles-waiting = Menunggu data
visuals-candles-no-readout = Tidak ada data OHLCV
visuals-candles-loading = Memuat data…
visuals-candles-error = Tidak dapat menggambar grafik
visuals-candles-all = Semua
visuals-candles-zoom = Gulir untuk memperbesar
visuals-candles-pan = Seret untuk menggeser
visuals-candles-reset = Klik dua kali untuk mereset
visuals-candles-reset-zoom = Kembalikan zoom

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Total { $total }
visuals-table-range = Tabel menampilkan periode “{ $range }” (lainnya: { $others })
visuals-table-latest = Hanya { $shown } titik terbaru dari { $count }
visuals-table-range-latest = Tabel menampilkan periode “{ $range }” (lainnya: { $others }), hanya { $shown } titik terbaru dari { $count }
visuals-table-days = { $from } – { $to }: total { $total }, aktif pada { $count } hari (tabel menampilkan { $top } hari teratas)
visuals-table-tab = Tabel menampilkan “{ $range }”
visuals-table-earnings = { $period }: total { $total }
visuals-table-earnings-previous = { $period }: total { $total } (periode sebelumnya: { $previous })
visuals-table-bars = Tabel menampilkan { $shown } batang terbaru dari { $count }

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Cari baris…
visuals-rows-count = { $count } baris
visuals-rows-selected = { $count } dipilih
visuals-rows-clear-selection = Batalkan pilihan
visuals-rows-default-order = Urutkan: urutan default
visuals-rows-sort-by = Urutkan: { $column }
visuals-rows-no-results = Tidak ada hasil
visuals-rows-empty = Belum ada apa pun di sini.
visuals-rows-no-matches = Tidak ada baris yang cocok dengan “{ $query }”.
visuals-rows-clear-search = Hapus pencarian
visuals-rows-showing = Menampilkan { $shown } dari { $total }
visuals-rows-show-more = Tampilkan { $count } lagi

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = String wajib diisi.
visuals-check-text = Harus berupa string yang tidak kosong.
visuals-check-number-missing = Angka wajib diisi.
visuals-check-number = Harus berupa angka.
visuals-check-number-quoted = Angka ini ditulis sebagai string. Hapus tanda kutipnya.
visuals-check-number-from-zero = Harus berupa angka 0 atau lebih.
visuals-check-amount = Harus 0 atau lebih.
visuals-check-negative = Tidak boleh berisi nilai negatif.
visuals-check-text-or-number = Harus berupa string atau angka.
visuals-check-flag = Harus true atau false.
visuals-check-list-missing = Array wajib diisi.
visuals-check-list = Harus berupa array.
visuals-check-list-short = Perlu minimal { $count } item.
visuals-check-numbers = Harus berupa array angka.
visuals-check-texts = Harus berupa array string.
visuals-check-object = Harus berupa objek.
visuals-check-shape = Harus ditulis sebagai { $shape }.
visuals-check-one-of = Harus salah satu dari: { $values }.
visuals-check-unit = Harus berupa string maksimal 8 karakter.
visuals-check-currency = Harus berupa kode ISO 4217 tiga huruf, seperti JPY atau USD.
visuals-check-currency-unused = Mata uang tidak digunakan karena style bukan currency.
visuals-check-digits = Harus berupa bilangan bulat, 0–6.
visuals-check-sorted = Diurutkan menurut tanggal.
visuals-check-same-date = { $count } tanggal muncul lebih dari sekali, jadi yang terakhir yang dipertahankan.
visuals-check-trend-short = Garis kecil tidak digambar karena jumlah angkanya kurang dari { $count }.
visuals-check-trend-labels = Jumlah itemnya harus sama dengan trend.
visuals-check-trend-missing = Array angka untuk tren wajib diisi.
visuals-check-bad-metric = “{ $name }” tampaknya metrik yang memburuk jika naik. Jika benar, atur "goodWhen": "down".
visuals-check-bad-amount = “{ $name }” tampaknya jumlah yang memburuk jika naik. Jika benar, atur "goodWhen": "down".
visuals-check-bad-money = “{ $name }” tampaknya nominal uang yang memburuk jika naik. Jika benar, atur "goodWhen": "down".
visuals-check-too-many = Maksimal 8, agar tidak ada warna yang dipakai dua kali. Gabungkan yang kecil menjadi “Lainnya”.
visuals-check-many-stats = Ada { $count }. Jika 5 atau lebih, tabel lebih mudah dibaca.
visuals-check-many-series = Lebih dari 5 seri sulit dibedakan lewat warna.
visuals-check-many-channels = Lebih dari 5 sumber sulit dibedakan lewat warna.
visuals-check-many-bars = Ada { $count } item. Jika lebih dari 24, sebagian label di bawah grafik tidak ditampilkan.
visuals-check-many-slices = Ada { $count } item. Sudut dari 6 item atau lebih sulit dibedakan, jadi bar-chart lebih cocok.
visuals-check-many-ranges = Tombol untuk 5 periode atau lebih tidak muat di layar sempit.
visuals-check-many-points = Ada { $count } titik. Maksimal { $most }.
visuals-check-key-twice = Key “{ $key }” digunakan dua kali.
visuals-check-no-value = Digambar sebagai 0 karena tidak ada nilai.
visuals-check-no-series = Key ini tidak ada di series, jadi tidak digambar.
visuals-check-negative-bars = Ada { $count } nilai negatif. Diagram batang menggambarnya sebagai 0, jadi tampilkan kenaikan dan penurunan dalam teks atau tabel.
visuals-check-negative-as-zero = Nilai negatif digambar sebagai 0.
visuals-check-one-slice = Hanya ada 1 item. Untuk menunjukkan porsi, jadikan sisanya item juga.
visuals-check-total-zero = Tidak dapat digambar karena totalnya 0.
visuals-check-more-than-before = Nilai ini lebih besar daripada tahap sebelumnya ({ $stage }), jadi porsi yang hilang menjadi negatif. Jika nilainya tidak turun di setiap tahap, bar-chart lebih cocok.
visuals-check-ranges = Harus ditulis sebagai { "{" } "<periode>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = “{ $range }” tidak ada di ranges, jadi periode pertama yang ditampilkan.
visuals-check-point = Harus ditulis sebagai { "{" } "label", "values": { "{" } "<id>": angka { "}" } { "}" }.
visuals-check-heatmap-unit = Tooltip lebih mudah dibaca jika unit menyebutkan apa yang dihitung, seperti “commit” atau “sesi”.
visuals-check-heatmap-long = Hanya 53 minggu terakhir yang digambar.
visuals-check-heatmap-short = Dalam waktu kurang dari 2 minggu, polanya tidak terlihat. bar-chart lebih cocok.
visuals-check-candle = Harga tertinggi lebih rendah daripada harga pembukaan atau penutupan, atau harga terendah lebih tinggi daripada salah satunya.
visuals-check-more-candles = Harga pada { $count } batang lain juga tidak cocok.
visuals-check-many-columns = Maksimal { $count } kolom.
visuals-check-many-rows = Maksimal { $count } baris.
visuals-check-many-cells = Ada { $count } sel. Maksimal { $most }.
visuals-check-format-unused = format tidak digunakan karena ini bukan kolom number atau sparkline.
visuals-check-good-when-unused = goodWhen tidak digunakan karena ini bukan kolom delta.
visuals-check-no-column = Key ini tidak ada di columns, jadi tidak ditampilkan.
visuals-check-no-sort-column = “{ $key }” tidak ada di columns, jadi baris tidak diurutkan.
visuals-check-sort-sparkline = Tidak dapat mengurutkan menurut kolom sparkline.
visuals-check-json-too-large = JSON melebihi { $size } KB. Kurangi jumlah titik, atau gabungkan.
visuals-check-json = Tidak dapat dibaca sebagai JSON: { $error }
visuals-check-json-trailing-comma = Tidak dapat dibaca sebagai JSON. Hapus “,” setelah item terakhir.
visuals-check-json-comment = Tidak dapat dibaca sebagai JSON. JSON tidak boleh berisi komentar.
visuals-check-json-object = Harus berupa objek JSON ({ "{" } … { "}" }).
visuals-check-no-component = Nama komponen wajib diisi ({ $names }).
visuals-check-unknown-component = Tidak ada komponen “{ $component }” ({ $names }).
visuals-check-live-line-chart = { $component }: tidak dapat digunakan dalam balasan karena memerlukan sumber yang terus mengirim data (akan dirancang terpisah, di tahap 3). Untuk data masa lalu, gunakan interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: ini untuk menarik ke bawah agar dimuat ulang, bukan untuk menampilkan data.
visuals-check-version = Versi formatnya adalah 1.
visuals-check-title = Dengan judul, isi grafik jelas tanpa membaca teksnya.
visuals-check-source = Dengan sumber angkanya, pembaca dapat memeriksanya.
visuals-check-key-unused = Komponen ini tidak menggunakan item ini, jadi diabaikan.
