# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Peranti
devices-machines = Pelayan kerja
devices-browsers = Penyemak imbas
devices-add-machine = Daftarkan pelayan kerja
devices-add-browser = Daftarkan penyemak imbas
devices-shown-once-connected = Dipaparkan setelah disambungkan ke pelayan Gasho.
devices-no-machines = Belum ada pelayan kerja
devices-no-senju = Belum ada Senju

## The sentence at the top, and what it offers

devices-see-changes = Lihat perubahan
devices-update-all = Kemas kini semua ({ $count })
devices-updating-all = Mengemas kini ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Mengemas kini kepada { $version }
devices-lost-machine = Tidak dapat menghubungi { $name }
devices-lost-machine-latin = Tidak dapat menghubungi { $name }
devices-lost-machine-since = Dimulakan semula lebih 2 minit lalu
devices-lost-hub = Tidak dapat menghubungi pelayan Gasho
devices-lost-hub-since = Dimulakan semula lebih 2 minit lalu
devices-offline = Tidak disambungkan ke pelayan Gasho
devices-offline-note = Status semasa akan dipaparkan setelah disambungkan semula
devices-some-not-updated = Ada yang tidak dapat dikemas kini
devices-some-not-updated-to = Ada yang tidak dapat dikemas kini kepada { $version }
devices-still-previous = { $count } masih menggunakan versi sebelumnya
devices-not-logged-in = Belum log masuk ke { $agent }
devices-not-logged-in-note = { $agent } tidak boleh digunakan pada { $machine }
devices-db-failing = Pelayan Gasho tidak dapat menulis ke pangkalan datanya
devices-db-failing-note = Sementara itu, peristiwa, pemberitahuan dan tindakan tidak direkodkan
devices-checking = Menyemak versi terkini
devices-update-out = { $version } sudah tersedia
devices-can-update = Sedia dikemas kini: { $names }
devices-update-by-command = Kemas kini dengan perintah pada mesin itu sendiri: { $names }
devices-machine-count = { $count } pelayan kerja
devices-updated-to = Dikemas kini kepada { $version }
devices-does-not-check = Pelayan Gasho ini tidak menyemak versi terkini
devices-check-failed = Tidak dapat menyemak versi terkini
devices-latest-unknown = Versi terkini belum diketahui
devices-all-latest = Semuanya terkini
devices-checked = Disemak { $ago }
devices-check-now = Semak sekarang

## The steps of an update

devices-step-install = Memasang versi baharu
devices-step-check = Menyemak sama ada versi itu boleh dimulakan
devices-step-wait = Menunggu gesaan dalam baris gilir dihantar
devices-step-restart = Bertukar versi dan memulakan semula
devices-step-trial = Mencuba versi baharu
devices-step-unknown = Sedang berjalan
devices-hub-step-check = Menyemak sama ada versi itu boleh dimulakan dan membuka pangkalan data
devices-hub-step-drain = Menunggu perintah yang sedang berjalan selesai
devices-hub-step-restart = Bertukar versi dan memulakan semula
devices-hub-step-trial = Mencuba versi baharu (kira-kira 1 minit; jika tidak dapat dimulakan, versi sebelumnya dikembalikan secara automatik)
devices-trial = Mencuba versi baharu (jika tidak dapat dimulakan, versi sebelumnya dikembalikan secara automatik)
devices-trial-for = Mencuba versi baharu (kira-kira { $length }; jika tidak dapat dimulakan, versi sebelumnya dikembalikan secara automatik)
devices-minutes = { $count } minit
devices-seconds = { $count } saat

## The cards

devices-hub-version-unknown = gasho-hub · versi tidak diketahui
devices-version-unknown = versi tidak diketahui
devices-not-connected-yet = Belum disambungkan
devices-this-device = Peranti ini
devices-last-seen = Terakhir disambungkan
devices-queued = Dalam baris gilir

## What a card says when something is to be done about it

