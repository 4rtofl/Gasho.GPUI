# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orkestrasi

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Sesi ini menjadi orkestrator: mendelegasikan pekerjaan ke sesi agen dan model lain, lalu menggabungkan hasilnya.
orchestration-commander-model = Model orkestrator
orchestration-launch = Mulai dengan orkestrasi…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } di { $agent }
orchestration-limit-of-account = { $limit } di { $agent } ({ $account })
orchestration-limit-of-model = Batas { $model }
orchestration-reached = { $limit } tercapai.
orchestration-used = { $limit } terpakai { $percent }%.
orchestration-near = { $limit } hampir tercapai.
orchestration-as-reached = { $limit } tercapai
orchestration-as-used = { $limit } terpakai { $percent }%
orchestration-as-near = { $limit } hampir tercapai
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Batas sudah direset.
orchestration-stays-once-usable = Anda dapat melanjutkan di percakapan ini setelah model tersedia lagi
orchestration-stays-after-reset = Anda dapat melanjutkan di percakapan ini setelah batas direset
orchestration-stays = Anda tetap dapat melanjutkan di percakapan ini
orchestration-not-switched = “Jangan ganti”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Pengalihan orkestrator
orchestration-handoff-about = “Alihkan” menjadikan model yang Anda pilih sebagai orkestrator baru. Model itu mengambil alih progres langkah dan pekerjaan yang sedang berjalan, lalu melanjutkannya. Percakapan ini tetap ada.
orchestration-handoff-none = Saat ini tidak ada model yang dapat mengambil alih: semuanya tidak tersedia atau sisa penggunaannya tinggal sedikit. Percakapan ini tetap ada.
orchestration-handoff-best = Disarankan
orchestration-handoff-keep = Jangan ganti
orchestration-handoff-go = Alihkan
orchestration-handoff-going = Mengalihkan…
orchestration-handoff-failed = Terjadi masalah. Coba lagi.
orchestration-handoff-notice = Pengalihan “{ $session }”: { $says }
orchestration-rerouted = Diganti dari { $from } ke { $to }
orchestration-trust = Kepercayaan folder
orchestration-trust-asks = Percayai folder ini dan mulai “{ $name }”?
orchestration-trust-about = Jika Anda memercayainya, Claude Code dapat membaca dan menulis file di folder ini serta menjalankan perintah. Pengaturan dan hooks di dalam folder dapat berjalan tanpa bertanya kepada Anda. Claude Code mengingat pilihan Anda, jadi Anda tidak akan ditanya lagi.
orchestration-trust-changed = Peringatan dari Claude Code berubah, jadi folder ini belum dipercayai. Periksa peringatan yang baru, lalu jawab lagi.
orchestration-trust-refusing = “Jangan percayai”: tugas ini tidak dimulai dan orkestrator diberi tahu
orchestration-trust-refuse = Jangan percayai
orchestration-trust-go = Percayai dan mulai
orchestration-trust-going = Memulai…
orchestration-trust-notice = Kepercayaan folder untuk “{ $name }”: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } belum terinstal
orchestration-logged-out = Belum login ke { $agent }
orchestration-untold = Gagal memeriksa status { $agent }
orchestration-no-account = Koneksi API ini tidak ada

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count } peran · { $changed }
orchestration-value-built-in = bawaan
orchestration-value-changed = diubah
orchestration-needs-update = Perlu diperbarui
orchestration-old-hub = Diperlukan server Gasho (gasho-hub) yang dapat menyimpan pengaturan ini. Perbarui gasho-hub untuk mengubahnya di sini.
orchestration-old-daemon = Tidak ada server kerja dengan gasho-daemon yang mendukung pengaturan ini. Perbarui gasho-daemon untuk mengubahnya di sini.
orchestration-not-saved-yet = Yang ditampilkan di sini belum disimpan. Perangkat Anda yang lain dan gasho-daemon masih menggunakan pengaturan sebelumnya.
orchestration-not-kept = Gagal menyimpan: { $why }
orchestration-discard = Buang perubahan
orchestration-save-again = Simpan lagi
orchestration-reset = Kembalikan ke default
orchestration-reset-ask = Hapus semua pengaturan orkestrasi dan kembalikan ke default bawaan? Peran yang Anda tambahkan dan keunggulan yang Anda edit juga akan dihapus.
orchestration-reset-confirm = Kembalikan ke default bawaan

