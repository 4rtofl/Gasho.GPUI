# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Tetapan
settings-none-found = Tiada tetapan yang sepadan.
settings-agents-heading = Lalai untuk sesi baharu
settings-agents = Ejen

## 一般

settings-general = Umum
settings-general-value-on = Hantar dengan Ctrl+Enter: Hidup
settings-general-value-off = Hantar dengan Ctrl+Enter: Mati
settings-general-words = hantar dengan Ctrl+Enter baris baharu pemisah baris Return

settings-ctrl-enter-send = Hantar dengan Ctrl+Enter
settings-ctrl-enter-send-description = Apabila dihidupkan, Enter memulakan baris baharu dalam kotak mesej, dan Ctrl+Enter (⌘+Enter pada macOS) menghantar. Apabila dimatikan, Enter menghantar, dan Shift+Enter memulakan baris baharu. Tetapan ini hanya untuk peranti ini.
settings-ctrl-enter-send-not-saved = Tidak dapat menyimpan cara mesej dihantar. { $error }

## 表示

settings-display = Paparan
settings-display-value = Teks perbualan { $size }px
settings-display-words = saiz teks perbualan fon tulisan sampel tetapkan semula kepada lalai

settings-theme = Tema
settings-theme-description = Warna bagi seluruh skrin. Selagi anda belum memilih tema, warna daripada pemalam tema yang didayakan akan digunakan. Tetapan ini hanya untuk peranti ini.
settings-theme-gasho = Gasho (lalai)
settings-theme-light = Cerah
settings-theme-not-saved = Tidak dapat menyimpan tema. { $error }
settings-theme-plugin-note = Anda boleh memilih tema dalam Tetapan, di bawah “Paparan”.
settings-theme-words = tema warna skema warna

settings-island-header = Tunjukkan pengepala sebagai Dynamic Island
settings-island-header-description = Pengepala pada skrin sesi terapung di atas perbualan sebagai Dynamic Island. Biasanya pengepala ini terlipat, dan terbuka apabila anda menghalakan penuding padanya. Tetapan ini hanya untuk peranti ini.
settings-island-header-not-saved = Tidak dapat menyimpan tetapan pengepala. { $error }

settings-text-size = Saiz teks perbualan
settings-text-size-description = Teks perbualan pada skrin sesi. Kotak mesej tidak berubah. Tetapan ini hanya untuk peranti ini.
settings-text-size-description-plugins = Teks perbualan pada skrin sesi dan teks yang anda baca pada skrin pemalam. Kotak mesej dan butang tidak berubah. Tetapan ini hanya untuk peranti ini.
settings-text-size-standard = { " " }(lalai)
settings-text-size-reset = Tetapkan semula kepada lalai
settings-text-size-smaller = Lebih kecil
settings-text-size-larger = Lebih besar
settings-text-size-sample = Sampel
settings-text-size-not-saved = Tidak dapat menyimpan saiz teks. { $error }