devices-lost-machine-note = Dimulakan semula lebih 2 minit lalu tetapi masih tidak dapat dihubungi. Semak log pelayan kerja.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Dimulakan semula lebih 2 minit lalu tetapi masih tidak dapat dihubungi. Semak log pada mesin pelayan Gasho.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Versi ini tidak boleh dikemas kini daripada Gasho. Kemas kini sekali dengan perintah ini, dan Gasho boleh mengemas kininya selepas itu.
devices-machine-install-to = Versi ini tidak boleh dikemas kini kepada { $version } daripada Gasho. Kemas kini sekali dengan perintah ini, dan Gasho boleh mengemas kininya selepas itu.
devices-hub-install = Versi ini tidak boleh dikemas kini daripada Gasho. Jalankan perintah ini sekali, dan Gasho boleh mengemas kininya selepas itu.
devices-cannot-update = Tidak boleh dikemas kini daripada Gasho.
devices-update-failed = Tidak dapat mengemas kini kepada { $version } ({ $ago }). Tiada apa-apa yang diubah.
devices-rolled-back = { $from } tidak dapat dimulakan, jadi { $to } dikembalikan secara automatik ({ $ago }).
devices-db-failed = Pangkalan data (hub.db) tidak dapat ditulis selama { $elapsed } (kegagalan terakhir: { $ago }). Skrin masih dikemas kini dan boleh digunakan, tetapi peristiwa, pemberitahuan dan tindakan tidak direkodkan sementara itu. Pada mesin pelayan Gasho, semak ruang cakera kosong dan sama ada hub.db boleh ditulis.
devices-codex-old = Lebih lama daripada { $version }, versi yang diuji dengan Gasho
devices-agy-missing = agy tidak ditemui (letakkannya dalam PATH, atau tetapkan GASHO_AGY_BIN kepada lokasinya)
devices-agy-needs-hub = Kemas kini pelayan Gasho kepada { $version } atau lebih baharu untuk menggunakannya

## The menu of a card

devices-menu-update = Kemas kini kepada { $version }
devices-menu-revert = Kembalikan kepada { $version }
devices-unregister = Nyahdaftar

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Kemas kini gasho-daemon pada “{ $name }” kepada { $version }?
devices-revert-machine-title = Kembalikan gasho-daemon pada “{ $name }” kepada { $version }?
devices-update-hub-title = Kemas kini pelayan Gasho kepada { $version }?
devices-revert-hub-title = Kembalikan pelayan Gasho kepada { $version }?
devices-update-all-title = Kemas kini { $count } item?
devices-update-all-title-to = Kemas kini { $count } item kepada { $version }?
devices-update-run = Kemas kini
devices-revert-run = Kembalikan
devices-update-starting = Memulakan…
devices-changes-since = Lihat perubahan sejak { $version } di GitHub
devices-changes-tip = Lihat perubahan di GitHub
devices-machine-switches = Bertukar kepada { $version } yang sudah dipasang, kemudian memulakan semula gasho-daemon.
devices-machine-installs = Memasang { $version }, menyemak sama ada versi itu boleh dimulakan, kemudian bertukar kepadanya dan memulakan semula gasho-daemon. Jika tidak berjaya, tiada apa-apa yang diubah.
devices-machine-restart = Sesi terus berjalan. Semasa dimulakan semula (kira-kira 10 saat), Gasho tidak menerima apa-apa daripada pelayan kerja ini.
devices-machine-goes-back = Jika versi baharu tidak dapat dimulakan dengan betul (berhenti dalam masa { $length }), versi sebelumnya dikembalikan secara automatik.
devices-inputs-wait = { $count } gesaan menunggu untuk dihantar. Pertukaran versi dibuat setelah semuanya dihantar. Jika masih ada yang menunggu selepas 5 minit, kemas kini dibatalkan.
devices-inputs-wait-one = { $count } gesaan menunggu untuk dihantar. Pertukaran versi dibuat setelah semuanya dihantar. Jika masih ada yang menunggu selepas 5 minit, kemas kini pelayan kerja ini dibatalkan.
devices-requests-wait = { $count } permintaan kebenaran sedang menunggu. Selepas dimulakan semula, anda tidak boleh menjawabnya daripada Gasho, jadi jawab dalam terminal atau aplikasi rasmi.
devices-hub-switches = Bertukar kepada { $version } yang sudah dipasang, kemudian memulakan semula pelayan Gasho.
devices-hub-installs = Memasang { $version }, menyemak sama ada versi itu boleh dimulakan dan membuka pangkalan data (salinannya), kemudian bertukar kepadanya dan memulakan semula pelayan Gasho. Jika tidak berjaya, tiada apa-apa yang diubah.
devices-hub-drains = Sebelum dimulakan semula, pelayan menunggu perintah yang sedang berjalan selesai (menghantar kepada sesi, memulakan sesi, menambah pemalam dan sebagainya). Sementara itu, perintah baharu tidak diterima, dan kemas kini dibatalkan jika perintah itu belum selesai selepas 2 minit.
devices-hub-restart = Semasa dimulakan semula (beberapa saat), anda tidak boleh menyambung ke Gasho. Sesi terus berjalan pada pelayan kerja.
devices-hub-goes-back = Jika versi baharu tidak dapat dimulakan dengan betul (berhenti dalam masa 1 minit), versi sebelumnya dikembalikan secara automatik.
devices-hub-reloads = Halaman yang terbuka akan dimuat semula dengan skrin baharu setelah disambungkan semula. Halaman yang mempunyai draf belum dihantar dalam kotak mesej akan bertanya sebelum dimuat semula.
devices-update-all-note = Kemas kini dibuat dari atas ke bawah. Sesi terus berjalan. Jika anda meninggalkan skrin ini, yang selebihnya tidak akan dikemas kini.

