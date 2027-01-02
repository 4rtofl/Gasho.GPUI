# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App dapat diperbarui
machines-can-update-both = Gasho App dan { $count } mesin dapat diperbarui
machines-can-update = { $count } mesin dapat diperbarui
machines-update-all = Perbarui semua
machines-checking = Memeriksa versi terbaru
machines-all-latest = Semua sudah versi terbaru
machines-updating = Memperbarui
machines-restarting = Memulai ulang
machines-coming = Menginstal Daemon

## The page of a machine

machines-not-reached = Jika daya dan jaringan tidak bermasalah, mulai ulang Daemon.
machines-restart = Mulai ulang Daemon
machines-software = Perangkat lunak
machines-screen = Kontrol layar
machines-connection = Koneksi dan versi
machines-edit = Edit
machines-unregister-title = Batalkan pendaftaran “{ $name }”?

## The devices that are no machine

machines-devices = Perangkat lain
machines-device-add = Tambah perangkat
machines-devices-none = Tidak ada perangkat yang terdaftar.
machines-device-add-title = Tambah perangkat
machines-device-add-note = Buka Gasho di perangkat baru, lalu masukkan alamat server relai dan kode ini.
machines-device-address = Alamat
machines-device-code = Kode pendaftaran

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Perbarui ke { $version }?
machines-update-one = Perbarui { $name } ke { $version }?
machines-update-one-close = Perbarui { $name } ke { $version }?
machines-update-lock = Gasho tidak dapat digunakan sampai selesai (1–2 menit).
machines-update-goes-on = Sesi tetap berjalan.
machines-update-app-last = Gasho App dibuka kembali paling akhir.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = mesin perbarui pembaruan Gasho App Daemon Senju agen masuk login kode pendaftaran
machines-shown-once-connected = Ditampilkan setelah terhubung ke server relai.
machines-none = Belum ada mesin
machines-count = { $count } mesin
machines-lost-relay = Tidak dapat menjangkau server relai
machines-offline = Tidak terhubung ke server relai
machines-db-failing = Server relai tidak dapat menulis ke databasenya
machines-does-not-check = Server relai ini tidak memeriksa versi terbaru
machines-lost-note = Sudah lebih dari 2 menit sejak dimulai ulang, tetapi mesin masih tidak dapat dijangkau. Periksa log mesin.
machines-lost-relay-note = Sudah lebih dari 2 menit sejak dimulai ulang, tetapi server relai masih tidak dapat dijangkau. Periksa log di mesin server relai.
machines-db-failed = Database (hub.db) tidak dapat ditulisi selama { $elapsed } (kegagalan terakhir: { $ago }). Tampilan tetap diperbarui dan tetap berfungsi, tetapi peristiwa, notifikasi, dan tindakan selama itu tidak dicatat. Di mesin server relai, periksa sisa ruang disk dan apakah hub.db dapat ditulisi.
machines-agy-needs-relay = Perbarui server relai ke { $version } atau yang lebih baru untuk menggunakannya
machines-update-relay-title = Perbarui server relai ke { $version }?
machines-revert-relay-title = Kembalikan server relai ke { $version }?
machines-restart-note = Sesi tetap berjalan. Selama dimulai ulang (sekitar 10 detik), Gasho tidak menerima kabar apa pun dari mesin ini.

machines-gassho-on = Mode Gassho aktif
machines-gassho-turn-off = Nonaktifkan
machines-gassho-switched-on = Mode Gassho aktif. 🙏 menjadi satu-satunya emoji dalam balasan.
machines-gassho-switched-off = Mode Gassho nonaktif.
machines-gassho-not-saved = Gagal menyimpan pengaturan mode Gassho. { $error }
