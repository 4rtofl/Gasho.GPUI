# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Pengaturan
settings-none-found = Tidak ada pengaturan yang cocok.
settings-agents-heading = Default untuk sesi baru
settings-agents = Agen

## 一般

settings-general = Umum
settings-general-value-on = Kirim dengan Ctrl+Enter: Aktif
settings-general-value-off = Kirim dengan Ctrl+Enter: Nonaktif
settings-general-words = kirim dengan Ctrl+Enter baris baru Return

settings-ctrl-enter-send = Kirim dengan Ctrl+Enter
settings-ctrl-enter-send-description = Jika aktif, Enter membuat baris baru di kotak pesan, dan Ctrl+Enter (⌘+Enter di macOS) mengirim pesan. Jika nonaktif, Enter mengirim pesan, dan Shift+Enter membuat baris baru. Pengaturan ini hanya untuk perangkat ini.
settings-ctrl-enter-send-not-saved = Gagal menyimpan cara mengirim pesan. { $error }

## 表示

settings-display = Tampilan
settings-display-value = Teks percakapan { $size }px
settings-display-words = ukuran teks percakapan font huruf contoh kembalikan ke default

settings-theme = Tema
settings-theme-description = Warna seluruh tampilan. Sebelum Anda memilih tema, warnanya mengikuti plugin tema yang aktif. Pengaturan ini hanya untuk perangkat ini.
settings-theme-gasho = Gasho (default)
settings-theme-light = Terang
settings-theme-not-saved = Gagal menyimpan tema. { $error }
settings-theme-plugin-note = Tema dapat dipilih di Pengaturan, pada bagian “Tampilan”.
settings-theme-words = tema warna skema warna

settings-island-header = Tampilkan header sebagai Dynamic Island
settings-island-header-description = Header di halaman sesi mengambang di atas percakapan sebagai Dynamic Island. Biasanya header ini terlipat, dan terbuka saat Anda mengarahkan pointer ke atasnya. Pengaturan ini hanya untuk perangkat ini.
settings-island-header-not-saved = Gagal menyimpan pengaturan header. { $error }

settings-text-size = Ukuran teks percakapan
settings-text-size-description = Teks percakapan di halaman sesi. Teks di kotak pesan tidak berubah. Pengaturan ini hanya untuk perangkat ini.
settings-text-size-description-plugins = Teks percakapan di halaman sesi dan teks yang Anda baca di halaman plugin. Teks di kotak pesan dan tombol tidak berubah. Pengaturan ini hanya untuk perangkat ini.
settings-text-size-standard = { " " }(default)
settings-text-size-reset = Kembalikan ke default
settings-text-size-smaller = Perkecil
settings-text-size-larger = Perbesar
settings-text-size-sample = Contoh
settings-text-size-not-saved = Gagal menyimpan ukuran teks. { $error }

settings-sample-request = Tombol login kadang tidak dapat ditekan. Cari penyebabnya dan perbaiki
settings-sample-cause = Penyebabnya adalah kondisi yang menonaktifkan tombol. Alamat email dengan **spasi** di awal atau akhir dianggap tidak valid.
settings-sample-trimmed = Spasi di awal dan akhir alamat sekarang dihapus sebelum diperiksa
settings-sample-tested = Satu pengujian untuk `LoginForm` ditambahkan

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Tentang “{ $title }”

## 通知

settings-notifications = Notifikasi
settings-notifications-on = Aktif · { $count } jenis
settings-notifications-off = Nonaktif
settings-notifications-words = lonceng bel notifikasi desktop beri tahu di perangkat ini notifikasi di Beranda selesai menunggu Anda siap menerima prompt error

settings-notify = Beri tahu di perangkat ini
settings-notify-description = Selama Gasho berjalan, notifikasi sistem hanya menampilkan nama sesi dan jenis notifikasi, bukan isi percakapan. Perangkat ini tidak diberi tahu saat Gasho berada di depan. Pengaturan ini hanya untuk perangkat ini.
settings-notify-choose = Aktifkan untuk memilih jenis notifikasi yang Anda terima.
settings-notify-not-saved = Gagal menyimpan pengaturan notifikasi. { $error }
settings-notify-not-shown = Gagal menampilkan notifikasi di perangkat ini: { $why }