settings-sample-request = Butang log masuk kadangkala tidak boleh ditekan. Cari puncanya dan betulkan
settings-sample-cause = Puncanya ialah syarat yang melumpuhkan butang itu. Alamat e-mel yang ada **ruang** di hadapan atau di belakangnya dianggap tidak sah.
settings-sample-trimmed = Ruang di hadapan dan di belakang alamat kini dibuang sebelum semakan
settings-sample-tested = Menambah satu ujian untuk `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Perihal { $title }

## 通知

settings-notifications = Pemberitahuan
settings-notifications-on = Hidup · { $count } jenis
settings-notifications-off = Mati
settings-notifications-words = loceng pemberitahuan desktop beritahu pemberitahuan pada peranti ini pemberitahuan pada Laman utama selesai menunggu anda sedia untuk input ralat

settings-notify = Pemberitahuan pada peranti ini
settings-notify-description = Semasa Gasho berjalan, pemberitahuan sistem hanya memaparkan nama sesi dan jenis pemberitahuan, bukan kandungan perbualan. Peranti ini tidak menerima pemberitahuan semasa Gasho berada di hadapan. Tetapan ini hanya untuk peranti ini.
settings-notify-choose = Hidupkan untuk memilih jenis pemberitahuan yang anda terima.
settings-notify-not-saved = Tidak dapat menyimpan tetapan pemberitahuan. { $error }
settings-notify-not-shown = Tidak dapat memaparkan pemberitahuan pada peranti ini: { $why }

settings-home-notify = Pemberitahuan pada Laman utama
settings-home-notify-description = Jenis yang dipaparkan dalam senarai pada Laman utama, dalam nombor di sebelah “Laman utama”, dan pada loceng dalam bar sisi dan tab. Pemberitahuan bagi jenis yang anda matikan tetap disimpan. “Pemberitahuan pada peranti ini” menentukan jenis yang sampai ke peranti ini. Sama pada setiap peranti.

settings-notify-done = Selesai
settings-notify-done-note = Apabila ejen selesai membalas
settings-notify-permission = Menunggu anda
settings-notify-permission-note = Apabila permintaan kebenaran, soalan atau rancangan memerlukan jawapan anda
settings-notify-idle = Sedia untuk input
settings-notify-idle-note = Apabila tiada input untuk seketika selepas balasan
settings-notify-error = Ralat
settings-notify-error-note = Apabila sesi terhenti kerana ralat

## The agents' defaults

settings-agent-default = Lalai { $agent }
settings-no-effort = Tiada Effort
settings-claude-words = ejen lalai model lalai Effort lalai Opus Fable Sonnet Haiku
settings-agent-words = ejen lalai model Effort
settings-qwen-words = ejen lalai model Effort tanpa berfikir
settings-defaults-words = ejen lalai model Effort harga

settings-default-agent = Jadikan ejen lalai
settings-default-agent-claude = “+” memulakan Claude Code. Tetapan ini dimatikan apabila anda menjadikan ejen lain sebagai lalai. Sama pada setiap peranti.
settings-default-agent-other = “+” memulakan { $agent }, atau Claude Code pada pelayan kerja yang tidak boleh menggunakan { $agent }. Matikan tetapan ini untuk kembali kepada Claude Code. Sama pada setiap peranti.
settings-defaults-agent = Ejen lalai
settings-defaults-agent-description = Ejen yang dimulakan oleh “+”. Pelayan kerja yang tidak boleh menggunakan ejen pilihan anda akan memulakan Claude Code. Sama pada setiap peranti.
settings-defaults-claude-description = Model dan Effort untuk sesi Claude Code baharu, sama ada dimulakan daripada skrin, pemalam atau gasho-daemon session launch. Jika model tiada Effort itu, sesi dimulakan dengan Effort terdekat yang ada pada model. Selepas sesi dimulakan, anda boleh menukar kedua-duanya dalam kotak mesej, untuk sesi itu sahaja. Tidak digunakan apabila anda membuka semula sesi atau membuat fork. Sama pada setiap peranti.
settings-defaults-pick-model = Pilih model
settings-defaults-models = Model { $agent }
settings-defaults-price = Input ${ $input } · Output ${ $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Model untuk sesi Claude Code baharu, sama ada dimulakan daripada skrin, pemalam atau gasho-daemon session launch. Selepas sesi dimulakan, anda boleh menukar modelnya dalam kotak mesej. Tidak digunakan apabila anda membuka semula sesi atau membuat fork. Sama pada setiap peranti.
settings-claude-effort-description = Effort untuk sesi Claude Code baharu. Jika model tiada Effort itu, sesi dimulakan dengan Effort terdekat yang ada pada model. Tidak digunakan apabila anda membuka semula sesi atau membuat fork. Sama pada setiap peranti.
settings-agent-model-description = Model dan Effort untuk sesi { $agent } baharu, sama ada dimulakan daripada skrin, pemalam atau gasho-daemon session launch. Jika { $agent } pada pelayan kerja tiada salah satunya, sesi dimulakan tanpanya dan hal itu dinyatakan pada skrin. Tidak digunakan apabila anda membuka semula sesi atau membuat fork. Sama pada setiap peranti.
settings-agent-model-description-near = Model dan Effort untuk sesi { $agent } baharu, sama ada dimulakan daripada skrin, pemalam atau gasho-daemon session launch. Jika { $agent } pada pelayan kerja tiada model itu, sesi dimulakan tanpanya. Jika model tiada Effort itu, Effort yang terdekat digunakan. Dalam kedua-dua keadaan, hal itu dinyatakan pada skrin. Tidak digunakan apabila anda membuka semula sesi atau membuat fork. Sama pada setiap peranti.

settings-model-own = Seperti yang ditetapkan dalam { $agent } pada pelayan kerja
settings-model-not-listed = Tiada dalam senarai
settings-model-not-anywhere = Tiada dalam senarai mana-mana pelayan kerja
settings-model-not-on-pro = Tidak tersedia dengan pelan Pro
settings-more-models = Model lain
settings-no-fable-on-pro = Fable tidak boleh digunakan pada pelayan kerja dengan pelan Pro. Walaupun Fable ialah model lalai, sesi di sana dimulakan dengan model lalai Claude Code.
settings-no-models-yet = Buka sesi { $agent }, dan anda boleh memilih daripada model { $agent } di sini.

settings-claude-effort-own = Dimulakan seperti yang ditetapkan dalam Claude Code pada pelayan kerja (effortLevel).
settings-agent-effort-own = Dimulakan seperti yang ditetapkan dalam { $agent }.
settings-model-without-effort = { $model } tiada tahap Effort.
settings-effort-none = Tanpa berfikir
settings-effort-none-note = Menjawab tanpa berfikir
settings-effort-minimal-note = Menjawab hampir tanpa berfikir
settings-effort-ultra-note = Berfikir paling lama dan membahagikan kerja secara automatik

settings-default-model-gone = Model lalai “{ $model }” tiada dalam senarai { $agent } pada mana-mana pelayan kerja. Sesi dimulakan dengan model lalai { $agent } sendiri.
settings-default-effort-without = { $model } tiada tahap Effort. Sesi dimulakan tanpa Effort lalai “{ $effort }”.
settings-default-effort-near = { $model } tiada Effort lalai “{ $effort }”. Sesi dimulakan dengan Effort terdekat yang ada padanya.
settings-default-effort-not-on-model = Effort lalai “{ $effort }” tidak boleh digunakan dengan { $model }. Sesi dimulakan dengan Effort lalai { $agent } sendiri.
settings-default-effort-not-on-any = Effort lalai “{ $effort }” tidak boleh digunakan dengan mana-mana model { $agent }. Sesi dimulakan dengan Effort lalai { $agent } sendiri.

## サイドバー

settings-sidebar = Bar sisi
settings-sidebar-value-no-headings = Tiada tajuk worktree
settings-sidebar-value-headings = { $count } tajuk worktree
settings-sidebar-value-items = { $count } item · { $hidden } disembunyikan
settings-sidebar-words = tajuk worktree status anda sendiri item bar sisi susun semula alat lain pulihkan susunan asal

settings-item-look = Paparan item bar sisi
settings-item-look-description = Cara item di bahagian atas bar sisi dipaparkan, dari Laman utama hingga Tetapan. Tetapan ini hanya untuk peranti ini.
settings-item-look-names = Dengan nama
settings-item-look-standard = (lalai)
settings-item-look-tiles = Ikon sahaja
settings-item-look-not-saved = Tidak dapat menyimpan paparan item bar sisi. { $error }
settings-item-look-words = paparan item bar sisi dengan nama ikon sahaja jubin

settings-items = Item bar sisi
settings-items-description = Seret atau gunakan ↑↓ untuk menyusun semula. Matikan item yang ditambah oleh pemalam untuk menyembunyikannya daripada bar sisi; anda masih boleh membukanya daripada “Alat lain” di atas “Tetapan”. Sama pada setiap peranti.
settings-items-reset = Pulihkan susunan asal
settings-items-drag = Seret untuk menyusun semula
settings-items-show = Tunjukkan { $item } dalam bar sisi
settings-items-of-gasho = Sebahagian daripada Gasho
settings-items-of-plugin = Pemalam { $plugin }
settings-items-of-plugin-hidden = Pemalam { $plugin } · Dalam “Alat lain”
settings-items-more = Alat lain
settings-items-more-holds = Mengandungi { $count } item tersembunyi. Sentiasa di atas “Tetapan”
settings-items-more-empty = Muncul hanya apabila ada item yang disembunyikan
settings-items-last = Sentiasa terakhir

settings-headings = Tajuk worktree
settings-headings-description = Tajuk yang digunakan apabila bar sisi mengumpulkan worktree mengikut “Status anda sendiri”. Untuk melihat tajuk dalam susunan ini, buka menu ▤ pada senarai worktree dalam bar sisi dan kumpulkan mengikut “Status anda sendiri”. Seret worktree ke tajuk untuk meletakkannya di situ. Worktree yang belum diletakkan di bawah mana-mana tajuk, dan yang tajuknya telah dipadamkan, disenaraikan di bawah “Lain-lain” di hujung senarai. Tajuk, dan worktree di bawahnya, sama pada setiap peranti.
settings-headings-count = { $count } tajuk
settings-headings-none = Belum ada tajuk. Setiap worktree disenaraikan di bawah “Lain-lain”.
settings-headings-add = Tambah tajuk
settings-headings-delete = Padam
settings-headings-too-long = Nama tajuk tidak boleh melebihi { $max } aksara.
settings-move-up = Alih ke atas
settings-move-down = Alih ke bawah

## プラグイン

settings-plugins = Pemalam
settings-plugins-words = tetapan pemalam
settings-orchestration-words = orkestrator model untuk setiap peranan calon Effort tambah peranan had penggunaan hampir dicapai kekuatan model tetapkan semula kepada lalai

## バージョン

settings-versions = Versi
settings-versions-words = versi gasho-hub gasho-daemon gasho-gpui API pemalam salin kemas kini
settings-versions-hub = Pelayan Gasho (gasho-hub)
settings-versions-build = Binaan aplikasi
settings-versions-plugin-api = API pemalam
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = API pemalam { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Salin versi
settings-versions-copied = Disalin
settings-versions-update = Kemas kini kepada { $version }
settings-versions-newer = { $version } sudah dikeluarkan
settings-versions-open-updates = Buka kemas kini pada skrin Peranti

## ログ

settings-logs = Log
settings-logs-words = log rekod ralat amaran eksport
settings-logs-source = Log yang dipaparkan
settings-logs-level = Tahap
settings-logs-level-all = Semua tahap
settings-logs-level-info = Maklumat ke atas
settings-logs-level-warn = Amaran ke atas
settings-logs-level-error = Ralat sahaja
settings-logs-since = Hari pertama
settings-logs-since-all = Dari mula
settings-logs-since-day = Dari: { $day }
settings-logs-until = Hari terakhir
settings-logs-until-all = Hingga yang terbaharu
settings-logs-until-day = Hingga: { $day }
settings-logs-search = Tapis mengikut perkataan
settings-logs-refresh = Muat semula
settings-logs-export = Eksport
settings-logs-offline = Log tidak dapat dibaca kerana tiada sambungan.
settings-logs-outdated = Untuk membaca log, kemas kini: { $programs }
settings-logs-off = Log dimatikan dalam tetapan.
settings-logs-unreadable = Log tidak dapat dibaca.
settings-logs-no-answer = Tiada jawapan diterima.
settings-logs-none = Tiada baris yang sepadan.
settings-logs-empty = Belum ada log.
settings-logs-end = Tiada log yang lebih lama.
settings-logs-searched = Tiada baris yang sepadan setakat ini.
settings-logs-search-on = Teruskan carian
settings-logs-skipped = Baris yang tidak dapat dibaca: { $count }
settings-logs-saved = Disimpan: { $file }
settings-logs-not-saved = Tidak dapat menyimpannya: { $error }

## モニタ

settings-monitor = Monitor
settings-monitor-words = perkakasan monitor CPU GPU memori cakera rangkaian beban penggunaan
settings-monitor-every = Dikemas kini setiap 2 saat
settings-monitor-outdated = Kemas kini gasho-daemon dan pelayan Gasho untuk melihatnya.
settings-monitor-outdated-direct = Kemas kini gasho-daemon untuk melihatnya.
settings-monitor-behind = Kemas kini dijeda selagi tetingkap berada di belakang tetingkap lain.
settings-monitor-stopped = Kemas kini telah terhenti.
settings-monitor-cores = { $count } teras
settings-monitor-load = Beban { $load }
settings-monitor-disk = Cakera
settings-monitor-network = Rangkaian
settings-monitor-read = Baca { $speed }
settings-monitor-written = Tulis { $speed }
settings-monitor-received = Diterima { $speed }
settings-monitor-sent = Dihantar { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Maksimum { $speed }
settings-monitor-graph = 5 minit lalu: { $values }
settings-monitor-range = { $low } hingga { $high }
settings-monitor-gpus-unreadable = Nilai GPU tidak dapat dibaca
settings-monitor-no-gpu = Tiada GPU
settings-monitor-gpu-driver = Penggunaan tidak dapat dibaca kerana nvidia-smi tidak tersedia
settings-monitor-gpu-permission = Penggunaan tidak dapat dibaca tanpa kebenaran
settings-monitor-gpu-unsupported = Penggunaan GPU ini tidak dapat dibaca
settings-monitor-unreadable = Tidak dapat dibaca
settings-monitor-disk-space-unreadable = Ruang yang digunakan tidak dapat dibaca
settings-monitor-disk-speed-unreadable = Kelajuan baca dan tulis tidak dapat dibaca

## Errors

settings-file-missing = Fail tetapan tidak ditemui.
settings-not-saved = Tidak dapat menyimpannya: { $error }
settings-refused = Pelayan Gasho menolaknya.
settings-no-answer = Tiada jawapan diterima.