## Why an update did not go

devices-already-starting = Kemas kini sedang dimulakan
devices-start-unconfirmed = Tidak dapat mengesahkan bahawa kemas kini telah dimulakan.
devices-start-failed = Tidak dapat memulakan kemas kini.
devices-start-failed-why = Tidak dapat memulakan kemas kini
devices-not-started = Tidak dapat memulakan kemas kini kepada { $version }. { $why }
devices-gave-up = Kemas kini kepada { $version } belum selesai selepas 10 minit, jadi yang lain diteruskan tanpa menunggunya.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Menukar nama yang dipaparkan dalam senarai peranti dan bar sisi. Setiap peranti memaparkan nama yang sama.
devices-rename-note = Menukar nama yang dipaparkan dalam senarai peranti. Setiap peranti memaparkan nama yang sama.
devices-unregistering = Menyahdaftar…
devices-unregister-this-title = Nyahdaftar peranti ini?
devices-unregister-this-note = Ini peranti yang sedang anda gunakan (“{ $name }”). Selepas dinyahdaftar, anda akan dibawa kembali ke skrin pendaftaran, dan Gasho tidak boleh digunakan di sini sehingga anda mendaftar semula.
devices-unregister-title = Nyahdaftar { $device }?
devices-unregister-note = Selepas dinyahdaftar, ia tidak boleh digunakan sehingga didaftarkan semula.
devices-named = { $kind } “{ $name }”
devices-kind-machine = pelayan kerja
devices-kind-browser = penyemak imbas

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Daftarkan peranti
devices-tab-browser = Penyemak imbas
devices-tab-machine = Pelayan kerja
devices-code-new = Dapatkan kod
devices-code-issuing = Mendapatkan kod…
devices-code-failed = Tidak dapat mendapatkan kod.
devices-code-left = { $time } lagi
devices-code-expired = Tamat tempoh
devices-code-again = Dapatkan kod baharu
devices-register-browser = Buka Gasho pada peranti baharu, kemudian masukkan kod ini.
devices-register-machine = Jalankan perintah ini pada mesin yang ingin anda daftarkan.
devices-register-copy = Salin kod pendaftaran

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = Claude Code dalam { $count } perbualan telah ditamatkan. Anda boleh membukanya semula dalam Gasho daripada perbualan lalu, di sebelah kiri tab.