settings-home-notify = Notifikasi di Beranda
settings-home-notify-description = Jenis yang ditampilkan dalam daftar di Beranda, pada angka di samping “Beranda”, dan pada lonceng di bar samping dan tab. Notifikasi dari jenis yang dinonaktifkan tetap disimpan. “Beri tahu di perangkat ini” menentukan jenis yang sampai ke perangkat ini. Sama di semua perangkat.

settings-notify-done = Selesai
settings-notify-done-note = Saat agen selesai membalas
settings-notify-permission = Menunggu Anda
settings-notify-permission-note = Saat permintaan izin, pertanyaan, atau rencana memerlukan jawaban Anda
settings-notify-idle = Siap menerima prompt
settings-notify-idle-note = Saat tidak ada input selama beberapa waktu setelah balasan
settings-notify-error = Error
settings-notify-error-note = Saat sesi berhenti karena error

## The agents' defaults

settings-agent-default = Default { $agent }
settings-no-effort = Tanpa Effort
settings-claude-words = agen default model default Effort default Opus Fable Sonnet Haiku
settings-agent-words = agen default model Effort
settings-qwen-words = agen default model Effort tanpa berpikir
settings-defaults-words = agen default model Effort harga

settings-default-agent = Jadikan agen default
settings-default-agent-claude = “+” menjalankan Claude Code. Opsi ini menjadi nonaktif jika Anda menjadikan agen lain sebagai default. Sama di semua perangkat.
settings-default-agent-other = “+” menjalankan { $agent }, atau Claude Code di server kerja yang tidak dapat menggunakan { $agent }. Nonaktifkan untuk kembali ke Claude Code. Sama di semua perangkat.
settings-defaults-agent = Agen default
settings-defaults-agent-description = Agen yang dijalankan “+”. Server kerja yang tidak dapat menggunakan agen pilihan Anda akan menjalankan Claude Code. Sama di semua perangkat.
settings-defaults-claude-description = Model dan Effort untuk sesi Claude Code baru, baik yang dimulai dari aplikasi, plugin, maupun gasho-daemon session launch. Jika model tidak memiliki Effort itu, sesi dimulai dengan Effort terdekat yang dimilikinya. Setelah sesi dimulai, keduanya dapat diganti di kotak pesan. Tidak digunakan saat Anda membuka kembali sesi atau membuat fork. Sama di semua perangkat.
settings-defaults-pick-model = Pilih model
settings-defaults-models = Model { $agent }
settings-defaults-price = Input ${ $input } · Output ${ $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Model untuk sesi Claude Code baru, baik yang dimulai dari aplikasi, plugin, maupun gasho-daemon session launch. Setelah sesi dimulai, modelnya dapat diganti di kotak pesan. Tidak digunakan saat Anda membuka kembali sesi atau membuat fork. Sama di semua perangkat.
settings-claude-effort-description = Effort untuk sesi Claude Code baru. Jika model tidak memilikinya, sesi dimulai dengan Effort terdekat yang dimiliki model itu. Tidak digunakan saat Anda membuka kembali sesi atau membuat fork. Sama di semua perangkat.
settings-agent-model-description = Model dan Effort untuk sesi { $agent } baru, baik yang dimulai dari aplikasi, plugin, maupun gasho-daemon session launch. Jika { $agent } di server kerja tidak memiliki salah satunya, sesi dimulai tanpa itu dan hal ini diberitahukan di aplikasi. Tidak digunakan saat Anda membuka kembali sesi atau membuat fork. Sama di semua perangkat.
settings-agent-model-description-near = Model dan Effort untuk sesi { $agent } baru, baik yang dimulai dari aplikasi, plugin, maupun gasho-daemon session launch. Jika { $agent } di server kerja tidak memiliki model itu, sesi dimulai tanpanya. Jika model tidak memiliki Effort itu, yang terdekat digunakan. Dalam kedua kasus, hal ini diberitahukan di aplikasi. Tidak digunakan saat Anda membuka kembali sesi atau membuat fork. Sama di semua perangkat.

settings-model-own = Sesuai pengaturan { $agent } di server kerja
settings-model-not-listed = Tidak ada di daftar
settings-model-not-anywhere = Tidak ada di daftar server kerja mana pun
settings-model-not-on-pro = Tidak tersedia di paket Pro
settings-more-models = Model lain
settings-no-fable-on-pro = Fable tidak dapat digunakan di server kerja dengan paket Pro. Meskipun Fable adalah model default, sesi di sana dimulai dengan model default Claude Code.
settings-no-models-yet = Buka sesi { $agent }, lalu Anda dapat memilih dari model { $agent } di sini.

settings-claude-effort-own = Dimulai sesuai pengaturan Claude Code di server kerja (effortLevel).
settings-agent-effort-own = Dimulai sesuai pengaturan { $agent }.
settings-model-without-effort = { $model } tidak memiliki tingkat Effort.
settings-effort-none = Tanpa berpikir
settings-effort-none-note = Menjawab tanpa berpikir
settings-effort-minimal-note = Menjawab hampir tanpa berpikir
settings-effort-ultra-note = Berpikir paling lama dan membagi pekerjaan secara otomatis

settings-default-model-gone = Model default “{ $model }” tidak ada di daftar { $agent } di server kerja mana pun. Sesi dimulai dengan model default bawaan { $agent }.
settings-default-effort-without = { $model } tidak memiliki tingkat Effort. Sesi dimulai tanpa Effort default “{ $effort }”.
settings-default-effort-near = { $model } tidak memiliki Effort default “{ $effort }”. Sesi dimulai dengan Effort terdekat yang dimilikinya.
settings-default-effort-not-on-model = Effort default “{ $effort }” tidak dapat digunakan dengan { $model }. Sesi dimulai dengan Effort default bawaan { $agent }.
settings-default-effort-not-on-any = Effort default “{ $effort }” tidak dapat digunakan dengan model { $agent } mana pun. Sesi dimulai dengan Effort default bawaan { $agent }.

## サイドバー

settings-sidebar = Bar samping
settings-sidebar-value-no-headings = Tidak ada grup worktree
settings-sidebar-value-headings = { $count } grup worktree
settings-sidebar-value-items = { $count } item · { $hidden } tersembunyi
settings-sidebar-words = grup worktree status buatan sendiri item bar samping ubah urutan alat lainnya kembalikan urutan semula

settings-item-look = Tampilan item bar samping
settings-item-look-description = Cara menampilkan item di bagian atas bar samping, dari “Beranda” hingga “Pengaturan”. Pengaturan ini hanya untuk perangkat ini.
settings-item-look-names = Dengan nama
settings-item-look-standard = (default)
settings-item-look-tiles = Hanya ikon
settings-item-look-not-saved = Gagal menyimpan tampilan item bar samping. { $error }
settings-item-look-words = tampilan item bar samping dengan nama hanya ikon petak

settings-items = Item bar samping
settings-items-description = Seret atau gunakan ↑↓ untuk mengubah urutan. Nonaktifkan item yang ditambahkan plugin untuk menyembunyikannya dari bar samping; item itu tetap dapat dibuka dari “Alat lainnya” di atas “Pengaturan”. Sama di semua perangkat.
settings-items-reset = Kembalikan urutan semula
settings-items-drag = Seret untuk mengubah urutan
settings-items-show = Tampilkan { $item } di bar samping
settings-items-of-gasho = Bagian dari Gasho
settings-items-of-plugin = Plugin { $plugin }
settings-items-of-plugin-hidden = Plugin { $plugin } · Ada di “Alat lainnya”
settings-items-more = Alat lainnya
settings-items-more-holds = Berisi { $count } item tersembunyi. Selalu di atas “Pengaturan”
settings-items-more-empty = Hanya muncul jika ada item tersembunyi
settings-items-last = Selalu terakhir

settings-headings = Grup worktree
settings-headings-description = Grup yang digunakan saat bar samping mengelompokkan worktree menurut “Status buatan sendiri”. Untuk melihatnya dalam urutan ini, buka menu ▤ di daftar worktree pada bar samping, lalu kelompokkan menurut “Status buatan sendiri”. Seret worktree ke grup untuk memasukkannya. Worktree yang belum Anda masukkan ke grup mana pun, dan worktree yang grupnya sudah dihapus, ditampilkan di “Lainnya” di bagian akhir. Grup dan worktree di dalamnya sama di semua perangkat.
settings-headings-count = { $count } grup
settings-headings-none = Belum ada grup. Semua worktree ditampilkan di “Lainnya”.
settings-headings-add = Tambah grup
settings-headings-delete = Hapus
settings-headings-too-long = Nama grup maksimal { $max } karakter.
settings-move-up = Pindahkan ke atas
settings-move-down = Pindahkan ke bawah

## プラグイン

settings-plugins = Plugin
settings-plugins-words = pengaturan plugin
settings-orchestration-words = orkestrasi orkestrator model untuk setiap peran kandidat Effort tambah peran sisa penggunaan tinggal sedikit batas keunggulan model kembalikan ke default

## バージョン

settings-versions = Versi
settings-versions-words = versi gasho-hub gasho-daemon gasho-gpui API plugin salin perbarui
settings-versions-hub = Server Gasho (gasho-hub)
settings-versions-build = Build aplikasi
settings-versions-plugin-api = API plugin
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = API plugin { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Salin versi
settings-versions-copied = Disalin
settings-versions-update = Perbarui ke { $version }
settings-versions-newer = { $version } sudah dirilis
settings-versions-open-updates = Buka pembaruan di halaman Perangkat

## ログ

settings-logs = Log
settings-logs-words = log catatan error peringatan ekspor
settings-logs-source = Log yang ditampilkan
settings-logs-level = Level
settings-logs-level-all = Semua level
settings-logs-level-info = Info ke atas
settings-logs-level-warn = Peringatan ke atas
settings-logs-level-error = Hanya error
settings-logs-since = Hari pertama
settings-logs-since-all = Dari awal
settings-logs-since-day = Dari: { $day }
settings-logs-until = Hari terakhir
settings-logs-until-all = Sampai yang terbaru
settings-logs-until-day = Sampai: { $day }
settings-logs-search = Filter dengan kata
settings-logs-refresh = Muat ulang
settings-logs-export = Ekspor
settings-logs-offline = Log tidak dapat dibaca karena tidak terhubung.
settings-logs-outdated = Untuk membaca log, perbarui: { $programs }
settings-logs-off = Log dinonaktifkan di pengaturan.
settings-logs-unreadable = Gagal membaca log.
settings-logs-no-answer = Tidak ada jawaban.
settings-logs-none = Tidak ada baris yang cocok.
settings-logs-empty = Belum ada log.
settings-logs-end = Tidak ada log yang lebih lama.
settings-logs-searched = Belum ada baris yang cocok sampai di sini.
settings-logs-search-on = Lanjutkan pencarian
settings-logs-skipped = Baris yang tidak dapat dibaca: { $count }
settings-logs-saved = Tersimpan: { $file }
settings-logs-not-saved = Gagal menyimpan: { $error }

## モニタ

settings-monitor = Monitor
settings-monitor-words = perangkat keras monitor CPU GPU memori disk jaringan beban penggunaan
settings-monitor-every = Diperbarui setiap 2 detik
settings-monitor-outdated = Perbarui gasho-daemon dan server Gasho untuk melihatnya.
settings-monitor-outdated-direct = Perbarui gasho-daemon untuk melihatnya.
settings-monitor-behind = Pembaruan dijeda selama jendela berada di belakang jendela lain.
settings-monitor-stopped = Pembaruan terhenti.
settings-monitor-cores = { $count } core
settings-monitor-load = Beban { $load }
settings-monitor-disk = Disk
settings-monitor-network = Jaringan
settings-monitor-read = Baca { $speed }
settings-monitor-written = Tulis { $speed }
settings-monitor-received = Diterima { $speed }
settings-monitor-sent = Dikirim { $speed }
settings-monitor-speed = { $amount }/dtk
settings-monitor-highest = Maksimum { $speed }
settings-monitor-graph = 5 menit terakhir: { $values }
settings-monitor-range = { $low } hingga { $high }
settings-monitor-gpus-unreadable = Nilai GPU tidak dapat dibaca
settings-monitor-no-gpu = Tidak ada GPU
settings-monitor-gpu-driver = Penggunaan tidak dapat dibaca karena nvidia-smi tidak tersedia
settings-monitor-gpu-permission = Penggunaan tidak dapat dibaca tanpa izin
settings-monitor-gpu-unsupported = Penggunaan GPU ini tidak dapat dibaca
settings-monitor-unreadable = Tidak dapat dibaca
settings-monitor-disk-space-unreadable = Ruang yang terpakai tidak dapat dibaca
settings-monitor-disk-speed-unreadable = Kecepatan baca dan tulis tidak dapat dibaca

## Errors

settings-file-missing = File pengaturan tidak ditemukan.
settings-not-saved = Gagal menyimpan: { $error }
settings-refused = Server Gasho menolaknya.
settings-no-answer = Tidak ada jawaban.
