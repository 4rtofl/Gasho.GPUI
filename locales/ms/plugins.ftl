# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Pemalam
plugins-search = Cari mengikut nama atau ciri
plugins-tab-installed = Dipasang
plugins-tab-find = Terokai
plugins-tab-updates = Kemas kini
plugins-none-match = Tiada pemalam yang sepadan.
plugins-none-to-update = Tiada pemalam untuk dikemas kini.
plugins-none-installed = Belum ada pemalam yang dipasang.
plugins-no-catalog = Tiada katalog GashoPlugins.
plugins-catalog-loading = Memuatkan katalog…
plugins-catalog-empty = GashoPlugins tiada pemalam.
plugins-catalog-not-loaded = Katalog belum dimuatkan.
plugins-on-server = Pemalam yang dipasang pada pelayan Gasho.
plugins-catalog-failed = Tidak dapat memuatkan katalog: { $why }

## Updating them all

plugins-update-all = Kemas kini semua ({ $count })
plugins-updating-all = Mengemas kini ({ $index }/{ $total }): { $name }
plugins-update-all-ask = Kemas kini { $count } pemalam?
plugins-update-all-how = Versi baharu dimuat turun daripada GashoPlugins dan menggantikan versi lama satu demi satu. Setiap versi baharu mula berjalan serta-merta, pada skrin yang terbuka dan dalam gasho-daemon.
plugins-update-all-failed-one = Pemalam yang tidak dapat dikemas kini dibiarkan seperti sedia ada, dan yang lain diteruskan.
plugins-update-all-leaving = Jika anda meninggalkan skrin ini, pemalam yang sedang dikemas kini akan diselesaikan, tetapi pemalam selepasnya tidak dikemas kini.
plugins-confirm-update = Kemas kini

## A card and its button

plugins-actions = { $count } tindakan
plugins-asks = Perkara yang diminta daripada Gasho
plugins-runs = Perintah yang dijalankan
plugins-install = Pasang
plugins-installing = Memasang…
plugins-installed = Telah dipasang
plugins-is-installed = Dipasang
plugins-update = Kemas kini
plugins-updating = Mengemas kini…
plugins-updated = Dikemas kini

## What a plugin may do, one to a line

plugins-may-input = Menghantar mesej kepada sesi
plugins-may-launch = Memulakan sesi
plugins-may-remove-session = Memadamkan sesi
plugins-may-remove-worktree = Memadamkan worktree
plugins-may-notification = Menerima pemberitahuan sesi
plugins-may-terminal = Membuka terminal
plugins-may-process = Menjalankan perintah
plugins-may-github-read = Membaca daripada GitHub
plugins-may-github-write = Menulis ke GitHub
plugins-may-files-read = Membaca fail dalam repositori
plugins-may-session-read = Membaca perbualan sesi
plugins-may-session-ask = Mengajukan soalan dalam salinan sesi
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = Kebenaran: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Tidak berjalan pada pelayan kerja.
plugins-old-daemon = Ada pelayan kerja dengan gasho-daemon usang.
plugins-old-daemons = Versi gasho-daemon pada { $servers } terlalu lama, jadi versi ini tidak akan berjalan di situ. Kemas kini gasho-daemon dahulu.
plugins-old-daemons-of-all = Versi gasho-daemon pada { $servers } terlalu lama, jadi versi baharu pemalam berikut tidak akan berjalan di situ: { $plugins }. Kemas kini gasho-daemon dahulu.
plugins-not-in-catalog = Tiada dalam katalog GashoPlugins.
plugins-absorbed = Sudah ada dalam Gasho. Alih keluar pemalam ini.
plugins-two-themes = Dua tema atau lebih didayakan, dan { $theme } ialah tema yang digunakan. Lumpuhkan tema yang anda tidak gunakan.
plugins-version-needs-api = { $version } memerlukan API { $api }.
plugins-needs-api = Tidak serasi (perlu API pemalam { $api }).
plugins-disabled = Dilumpuhkan.
plugins-in-development = Dalam pembangunan (dipaut dari folder)
plugins-web-part = Bahagian skrinnya tidak berjalan dalam aplikasi desktop (guna Gasho dalam penyemak imbas).
plugins-component-views = Bahagian skrinnya tidak berjalan dalam Gasho ini (boleh digunakan dalam Gasho Canary).

## Its detail

