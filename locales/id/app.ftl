# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } sudah selesai
app-notification-error = { $session } berhenti karena error
app-notification-question = { $session } punya pertanyaan untuk Anda
app-notification-plan = { $session } menunggu Anda menyetujui rencananya
app-notification-permission = { $session } menunggu izin Anda
app-notification-idle = { $session } siap menerima prompt
app-notice-done = Selesai membalas
app-notice-permission = Menunggu Anda
app-notice-idle = Siap menerima prompt
app-notice-error = Berhenti karena error
app-notification-open = Buka

## Before the connection (src/ui/auth.rs)

app-connecting = Menghubungkan ke server Gasho…
app-connect-failed = Tidak dapat terhubung ke server Gasho
app-connect-failed-note = Sedang mencoba lagi secara otomatis. Jika Anda mengubah URL, tekan “Hubungkan ulang”.
app-server-url = URL server
app-reconnect = Hubungkan ulang
app-register-again = Daftarkan ulang
app-register-title = Daftarkan perangkat ini
app-register-note = Untuk menggunakan Gasho, daftarkan perangkat ini dengan kode pendaftaran.
app-registration-code = Kode pendaftaran
app-device-name = Nama perangkat ini
app-code-how = Dapatkan kode pendaftaran dengan salah satu cara berikut. Kode berlaku selama 10 menit dan hanya dapat digunakan sekali.
app-code-by-command = Jalankan { $command } di server Gasho
app-code-by-device = Di perangkat yang sudah terdaftar, buka halaman Perangkat di Gasho
app-connects-to = Server: { $url }
app-change-server = Ubah

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Versi server Gasho (gasho-hub) lebih lama daripada aplikasi ini, jadi sebagian fitur tidak akan berfungsi dengan baik. Perbarui server Gasho di halaman Perangkat.
app-outdated = Versi aplikasi GPUI (gasho-gpui) lebih lama daripada server Gasho, jadi sebagian fitur tidak akan berfungsi dengan baik. Perbarui aplikasi GPUI.
app-open-devices = Buka Perangkat
app-open-releases = Buka rilis aplikasi GPUI
app-list-unread-newer = Gagal membaca daftar baru dari server Gasho (gasho-hub). Daftar yang ditampilkan adalah daftar sebelumnya, jadi sebagian isinya sudah usang.
app-list-unread-first = Gagal membaca daftar dari server Gasho (gasho-hub), jadi server kerja dan sesi tidak dapat ditampilkan.
app-list-unread-update = { $told } Perbarui aplikasi GPUI dan server Gasho ke versi terbaru.
app-list-unread = Gagal membaca daftar.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = { $version } tersedia. Perbarui dengan cara yang sama seperti saat menginstalnya.
app-update-by-package = { $version } tersedia. Perbarui dengan perintah ini.
app-update-move-app = { $version } tersedia. Untuk memperbarui dari sini, pindahkan { $app }.app ke folder Aplikasi, lalu buka kembali.
app-update-downloading = Mengunduh { $version } ({ $percent }%)
app-update-checking = Memeriksa { $version }…
app-update-ready = { $version } sudah siap. Jika aplikasi dibuka kembali, teks yang belum dikirim akan hilang.
app-update-ready-unsaved = { $version } sudah siap. Jika aplikasi dibuka kembali, teks yang belum dikirim dan perubahan file yang belum disimpan akan hilang.
app-update-leave = Buka kembali
app-update-leaving = Membuka kembali dengan { $version }…
app-update-failed = Gagal memperbarui ke { $version }. { $why }.
app-update-again = Coba lagi
app-update-open-release = Buka rilis
app-update-did-not-start = { $version } gagal dijalankan, jadi aplikasi kembali ke { $this }.
app-update-not-put = Gagal mengganti aplikasi dengan { $version }, jadi aplikasi dibuka kembali dengan { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Beranda
app-worktree-not-listed = Worktree ini tidak ada di bar samping.
app-worktree-empty = Worktree ini tidak memiliki sesi. Mulai sesi dengan tombol + di sebelah kanan tab, atau buka kembali percakapan sebelumnya dari riwayat di sebelah kiri.
app-worktree-empty-without-tabs = Worktree ini tidak memiliki sesi. Mulai sesi, atau buka kembali percakapan sebelumnya dari riwayat di sebelah kiri baris atas.
app-worktree-of-registered = Ini worktree dari repositori yang Anda tambahkan, jadi tetap ada di bar samping selama masih terdaftar di Git.
app-worktree-of-registered-named = Ini worktree dari repositori yang Anda tambahkan ({ $repo }), jadi tetap ada di bar samping selama masih terdaftar di Git.
app-worktree-forget = Keluarkan dari bar samping
app-session-starting = Memulai sesi. Sesi akan segera muncul.
app-session-not-gasho = Sesi ini tidak ditampilkan karena tidak dimulai dari Gasho.
app-session-missing = Sesi ini tidak ditemukan. Sesi sudah berakhir, atau gasho-daemon di server kerja ini tidak terhubung.
app-session-missing-on = Sesi ini tidak ditemukan. Sesi sudah berakhir, atau gasho-daemon di { $server } tidak terhubung.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Cari worktree, sesi, dan tindakan
app-palette-none = Tidak ada yang cocok dengan “{ $query }”
app-palette-move = Pindah
app-palette-run = Jalankan
app-palette-toggle = Buka atau tutup
app-palette-actions = Tindakan
app-palette-pages = Halaman
app-palette-worktrees = Worktree
app-palette-sessions = Sesi
app-palette-open-sidebar = Buka bar samping
app-palette-fold-sidebar = Ciutkan bar samping
app-palette-next = Ke worktree berikutnya
app-palette-no-next = Ini worktree terakhir di bar samping.
app-palette-previous = Ke worktree sebelumnya
app-palette-no-previous = Ini worktree pertama di bar samping.
app-palette-next-session = Ke sesi berikutnya
app-palette-no-next-session = Ini sesi terakhir di bar samping.
app-palette-previous-session = Ke sesi sebelumnya
app-palette-no-previous-session = Ini sesi pertama di bar samping.
app-palette-delete-session = Hapus sesi yang terbuka…
app-palette-no-session = Tersedia saat ada sesi yang terbuka.
app-palette-new-session = Sesi baru…
app-palette-repos = Tambah/keluarkan repositori…
app-palette-clone = Clone repositori…
app-palette-settings = Pengaturan
app-palette-accounts = Akun
app-palette-branch = Branch { $branch }
app-palette-folder = Folder { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = Nama grup baru
app-heading-name = Nama grup
app-filter-conversations = Filter menurut prompt atau baris pertama
app-search-settings = Cari pengaturan
app-login-code = Kode
app-api-name = Contoh: Server inferensi kantor
app-reaction-name = Contoh: epic-review
app-folder-name = Contoh: my-workspace
app-clone-repo = owner/name atau URL GitHub
app-clone-folder = Jika kosong, nama repositori digunakan
app-other-answer = Lainnya (jawab dengan kata-kata sendiri)
app-plan-feedback = Tulis apa yang perlu diubah, lalu Claude akan menyusun ulang rencananya
app-screen-feedback = Beri tahu { $agent } alasannya, atau apa yang harus dilakukan sebagai gantinya (opsional)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Untuk menggunakannya, atur model dan kunci API di ~/.qwen/ di { $server }.
app-agent-needs-login = Untuk menggunakannya, jalankan { $command } di { $server }.
app-agent-not-checked = Tidak dapat memeriksa { $agent } di { $server }.
app-launch-tip = { $action }: { $agent } (klik kanan atau tekan lama untuk memilih agen)
app-folder-missing = Masukkan folder.
app-launched = Dimulai
app-launched-warning = Dimulai ({ $warning })
app-not-launched = Gagal memulai.
app-not-launched-in = Sesi baru di “{ $worktree }”: { $why }
app-unknown-reason = alasan tidak diketahui
app-register-folder-in-panel = Anda dapat menambahkan folder ini dari “Tambah repositori” di bar samping.
app-register-folder-in-menu = Anda dapat menambahkan folder ini dari “Tambah/keluarkan repositori…” di menu filter.

## The open session (src/ui/mod.rs)

app-send-failed = Gagal mengirim
app-not-sent = Gagal mengirim.
app-task-not-stopped = Gagal menghentikan.
app-not-answered = Gagal mengirim jawaban.
app-cancel-failed = Gagal membatalkan.
app-background-not-kept = Gagal menyimpan status buka-tutup daftar latar belakang. { $error }
app-skills-outdated = gasho-daemon di server kerja ini sudah usang, jadi tidak dapat menyarankan skill. Perbarui gasho-daemon.
app-skills-failed = Gagal memuat skill: { $error }
app-skills-not-loaded = alasan tidak diketahui
app-skills-loading = Memuat skill…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = Tidak dapat melampirkan file di sesi ini.
app-attach-remove = Tidak dapat melampirkan file di sesi ini. Keluarkan lampirannya.
app-attach-pick = Pilih file untuk dilampirkan
app-attach-pick-failed = Gagal membuka pemilih file: { $error }
app-save-where-failed = Gagal membuka dialog penyimpanan: { $error }
app-file-saved = Tersimpan: { $path }
app-file-not-saved = Gagal menyimpan: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Gagal memuat percakapan sebelumnya.
app-history-not-reopened = Gagal membuka kembali percakapan.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Gagal logout: { $error }
app-worktree-not-moved = Gagal memindahkan { $worktrees } ({ $reason }).
app-worktree-not-moved-first = “{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, “{ $worktree }”
app-sidebar-not-kept = Gagal menyimpan status bar samping. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Tersedia
app-agent-logged-out = Belum login
app-agent-unknown = Gagal memeriksa
app-agy-missing = agy tidak ditemukan (letakkan di PATH, atau arahkan GASHO_AGY_BIN ke lokasinya)
app-agy-hub-outdated = Perbarui server Gasho ke { $version } atau yang lebih baru untuk menggunakannya

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Terbuka
app-ref-draft = Draf
app-ref-done = Selesai
app-ref-not-planned = Tidak direncanakan
app-ref-merged = Di-merge
app-ref-closed = Ditutup
app-ref-issue-opened = membuka ini pada { $date }
app-ref-pr-opened = membuka ini pada { $date }
app-ref-pr-merged = · ditutup pada { $date }
app-ref-files = { $count } file
app-ref-no-changes = Tidak ada perubahan
app-ref-sub-issues = Sub-issue { $done }/{ $total }
app-ref-no-sub-issues = Tidak ada sub-issue
app-ref-comments = { $count } komentar
app-ref-closed-on = Ditutup pada { $date }
app-ref-missing = #{ $number } tidak ditemukan
app-ref-failed = Gagal memuat dari GitHub
app-ref-gh-logged-out = gh belum login di mesin ini. Jalankan gh auth login di terminal untuk melihatnya.
app-ref-rate-limit = Batas API sudah tercapai. Coba lagi nanti.
app-ref-gh-missing = gh belum terinstal di mesin ini.

## Small parts

app-resize-tip = Seret untuk mengubah lebar (klik dua kali untuk mengembalikan)
app-undo = Urungkan
app-badge = { $count } sesi menunggu Anda
app-desktop-comment = Aplikasi native { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Tidak dapat menentukan lokasi file pengaturan (atur { $variable })
app-config-failed = Tidak dapat membaca atau menulis file pengaturan: { $error }
app-settings-not-kept = Gagal menyimpan pengaturan. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Perangkat ini tidak terdaftar.
app-hub-shuts-out = Server Gasho tidak mengizinkan koneksi dari jaringan perangkat ini. Periksa pengaturan server (GASHO_ALLOW_NETS), atau gunakan https:// di URL-nya.
app-hub-too-old = gasho-hub ini versi lama. Protokolnya { $protocol }, sedangkan aplikasi ini mendukung { $from }–{ $to }.
app-hub-too-new = Aplikasi GPUI ini versi lama. Protokol gasho-hub adalah { $protocol }, sedangkan aplikasi ini mendukung { $from }–{ $to }.
app-hub-url = URL harus diawali dengan http:// atau https://: { $url }
app-hub-not-there = { $url } tidak merespons sebagai server Gasho ({ $why }). { $then }
app-hub-not-where-told = { $hub }, yang ditunjuk oleh { $url }, tidak merespons sebagai server Gasho ({ $why })
app-hub-unreachable = Tidak dapat terhubung ke server Gasho.
app-hub-status = { $path } mengembalikan { $status }
app-hub-status-alone = Server Gasho mengembalikan { $status }
app-hub-status-why = Server Gasho mengembalikan { $status }: { $why }
app-hub-odd-answer = Respons dari { $path } tidak sesuai dengan format respons server Gasho
app-hub-not-ok = { $path } mengembalikan ok: false
app-hub-not-json = Respons dari { $path } bukan JSON dengan { "{" }"hub"{ "}" }
app-hub-not-url = hub di { $path } bukan URL: { $value }
app-hub-redirect-not-followed = { $path } mengalihkan ke alamat lain, tetapi aplikasi ini tidak beralih ke sana secara otomatis. Jika Anda memindahkan server, daftarkan ulang perangkat ini dengan URL baru.
app-hub-not-followed = { $path } menunjuk ke { $hub }, tetapi aplikasi ini tidak beralih ke sana secara otomatis. Jika Anda memindahkan server, daftarkan ulang perangkat ini dengan URL baru.
app-hub-no-cookie = Respons server Gasho tidak memiliki cookie gasho_device
app-hub-refused-too-often = Terlalu banyak percobaan. Tunggu beberapa menit, lalu masukkan kode lagi.
app-hub-refused-code = Kode salah, sudah digunakan, atau kedaluwarsa.
app-hub-refused = Error ({ $status }): { $why }
app-hub-answer-unread = Tidak dapat membaca respons: { $error }
app-hub-file-unread = Gagal membaca file ({ $status })
app-hub-file-unread-why = Gagal membaca file ({ $status }): { $why }
app-hub-file-cut = Gagal membaca file sampai selesai: { $error }
app-hub-file-cut-or-changed = Koneksi terputus di tengah jalan, atau file berubah saat dibaca
app-hub-file-size-unknown = Ukuran file tidak dapat diketahui
app-hub-file-refused = Server kerja tidak dapat membaca file ini (403)
app-hub-file-gone = File tidak ada (dihapus atau dipindahkan)
app-hub-file-offline = Gagal membaca file karena server kerja sedang offline (503)
app-hub-file-no-answer = Server kerja tidak merespons (504)
app-hub-file-too-large = File terlalu besar (batas: { $limit } MiB)
app-hub-image-failed = Gagal membaca gambar: { $error }
app-hub-image-unread = Gagal membaca gambar ({ $status })
app-hub-download-failed = Gagal mengunduh file ({ $status })
app-hub-download-failed-why = Gagal mengunduh file ({ $status }): { $why }
app-hub-save-cut = Gagal menyimpan file sampai selesai: { $error }
app-hub-save-not-placed = Gagal menempatkan file di lokasi penyimpanan: { $error }
app-hub-no-temporary = Gagal membuat file sementara
app-hub-no-temporary-why = Gagal membuat file sementara: { $error }
app-hub-no-connection = Tidak dapat terhubung ke gasho-hub: { $error }
app-hub-component-refused = Gagal mengunduh komponen ({ $status })
app-hub-component-refused-why = Gagal mengunduh komponen ({ $status }): { $why }
app-hub-component-failed = Gagal mengunduh komponen: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = Pembaruan lain sedang berjalan. Tunggu hingga selesai.
app-update-unreachable = Tidak dapat terhubung ke situs unduhan: { $error }
app-update-status = Situs unduhan mengembalikan { $status }
app-update-answer-unread = Tidak dapat membaca respons dari situs unduhan: { $error }
app-update-cut = Unduhan terputus di tengah jalan: { $error }
app-update-no-folder = Tidak dapat membuat folder untuk pembaruan: { $error }
app-update-no-lock = Tidak dapat memperoleh lock untuk pembaruan: { $error }
app-update-not-written = Tidak dapat menyimpan hasil unduhan: { $error }
app-update-wrong-size = Ukuran { $file } adalah { $came } B, sedangkan menurut situs unduhan seharusnya { $told } B
app-update-wrong-sha256 = SHA-256 { $file } tidak cocok dengan yang diberikan situs unduhan
app-update-not-unpacked = Tidak dapat mengekstrak { $file }: { $error }
app-update-bad-path = Arsip berisi tautan, atau path yang mengarah ke luar arsip: { $path }
app-update-without-app = { $file } tidak berisi aplikasi ini
app-update-no-program = Arsip tidak berisi program yang dapat dijalankan
app-update-not-run = Tidak dapat menjalankan versi baru: { $error }
app-update-run-failed = Tidak dapat menjalankan versi baru ({ $status })
app-update-says-nothing = Versi baru tidak memberi tahu aplikasi apa itu
app-update-says-unread = Tidak dapat membaca respons versi baru
app-update-other-app = Arsip berisi { $found }, bukan { $told }
app-update-not-started = Tidak dapat memulai proses pembaruan: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Tidak dapat terhubung ke { $url }: { $error }
app-ws-cookie = Tidak dapat memasukkan token tersimpan ke cookie
app-ws-no-wait = Tidak dapat menyiapkan mekanisme tunggu untuk WebSocket: { $error }
app-ws-no-thread = Tidak dapat memulai thread WebSocket: { $error }
app-ws-handshake = Waktu handshake habis
app-ws-ping = gasho-hub tidak menjawab ping
app-ws-closed = gasho-hub menutup koneksi
app-ws-closed-code = gasho-hub menutup koneksi ({ $code })
app-ws-closed-why = gasho-hub menutup koneksi ({ $code }: { $reason })
app-ws-cut = Koneksi ke gasho-hub terputus
app-ws-kind = Tidak dapat menunggu pada jenis koneksi ini
app-ws-address = Alamat untuk { $host } tidak ditemukan
app-ws-full = Gagal mengirim karena gasho-hub tidak menerima pesan
app-ws-too-large = Gagal mengirim pesan karena terlalu besar

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = Halaman web tidak memiliki gashoHost
app-page-version = Versi gashoHost tidak cocok (halaman web: { $page }, aplikasi ini: { $app })
app-page-stopped = Aplikasi berhenti: { $error }
app-page-no-reason = Halaman web tidak memberikan alasan
app-page-no-answer = Halaman web tidak merespons
app-direct-registers-both = gasho-daemon di mesin ini juga didaftarkan, dan grup serta pengaturan tetap ada.
app-direct-back = Pakai tanpa mendaftar
app-direct-moved = gasho-daemon di mesin ini telah didaftarkan ke server Gasho. Daftarkan juga perangkat ini untuk melanjutkan.
app-direct-not-registered = Gagal mendaftarkan gasho-daemon di mesin ini: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Aplikasi Android tidak memberikan host