## Its orchestrator

orchestration-commander = Orkestrator
orchestration-commander-about = Model yang langsung terpilih saat Anda mengaktifkan “Orkestrasi” ketika memulai sesi
orchestration-commander-none = Tidak ditentukan (pilih saat memulai sesi)
orchestration-own-model = Model default
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (koneksi API)
orchestration-api-of = Koneksi API untuk { $agent }

## Its roles

orchestration-roles = Model untuk setiap peran
orchestration-roles-about = Peran dalam pekerjaan yang didelegasikan orkestrator. Dari atas ke bawah, kandidat pertama yang dapat digunakan mengambil peran itu. Sama di semua perangkat.
orchestration-role = Peran
orchestration-role-model = Model
orchestration-role-and-model = Peran dan model
orchestration-role-own = Buatan sendiri
orchestration-role-changed = Diubah
orchestration-role-no-model = Saat ini tidak ada model yang tersedia
orchestration-role-others = +{ $count } lainnya
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon membaca daftar model { $agent } saat pertama kali mendelegasikan pekerjaan kepadanya
orchestration-unread-short = Belum diketahui apakah dapat digunakan
orchestration-role-reset = Kembalikan peran ini ke bawaan
orchestration-role-delete = Hapus peran ini
orchestration-candidate-add = Tambah model…
orchestration-candidate-remove = Keluarkan dari kandidat
orchestration-role-new = Tambah peran
orchestration-role-new-name = Nama peran (contoh: Penerjemahan)
orchestration-role-new-model = Model…
orchestration-role-new-add = Tambah
orchestration-role-no-name = Masukkan nama peran.
orchestration-role-there = “{ $name }” sudah ada.
orchestration-role-pick-model = Pilih model untuk peran ini.
orchestration-role-too-many = Peran yang diubah dan ditambahkan maksimal { $max } secara keseluruhan.

## The Effort of a role

orchestration-effort-recommended = Disarankan
orchestration-effort-recommended-of = Disarankan ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Tetap
orchestration-effort-as-role = Sama dengan peran
orchestration-effort-fixed-about = Berjalan di tingkat ini apa pun keputusan orkestrator, atau di tingkat terdekat jika model tidak memilikinya.
orchestration-effort-about = Orkestrator menentukannya sesuai tingkat kesulitan pekerjaan.
orchestration-effort-usual-about = Biasanya { $usual }. Orkestrator dapat mengubahnya sesuai pekerjaan.
orchestration-effort-range-about = Biasanya { $usual }, dan { $hard } untuk pekerjaan sulit. Orkestrator dapat mengubahnya.

## What the models are good at

orchestration-models = Keunggulan model
orchestration-models-about = Orkestrator membacanya saat memilih model untuk pekerjaan. Sama di semua perangkat.
orchestration-models-others = Model lain ({ $count })
orchestration-models-none = Belum ada yang ditulis
orchestration-tags = Keunggulan (pisahkan dengan koma)
orchestration-tags-example = Contoh: cepat, riset
orchestration-tags-too-many = Anda dapat memasukkan maksimal { $max } keunggulan.
orchestration-tag-too-long = Setiap keunggulan maksimal { $max } karakter.
orchestration-note = Catatan
orchestration-note-example = Contoh: mahir meninjau Rust
orchestration-model-reset = Kembalikan ke bawaan
orchestration-model-clear = Hapus

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Saat sisa penggunaan tinggal sedikit
orchestration-limits-about = Seberapa banyak batas boleh terpakai sebelum pekerjaan berpindah ke model lain, agar tidak terhenti. Pekerjaan yang didelegasikan berpindah model secara otomatis; untuk orkestrator, Anda ditanya dahulu. Sama di semua perangkat.
orchestration-limits-worker = Pekerjaan yang didelegasikan
orchestration-limits-worker-about = Saat persentase ini tercapai, pekerjaan otomatis berpindah ke kandidat berikutnya untuk peran itu
orchestration-limits-commander-about = Saat persentase ini tercapai, Anda ditanya di percakapan apakah akan mengalihkan pekerjaan ke model lain
orchestration-limits-default = { $share }% (default)
