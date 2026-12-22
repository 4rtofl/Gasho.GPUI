# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Perangkat
devices-machines = Server kerja
devices-browsers = Browser
devices-add-machine = Daftarkan server kerja
devices-add-browser = Daftarkan browser
devices-shown-once-connected = Ditampilkan setelah terhubung ke server Gasho.
devices-no-machines = Belum ada server kerja
devices-no-senju = Belum ada Senju

## The sentence at the top, and what it offers

devices-see-changes = Lihat perubahan
devices-update-all = Perbarui semua ({ $count })
devices-updating-all = Memperbarui ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Memperbarui ke { $version }
devices-lost-machine = Tidak dapat menjangkau { $name }
devices-lost-machine-latin = Tidak dapat menjangkau { $name }
devices-lost-machine-since = Sudah lebih dari 2 menit sejak dimulai ulang
devices-lost-hub = Tidak dapat menjangkau server Gasho
devices-lost-hub-since = Sudah lebih dari 2 menit sejak dimulai ulang
devices-offline = Tidak terhubung ke server Gasho
devices-offline-note = Status terkini akan ditampilkan setelah terhubung lagi
devices-some-not-updated = Ada yang gagal diperbarui
devices-some-not-updated-to = Ada yang gagal diperbarui ke { $version }
devices-still-previous = { $count } masih di versi sebelumnya
devices-not-logged-in = Belum login ke { $agent }
devices-not-logged-in-note = Tidak dapat menggunakan { $agent } di { $machine }
devices-db-failing = Server Gasho tidak dapat menulis ke databasenya
devices-db-failing-note = Selama itu, peristiwa, notifikasi, dan tindakan tidak dicatat
devices-checking = Memeriksa versi terbaru
devices-update-out = { $version } tersedia
devices-can-update = Siap diperbarui: { $names }
devices-update-by-command = Perbarui dengan perintah langsung di mesinnya: { $names }
devices-machine-count = { $count } server kerja
devices-updated-to = Diperbarui ke { $version }
devices-does-not-check = Server Gasho ini tidak memeriksa versi terbaru
devices-check-failed = Gagal memeriksa versi terbaru
devices-latest-unknown = Versi terbaru belum diketahui
devices-all-latest = Semua sudah versi terbaru
devices-checked = Diperiksa { $ago }
devices-check-now = Periksa sekarang

## The steps of an update

devices-step-install = Menginstal versi baru
devices-step-check = Memeriksa apakah versi baru dapat dijalankan
devices-step-wait = Menunggu prompt dalam antrean dikirim
devices-step-restart = Beralih versi dan memulai ulang
devices-step-trial = Menguji versi baru
devices-step-unknown = Sedang diproses
devices-hub-step-check = Memeriksa apakah versi baru dapat dijalankan dan membuka database
devices-hub-step-drain = Menunggu perintah yang sedang diproses selesai
devices-hub-step-restart = Beralih versi dan memulai ulang
devices-hub-step-trial = Menguji versi baru (sekitar 1 menit; jika gagal dijalankan, versi sebelumnya dikembalikan secara otomatis)
devices-trial = Menguji versi baru (jika gagal dijalankan, versi sebelumnya dikembalikan secara otomatis)
devices-trial-for = Menguji versi baru (sekitar { $length }; jika gagal dijalankan, versi sebelumnya dikembalikan secara otomatis)
devices-minutes = { $count } menit
devices-seconds = { $count } detik

## The cards

devices-hub-version-unknown = gasho-hub · versi tidak diketahui
devices-version-unknown = versi tidak diketahui
devices-not-connected-yet = Belum terhubung
devices-this-device = Perangkat ini
devices-last-seen = Terakhir terhubung
devices-queued = Dalam antrean

## What a card says when something is to be done about it

devices-lost-machine-note = Sudah lebih dari 2 menit sejak dimulai ulang, tetapi server kerja masih tidak dapat dijangkau. Periksa log server kerja.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Sudah lebih dari 2 menit sejak dimulai ulang, tetapi server Gasho masih tidak dapat dijangkau. Periksa log di mesin server Gasho.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Versi ini tidak dapat diperbarui dari Gasho. Perbarui sekali dengan perintah ini, dan selanjutnya Gasho dapat memperbaruinya.
devices-machine-install-to = Versi ini tidak dapat diperbarui ke { $version } dari Gasho. Perbarui sekali dengan perintah ini, dan selanjutnya Gasho dapat memperbaruinya.
devices-hub-install = Versi ini tidak dapat diperbarui dari Gasho. Jalankan perintah ini sekali, dan selanjutnya Gasho dapat memperbaruinya.
devices-cannot-update = Tidak dapat diperbarui dari Gasho.
devices-update-failed = Gagal memperbarui ke { $version } ({ $ago }). Tidak ada yang diubah.
devices-rolled-back = { $from } gagal dijalankan, jadi { $to } dikembalikan secara otomatis ({ $ago }).
devices-db-failed = Database (hub.db) tidak dapat ditulisi selama { $elapsed } (kegagalan terakhir: { $ago }). Tampilan tetap diperbarui dan tetap berfungsi, tetapi peristiwa, notifikasi, dan tindakan selama itu tidak dicatat. Di mesin server Gasho, periksa sisa ruang disk dan apakah hub.db dapat ditulisi.
devices-codex-old = Lebih lama dari { $version }, versi yang diuji dengan Gasho
devices-agy-missing = agy tidak ditemukan (letakkan di PATH, atau arahkan GASHO_AGY_BIN ke lokasinya)
devices-agy-needs-hub = Perbarui server Gasho ke { $version } atau yang lebih baru untuk menggunakannya

## The menu of a card

