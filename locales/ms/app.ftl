# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } telah selesai
app-notification-error = { $session } terhenti kerana ralat
app-notification-question = { $session } ada soalan untuk anda
app-notification-plan = { $session } menunggu anda meluluskan rancangannya
app-notification-permission = { $session } menunggu kebenaran anda
app-notification-idle = { $session } sedia untuk input
app-notice-done = Telah selesai
app-notice-permission = Menunggu anda
app-notice-idle = Sedia untuk input
app-notice-error = Terhenti kerana ralat
app-notification-open = Buka

## Before the connection (src/ui/auth.rs)

app-connecting = Menyambung ke pelayan Gasho…
app-connect-failed = Tidak dapat menyambung ke pelayan Gasho
app-connect-failed-note = Sedang mencuba lagi secara automatik. Jika anda telah menukar URL, tekan “Sambung semula”.
app-server-url = URL pelayan
app-reconnect = Sambung semula
app-register-again = Daftar semula
app-register-title = Daftarkan peranti ini
app-register-note = Untuk menggunakan Gasho, daftarkan peranti ini dengan kod pendaftaran.
app-registration-code = Kod pendaftaran
app-device-name = Nama peranti ini
app-code-how = Dapatkan kod pendaftaran dengan salah satu cara ini. Setiap kod boleh digunakan sekali sahaja, dalam masa 10 minit.
app-code-by-command = Jalankan { $command } pada pelayan Gasho
app-code-by-device = Pada peranti yang sudah didaftarkan, buka skrin Peranti dalam Gasho
app-connects-to = Pelayan: { $url }
app-change-server = Tukar

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Pelayan Gasho (gasho-hub) lebih lama daripada aplikasi ini, jadi sesetengah ciri tidak akan berfungsi dengan betul. Kemas kini pelayan Gasho pada skrin Peranti.
app-outdated = Aplikasi GPUI (gasho-gpui) lebih lama daripada pelayan Gasho, jadi sesetengah ciri tidak akan berfungsi dengan betul. Kemas kini aplikasi GPUI.
app-open-devices = Buka Peranti
app-open-releases = Buka halaman keluaran aplikasi GPUI
app-list-unread-newer = Tidak dapat membaca senarai baharu daripada pelayan Gasho (gasho-hub). Senarai yang dipaparkan ialah senarai sebelumnya, jadi sebahagiannya sudah usang.
app-list-unread-first = Tidak dapat membaca senarai daripada pelayan Gasho (gasho-hub), jadi pelayan kerja dan sesi tidak dapat dipaparkan.
app-list-unread-update = { $told } Kemas kini aplikasi GPUI dan pelayan Gasho kepada versi terkini.
app-list-unread = Tidak dapat membaca senarai.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = Versi { $version } kini tersedia. Kemas kini dengan cara yang sama seperti semasa anda memasangnya.
app-update-by-package = Versi { $version } kini tersedia. Kemas kini dengan perintah ini.
app-update-move-app = Versi { $version } kini tersedia. Untuk mengemas kini dari sini, pindahkan { $app }.app ke folder Aplikasi, kemudian buka semula.
app-update-downloading = Memuat turun versi { $version } ({ $percent }%)
app-update-checking = Menyemak versi { $version }…
app-update-ready = Versi { $version } sudah sedia. Jika anda membuka semula aplikasi, teks yang belum dihantar akan hilang.
app-update-ready-unsaved = Versi { $version } sudah sedia. Jika anda membuka semula aplikasi, teks yang belum dihantar dan perubahan fail yang belum disimpan akan hilang.
app-update-leave = Buka semula
app-update-leaving = Membuka semula dengan versi { $version }…
app-update-failed = Tidak dapat mengemas kini kepada versi { $version }. { $why }.
app-update-again = Cuba lagi
app-update-open-release = Buka halaman keluaran
app-update-did-not-start = Versi { $version } tidak dapat dimulakan, jadi versi { $this } dikembalikan.
app-update-not-put = Tidak dapat menggantikan aplikasi dengan versi { $version }, jadi aplikasi dibuka semula dengan versi { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Laman utama
app-worktree-not-listed = Worktree ini tiada dalam bar sisi.
app-worktree-empty = Worktree ini tiada sesi. Mulakan sesi dengan + di sebelah kanan tab, atau buka semula perbualan lalu daripada sejarah di sebelah kiri.
app-worktree-empty-without-tabs = Worktree ini tiada sesi. Mulakan sesi, atau buka semula perbualan lalu daripada sejarah di sebelah kiri baris di atas.
app-worktree-of-registered = Ini worktree bagi repositori yang anda tambah, jadi worktree ini kekal dalam bar sisi selagi Git menyenaraikannya.
app-worktree-of-registered-named = Ini worktree bagi repositori yang anda tambah ({ $repo }), jadi worktree ini kekal dalam bar sisi selagi Git menyenaraikannya.
app-worktree-forget = Alih keluar daripada bar sisi
app-session-starting = Memulakan sesi. Sesi akan muncul sebentar lagi.
app-session-not-gasho = Sesi ini tidak dipaparkan kerana tidak dimulakan daripada Gasho.
app-session-missing = Sesi ini tidak ditemui. Sesi sudah tamat, atau gasho-daemon pada pelayan kerja ini tidak disambungkan.
app-session-missing-on = Sesi ini tidak ditemui. Sesi sudah tamat, atau gasho-daemon pada { $server } tidak disambungkan.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Cari worktree, sesi dan tindakan
app-palette-none = Tiada padanan untuk “{ $query }”
app-palette-move = Gerak
app-palette-run = Jalankan
app-palette-toggle = Buka atau tutup
app-palette-actions = Tindakan
app-palette-pages = Halaman
app-palette-worktrees = Worktree
app-palette-sessions = Sesi
app-palette-open-sidebar = Buka bar sisi
app-palette-fold-sidebar = Runtuhkan bar sisi
app-palette-next = Pergi ke worktree seterusnya
app-palette-no-next = Ini worktree terakhir dalam bar sisi.
app-palette-previous = Pergi ke worktree sebelumnya
app-palette-no-previous = Ini worktree pertama dalam bar sisi.
app-palette-next-session = Pergi ke sesi seterusnya
app-palette-no-next-session = Ini sesi terakhir dalam bar sisi.
app-palette-previous-session = Pergi ke sesi sebelumnya
app-palette-no-previous-session = Ini sesi pertama dalam bar sisi.
app-palette-delete-session = Padam sesi yang terbuka…
app-palette-no-session = Tersedia semasa ada sesi yang terbuka.
app-palette-new-session = Sesi baharu…
app-palette-repos = Urus repositori…
app-palette-clone = Klon repositori…
app-palette-settings = Tetapan
app-palette-accounts = Akaun
app-palette-branch = Cawangan { $branch }
app-palette-folder = Folder { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = Nama bagi tajuk baharu
app-heading-name = Nama tajuk
app-filter-conversations = Tapis mengikut gesaan atau baris pertama
app-search-settings = Cari tetapan
app-login-code = Kod
app-api-name = Contoh: Pelayan inferens syarikat
app-reaction-name = Contoh: epic-review
app-folder-name = Contoh: my-workspace
app-clone-repo = owner/name atau URL GitHub
app-clone-folder = Nama repositori jika kosong
app-other-answer = Lain-lain (jawab dengan kata-kata anda sendiri)
app-plan-feedback = Nyatakan apa yang perlu diubah, dan Claude akan merancang semula
app-screen-feedback = Beritahu { $agent } sebabnya, atau apa yang perlu dibuat sebagai ganti (pilihan)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Untuk menggunakannya, tetapkan model dan kunci API dalam ~/.qwen/ pada { $server }.
app-agent-needs-login = Untuk menggunakannya, jalankan { $command } pada { $server }.
app-agent-not-checked = Tidak dapat menyemak { $agent } pada { $server }.
app-launch-tip = { $action }: { $agent } (klik kanan atau tekan lama untuk memilih ejen)
app-folder-missing = Masukkan folder.
app-launched = Telah dimulakan
app-launched-warning = Telah dimulakan ({ $warning })
app-not-launched = Tidak dapat memulakannya.
app-not-launched-in = Sesi baharu dalam “{ $worktree }”: { $why }
app-unknown-reason = sebab tidak diketahui
app-register-folder-in-panel = Anda boleh menambah folder ini melalui “Tambah repositori” dalam bar sisi.
app-register-folder-in-menu = Anda boleh menambah folder ini melalui “Urus repositori…” dalam menu tapisan.

## The open session (src/ui/mod.rs)

app-send-failed = Tidak dapat menghantarnya
app-not-sent = Tidak dapat menghantarnya.
app-task-not-stopped = Tidak dapat menghentikannya.
app-not-answered = Tidak dapat menghantar jawapan.
app-cancel-failed = Tidak dapat membatalkannya.
app-background-not-kept = Tidak dapat menyimpan sama ada senarai latar belakang dibuka. { $error }
app-skills-outdated = Versi gasho-daemon pada pelayan kerja ini terlalu lama untuk mencadangkan kemahiran. Kemas kini gasho-daemon.
app-skills-failed = Tidak dapat memuatkan kemahiran: { $error }
app-skills-not-loaded = sebab tidak diketahui
app-skills-loading = Memuatkan kemahiran…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = Fail tidak boleh dilampirkan dalam sesi ini.
app-attach-remove = Fail tidak boleh dilampirkan dalam sesi ini. Alih keluar lampiran.
app-attach-pick = Pilih fail untuk dilampirkan
app-attach-pick-failed = Tidak dapat membuka pemilih fail: { $error }
app-save-where-failed = Tidak dapat membuka dialog simpan: { $error }
app-file-saved = Disimpan: { $path }
app-file-not-saved = Tidak dapat menyimpannya: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Tidak dapat memuatkan perbualan lalu.
app-history-not-reopened = Tidak dapat membuka semula perbualan.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Tidak dapat log keluar: { $error }
app-worktree-not-moved = Tidak dapat memindahkan { $worktrees } ({ $reason }).
app-worktree-not-moved-first = “{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, “{ $worktree }”
app-sidebar-not-kept = Tidak dapat menyimpan keadaan bar sisi. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Tersedia
app-agent-logged-out = Belum log masuk
app-agent-unknown = Tidak dapat menyemaknya
app-agy-missing = agy tidak ditemui (letakkannya dalam PATH, atau tetapkan GASHO_AGY_BIN kepada lokasinya)
app-agy-hub-outdated = Kemas kini pelayan Gasho kepada { $version } atau lebih baharu untuk menggunakannya

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Terbuka
app-ref-draft = Draf
app-ref-done = Selesai
app-ref-not-planned = Tidak dirancang
app-ref-merged = Digabungkan
app-ref-closed = Ditutup
app-ref-issue-opened = membuka isu ini pada { $date }
app-ref-pr-opened = membuka PR ini pada { $date }
app-ref-pr-merged = · ditutup pada { $date }
app-ref-files = { $count } fail
app-ref-no-changes = Tiada perubahan
app-ref-sub-issues = Subisu { $done }/{ $total }
app-ref-no-sub-issues = Tiada subisu
app-ref-comments = { $count } komen
app-ref-closed-on = Ditutup pada { $date }
app-ref-missing = #{ $number } tidak ditemui
app-ref-failed = Tidak dapat memuatkannya daripada GitHub
app-ref-gh-logged-out = Anda belum log masuk ke gh pada mesin ini. Jalankan gh auth login dalam terminal untuk melihatnya.
app-ref-rate-limit = Had API telah dicapai. Cuba lagi sebentar nanti.
app-ref-gh-missing = gh tidak dipasang pada mesin ini.

## Small parts

app-resize-tip = Seret untuk mengubah lebar (dwiklik untuk menetapkan semula)
app-undo = Buat asal
app-badge = { $count } sesi menunggu anda
app-desktop-comment = Aplikasi natif { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Tidak dapat menentukan lokasi fail tetapan (tetapkan { $variable })
app-config-failed = Tidak dapat membaca atau menulis fail tetapan: { $error }
app-settings-not-kept = Tidak dapat menyimpan tetapan. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Peranti ini tidak didaftarkan.
app-hub-shuts-out = Pelayan Gasho tidak membenarkan sambungan daripada rangkaian peranti ini. Semak tetapan pelayan (GASHO_ALLOW_NETS), atau gunakan URL https:// sebagai ganti.
app-hub-too-old = Versi gasho-hub ini terlalu lama. Protokolnya ialah { $protocol }, sedangkan aplikasi ini berfungsi dengan { $from }–{ $to }.
app-hub-too-new = Versi aplikasi GPUI ini terlalu lama. Protokol gasho-hub ialah { $protocol }, sedangkan aplikasi ini berfungsi dengan { $from }–{ $to }.
app-hub-url = URL mesti bermula dengan http:// atau https://: { $url }
app-hub-not-there = { $url } tidak menjawab sebagai pelayan Gasho ({ $why }). { $then }
app-hub-not-where-told = { $hub }, yang ditunjukkan oleh { $url }, tidak menjawab sebagai pelayan Gasho ({ $why })
app-hub-unreachable = Tidak dapat menyambung ke pelayan Gasho.
app-hub-status = { $path } memulangkan { $status }
app-hub-status-alone = Pelayan Gasho memulangkan { $status }
app-hub-status-why = Pelayan Gasho memulangkan { $status }: { $why }
app-hub-odd-answer = Jawapan daripada { $path } bukan dalam bentuk jawapan pelayan Gasho
app-hub-not-ok = { $path } memulangkan ok: false
app-hub-not-json = Jawapan daripada { $path } bukan JSON dengan { "{" }"hub"{ "}" }
app-hub-not-url = Nilai hub dalam { $path } bukan URL: { $value }
app-hub-redirect-not-followed = { $path } mengubah hala ke alamat lain, tetapi aplikasi ini tidak bertukar ke alamat itu secara automatik. Jika anda telah memindahkan pelayan, daftar semula dengan URL baharu.
app-hub-not-followed = Aplikasi ini tidak bertukar secara automatik ke { $hub }, yang ditunjukkan oleh { $path }. Jika anda telah memindahkan pelayan, daftar semula dengan URL baharu.
app-hub-no-cookie = Jawapan pelayan Gasho tidak mengandungi kuki gasho_device
app-hub-refused-too-often = Terlalu banyak percubaan. Tunggu beberapa minit, kemudian masukkan kod sekali lagi.
app-hub-refused-code = Kod ini salah, sudah digunakan atau sudah tamat tempoh.
app-hub-refused = Ralat ({ $status }): { $why }
app-hub-answer-unread = Tidak dapat membaca jawapan: { $error }
app-hub-file-unread = Tidak dapat membaca fail ({ $status })
app-hub-file-unread-why = Tidak dapat membaca fail ({ $status }): { $why }
app-hub-file-cut = Tidak dapat membaca keseluruhan fail: { $error }
app-hub-file-cut-or-changed = Sambungan terputus di pertengahan jalan, atau fail berubah semasa dibaca
app-hub-file-size-unknown = Tidak dapat mengetahui saiz fail
app-hub-file-refused = Pelayan kerja tidak dapat membaca fail ini (403)
app-hub-file-gone = Fail tiada (telah dipadamkan atau dialihkan)
app-hub-file-offline = Tidak dapat membaca fail kerana pelayan kerja berada di luar talian (503)
app-hub-file-no-answer = Pelayan kerja tidak memberikan respons (504)
app-hub-file-too-large = Fail terlalu besar (had: { $limit } MiB)
app-hub-image-failed = Tidak dapat membaca imej: { $error }
app-hub-image-unread = Tidak dapat membaca imej ({ $status })
app-hub-download-failed = Tidak dapat memuat turun fail ({ $status })
app-hub-download-failed-why = Tidak dapat memuat turun fail ({ $status }): { $why }
app-hub-save-cut = Tidak dapat menyimpan keseluruhan fail: { $error }
app-hub-save-not-placed = Tidak dapat meletakkan fail di lokasi simpanannya: { $error }
app-hub-no-temporary = Tidak dapat mencipta fail sementara
app-hub-no-temporary-why = Tidak dapat mencipta fail sementara: { $error }
app-hub-no-connection = Tidak dapat menyambung ke gasho-hub: { $error }
app-hub-component-refused = Tidak dapat memuat turun komponen ({ $status })
app-hub-component-refused-why = Tidak dapat memuat turun komponen ({ $status }): { $why }
app-hub-component-failed = Tidak dapat memuat turun komponen: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = Kemas kini lain sedang dijalankan. Tunggu sehingga selesai.
app-update-unreachable = Tidak dapat menyambung ke laman muat turun: { $error }
app-update-status = Laman muat turun memulangkan { $status }
app-update-answer-unread = Tidak dapat membaca jawapan daripada laman muat turun: { $error }
app-update-cut = Muat turun terputus: { $error }
app-update-no-folder = Tidak dapat mencipta folder untuk kemas kini: { $error }
app-update-no-lock = Tidak dapat memperoleh penguncian untuk kemas kini: { $error }
app-update-not-written = Tidak dapat menyimpan fail yang dimuat turun: { $error }
app-update-wrong-size = Saiz { $file } ialah { $came } B, tetapi laman muat turun menyatakan { $told } B
app-update-wrong-sha256 = SHA-256 bagi { $file } tidak sepadan dengan nilai yang diberikan oleh laman muat turun
app-update-not-unpacked = Tidak dapat mengekstrak { $file }: { $error }
app-update-bad-path = Arkib mengandungi pautan, atau laluan yang menghala ke luar arkib: { $path }
app-update-without-app = { $file } tidak mengandungi aplikasi ini
app-update-no-program = Arkib tidak mengandungi program yang boleh dijalankan
app-update-not-run = Tidak dapat menjalankan versi baharu: { $error }
app-update-run-failed = Tidak dapat menjalankan versi baharu ({ $status })
app-update-says-nothing = Versi baharu tidak menyatakan identiti aplikasinya
app-update-says-unread = Tidak dapat membaca jawapan daripada versi baharu
app-update-other-app = Arkib mengandungi { $found }, bukan { $told }
app-update-not-started = Tidak dapat memulakan proses kemas kini: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Tidak dapat menyambung ke { $url }: { $error }
app-ws-cookie = Tidak dapat memasukkan token yang disimpan ke dalam kuki
app-ws-no-wait = Tidak dapat menyediakan mekanisme menunggu WebSocket: { $error }
app-ws-no-thread = Tidak dapat memulakan bebenang WebSocket: { $error }
app-ws-handshake = Jabat tangan tamat masa
app-ws-ping = gasho-hub tidak menjawab ping
app-ws-closed = gasho-hub menutup sambungan
app-ws-closed-code = gasho-hub menutup sambungan ({ $code })
app-ws-closed-why = gasho-hub menutup sambungan ({ $code }: { $reason })
app-ws-cut = Sambungan ke gasho-hub terputus
app-ws-kind = Tidak dapat menunggu sambungan jenis ini
app-ws-address = Tidak dapat menemui alamat untuk { $host }
app-ws-full = Tidak dapat dihantar kerana gasho-hub tidak menerima mesej
app-ws-too-large = Mesej tidak dapat dihantar kerana terlalu besar

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = Halaman tidak mempunyai gashoHost
app-page-version = Versi gashoHost tidak sepadan (halaman: { $page }, aplikasi ini: { $app })
app-page-stopped = Aplikasi terhenti: { $error }
app-page-no-reason = Halaman tidak memberikan sebab
app-page-no-answer = Halaman tidak menjawab
app-direct-registers-both = gasho-daemon pada mesin ini turut didaftarkan, dan tajuk serta tetapan dikekalkan.
app-direct-back = Guna tanpa mendaftar
app-direct-moved = gasho-daemon pada mesin ini telah didaftarkan dengan pelayan Gasho. Daftarkan peranti ini juga untuk menyambung kerja anda.
app-direct-not-registered = Tidak dapat mendaftarkan gasho-daemon pada mesin ini: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Aplikasi Android tidak memberikan hos