plugins-asks-nothing = Tidak mengendalikan sesi atau worktree
plugins-where = Tempat pemalam berjalan
plugins-where-everywhere = Dalam aplikasi dan pada setiap pelayan kerja
plugins-where-app = Dalam aplikasi sahaja
plugins-where-hub = Dalam aplikasi dan pada pelayan Gasho
plugins-where-hub-and-everywhere = Dalam aplikasi, pada pelayan Gasho dan pada setiap pelayan kerja
plugins-where-unknown = Mungkin juga berjalan di luar aplikasi
plugins-open-settings = Buka tetapan pemalam ini
plugins-enabled-at-once = Didayakan sebaik sahaja dipasang.
plugins-detail-installing = Memasang…
plugins-detail-updating = Mengemas kini…
plugins-detail-changing = Menukar…
plugins-update-to = Kemas kini kepada v{ $version }
plugins-enable = Dayakan
plugins-disable = Lumpuhkan
plugins-remove = Alih keluar
plugins-remove-link = Alih keluar (padam pautan)
plugins-disabled-everywhere = Pemalam ini dilumpuhkan, jadi tidak berjalan pada mana-mana pelayan kerja.
plugins-no-working-servers = Belum ada pelayan kerja yang didaftarkan.

## How its part on a working server stands

plugins-state-running = Berjalan
plugins-state-stopped = Sedang dimulakan
plugins-state-off = Dimatikan
plugins-state-old = gasho-daemon usang
plugins-state-failed = Gagal

## Before it is installed