devices-menu-update = Perbarui ke { $version }
devices-menu-revert = Kembalikan ke { $version }
devices-unregister = Batalkan pendaftaran

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Perbarui gasho-daemon di “{ $name }” ke { $version }?
devices-revert-machine-title = Kembalikan gasho-daemon di “{ $name }” ke { $version }?
devices-update-hub-title = Perbarui server Gasho ke { $version }?
devices-revert-hub-title = Kembalikan server Gasho ke { $version }?
devices-update-all-title = Perbarui { $count } item?
devices-update-all-title-to = Perbarui { $count } item ke { $version }?
devices-update-run = Perbarui
devices-revert-run = Kembalikan
devices-update-starting = Memulai…
devices-changes-since = Lihat perubahan sejak { $version } di GitHub
devices-changes-tip = Lihat perubahan di GitHub
devices-machine-switches = Beralih ke { $version } yang sudah terinstal, lalu memulai ulang gasho-daemon.
devices-machine-installs = Menginstal { $version }, memeriksa apakah versi itu dapat dijalankan, lalu beralih ke versi itu dan memulai ulang gasho-daemon. Jika tidak berhasil, tidak ada yang diubah.
devices-machine-restart = Sesi tetap berjalan. Selama dimulai ulang (sekitar 10 detik), Gasho tidak menerima kabar apa pun dari server kerja ini.
devices-machine-goes-back = Jika versi baru tidak berjalan dengan baik (berhenti dalam { $length }), versi sebelumnya dikembalikan secara otomatis.
devices-inputs-wait = { $count } prompt sedang menunggu dikirim. Peralihan dilakukan setelah semuanya terkirim. Jika setelah 5 menit masih ada yang menunggu, pembaruan dibatalkan.
devices-inputs-wait-one = { $count } prompt sedang menunggu dikirim. Peralihan dilakukan setelah semuanya terkirim. Jika setelah 5 menit masih ada yang menunggu, pembaruan server kerja ini dibatalkan.
devices-requests-wait = { $count } permintaan izin sedang menunggu. Setelah dimulai ulang, Anda tidak dapat menjawabnya dari Gasho, jadi jawablah di terminal atau aplikasi resmi.
devices-hub-switches = Beralih ke { $version } yang sudah terinstal, lalu memulai ulang server Gasho.
devices-hub-installs = Menginstal { $version }, memeriksa apakah versi itu dapat dijalankan dan membuka database (salinannya), lalu beralih ke versi itu dan memulai ulang server Gasho. Jika tidak berhasil, tidak ada yang diubah.
devices-hub-drains = Sebelum dimulai ulang, server Gasho menunggu perintah yang sedang diproses selesai (mengirim ke sesi, memulai sesi, menambahkan plugin, dan sebagainya). Selama itu server tidak menerima perintah baru, dan pembaruan dibatalkan jika perintah belum selesai setelah 2 menit.
devices-hub-restart = Selama dimulai ulang (beberapa detik), Anda tidak dapat terhubung ke Gasho. Sesi tetap berjalan di server kerja.
devices-hub-goes-back = Jika versi baru tidak berjalan dengan baik (berhenti dalam 1 menit), versi sebelumnya dikembalikan secara otomatis.
devices-hub-reloads = Halaman yang terbuka dimuat ulang ke tampilan baru setelah terhubung lagi. Halaman dengan tulisan yang belum dikirim di kotak pesan bertanya dahulu sebelum dimuat ulang.
devices-update-all-note = Pembaruan dilakukan berurutan dari atas ke bawah. Sesi tidak berhenti. Jika Anda meninggalkan halaman ini, sisanya tidak diperbarui.

## Why an update did not go

devices-already-starting = Pembaruan sudah mulai berjalan
devices-start-unconfirmed = Gagal memastikan bahwa pembaruan sudah dimulai.
devices-start-failed = Gagal memulai pembaruan.
devices-start-failed-why = Gagal memulai pembaruan
devices-not-started = Gagal memulai pembaruan ke { $version }. { $why }
devices-gave-up = Pembaruan ke { $version } belum selesai setelah 10 menit, jadi sisanya dilanjutkan tanpa menunggunya.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Mengubah nama yang muncul di daftar perangkat dan bar samping. Nama yang sama muncul di semua perangkat.
devices-rename-note = Mengubah nama yang muncul di daftar perangkat. Nama yang sama muncul di semua perangkat.
devices-unregistering = Membatalkan pendaftaran…
devices-unregister-this-title = Batalkan pendaftaran perangkat ini?
devices-unregister-this-note = Ini perangkat yang sedang Anda gunakan (“{ $name }”). Jika pendaftarannya dibatalkan, Anda kembali ke halaman pendaftaran dan tidak dapat menggunakan Gasho di sini sampai mendaftar lagi.
devices-unregister-title = Batalkan pendaftaran { $device }?
devices-unregister-note = Tidak dapat digunakan lagi sampai didaftarkan ulang.
devices-named = { $kind } “{ $name }”
devices-kind-machine = server kerja
devices-kind-browser = browser

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Daftarkan perangkat
devices-tab-browser = Browser
devices-tab-machine = Server kerja
devices-code-new = Dapatkan kode
devices-code-issuing = Mendapatkan kode…
devices-code-failed = Gagal mendapatkan kode.
devices-code-left = Sisa { $time }
devices-code-expired = Kedaluwarsa
devices-code-again = Dapatkan kode baru
devices-register-browser = Buka Gasho di perangkat baru, lalu masukkan kode ini.
devices-register-machine = Jalankan perintah ini di mesin yang ingin Anda daftarkan.
devices-register-copy = Salin kode pendaftaran

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = Claude Code di { $count } percakapan sudah diakhiri. Anda dapat membukanya kembali di Gasho dari daftar percakapan sebelumnya, di sebelah kiri tab.