plugins-install-ask = Pasang { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Pemalam didayakan sebaik sahaja dipasang, dan berjalan dengan kebenaran yang sama seperti skrin Gasho sendiri.
plugins-install-servers = Bahagian yang berjalan pada pelayan kerja akan berjalan pada semuanya, termasuk yang anda daftarkan kemudian.

## Removing it, with 元に戻す

plugins-removed = { $name } telah dialih keluar
plugins-restored = { $name } telah dipulihkan

## Its settings

plugins-setting-shared = Dikongsi oleh semua peranti
plugins-not-a-number = Masukkan nombor.

## Errors

plugins-not-installed-now = Tidak dapat memasangnya.
plugins-not-updated = Tidak dapat mengemas kininya.
plugins-not-updated-to = Tidak dapat mengemas kini kepada { $version }.
plugins-not-removed = Tidak dapat mengalih keluarnya.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = Pemalam ini tidak dipasang.
plugins-is-disabled = Pemalam ini dilumpuhkan.
plugins-api-unsupported = Versi API pemalam ini tidak disokong.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Pemalam ini tiada komponen yang berjalan dalam aplikasi (app).
plugins-part-newer-api = Gasho ini hanya boleh menjalankan bahagian app untuk API pemalam { $api } atau lebih lama (pemalam ini untuk { $wanted }).
plugins-part-disabled = { $name } dilumpuhkan.
plugins-part-unavailable = Bahagian app tidak boleh dijalankan pada komputer ini.
plugins-part-not-here = Bahagian app pemalam tidak boleh dijalankan pada skrin ini.
plugins-part-no-wasmtime = Tidak dapat menyediakan wasmtime: { $error }
plugins-part-no-thread = Tidak dapat memulakan bebenang pemalam: { $error }
plugins-part-no-runtime = Tidak dapat menyediakan persekitaran untuk menjalankan pemalam: { $error }
plugins-part-stopped = Pemalam terhenti.
plugins-part-panicked = Pemalam dihentikan kerana Gasho menghadapi masalah semasa menjalankannya.
plugins-part-failed = Berlaku masalah. Lihat log Gasho untuk butiran.
plugins-component-wrong-shape = Bentuk komponen tidak betul: { $error }
plugins-component-too-large = Komponen terlalu besar ({ $size } bait).
plugins-component-unread = Tidak dapat membaca komponen: { $error }
plugins-call-no-answer = Pelayan Gasho tidak menjawab.
plugins-call-not-sent = Tidak dapat menghantarnya ke pelayan Gasho.
plugins-call-bad-json = Nilai ini bukan JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Paparan ini sudah tiada. Buka sekali lagi.
plugins-view-unknown-part = Versi Gasho ini tidak dapat memaparkan bahagian ini
plugins-view-bad-tree = Bentuk struktur pokok paparan tidak betul.
plugins-view-no-part = Bahagian pemalam yang memaparkan skrin ini tidak berjalan sekarang.
plugins-view-starting = Memulakan…
plugins-view-old-daemon = Versi gasho-daemon pada pelayan kerja ini terlalu lama untuk menjalankan pemalam ini. Kemas kini gasho-daemon.
plugins-view-part-failed = Tidak dapat menjalankan pemalam.
plugins-view-server-missing = Pelayan kerja untuk skrin ini tidak ditemui.
plugins-view-server-offline = Tidak disambungkan ke { $server }, jadi skrin ini tidak dapat dipaparkan.
plugins-view-unusable = Skrin ini tidak dapat dipaparkan kerana pemalam { $plugin } tidak boleh digunakan pada { $server } ({ $why }).
plugins-view-why-old = versi yang berjalan di situ tidak dapat memaparkannya
plugins-view-why-not-there = tidak dipasang di situ
plugins-view-too-many = Terlalu banyak skrin pemalam dibuka. Tutup skrin yang lain.
plugins-view-timed-out = Dihentikan kerana mengambil masa terlalu lama.
plugins-view-offline = Pelayan kerja berada di luar talian. Anda boleh menyambung dari tempat anda berhenti setelah pelayan disambungkan.
plugins-view-still-loading = Skrin sedang dimuatkan. Tunggu sebentar, kemudian cuba lagi.
plugins-view-not-sent-why = Tidak dapat menghantarnya. { $why }
plugins-view-hub-lost-unsent = Tidak dapat menghantarnya kerana sambungan ke pelayan Gasho terputus.
plugins-view-server-lost = Sambungan ke pelayan kerja terputus, jadi hasilnya tidak diketahui.
plugins-view-server-lost-unsent = Tidak dapat menghantarnya kerana sambungan ke pelayan kerja terputus.
plugins-view-part-lost = Pemalam terhenti, jadi hasilnya tidak diketahui.
plugins-view-part-lost-unsent = Tidak dapat menghantarnya kerana pemalam terhenti.
plugins-view-no-terminal = Terminal sesi ini tidak dibuka.
plugins-number-between = Masukkan nombor dari { $min } hingga { $max }.
plugins-number-at-least = Masukkan nombor { $min } atau lebih.
plugins-number-at-most = Masukkan nombor { $max } atau kurang.
plugins-view-board-keys = Gerakkan dengan kekunci anak panah dan letakkan dengan Enter. Esc mengembalikannya ke tempat asal.
plugins-view-menu = Menu
plugins-view-details = Butiran
plugins-view-pick = Pilih
plugins-view-choose = Pilih satu
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = Alih keluar { $name }
plugins-view-lines-before = Tunjukkan { $count } baris terdahulu
plugins-view-lines-after = Tunjukkan { $count } baris lagi
plugins-view-bad-image = Formatnya tidak dapat dibaca
plugins-view-filter = Tapis
plugins-view-create = Cipta “{ $name }”
plugins-view-picker-loading = Memuatkan…
plugins-view-picker-none = Tiada padanan.
plugins-view-picker-more = Ada lagi. Teruskan menaip nama.
plugins-view-picker-apply = Gunakan
plugins-view-unknown-server = Pelayan kerja { $server } tidak dikenali.
plugins-view-no-session = Sesi ini ({ $id }) tidak ditemui. Sesi sudah tamat, atau gasho-daemon pada pelayan kerjanya tidak disambungkan.
plugins-view-no-worktree = Worktree ini ({ $path }) tidak ditemui.
plugins-view-one-talk = Satu skrin hanya boleh memaparkan satu perbualan.
plugins-view-not-managed = Sesi ini tidak dipaparkan kerana tidak dimulakan daripada Gasho.
plugins-view-may-not-send = { $plugin } tiada kebenaran untuk menghantar mesej kepada sesi (permissions dalam gasho-plugin.json).
plugins-view-talk-unread = Tidak dapat membaca perbualan: { $why }
plugins-view-talk-waits = Menunggu anda. Jawab pada skrin sesi.
plugins-view-talk-works = Bekerja…
plugins-no-page = Halaman ini tidak wujud.
plugins-no-panel = Panel ini tidak wujud.
plugins-no-settings = Tiada skrin tetapan.
plugins-no-tile = Jubin ini tidak wujud.
plugins-no-view = Skrin ini tidak wujud.
plugins-not-on-server = Pemalam ini tidak dipasang pada pelayan Gasho.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = Tidak dapat memindahkan “{ $session }” ({ $why }).
