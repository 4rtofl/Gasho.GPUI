# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orkestrasi

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Sesi ini menjadi orkestrator: sesi ini mengagihkan kerja kepada sesi ejen dan model lain, kemudian menggabungkan hasilnya.
orchestration-commander-model = Model orkestrator
orchestration-launch = Mulakan dengan orkestrasi…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } untuk { $agent }
orchestration-limit-of-account = { $limit } untuk { $agent } ({ $account })
orchestration-limit-of-model = Had { $model }
orchestration-reached = { $limit } telah dicapai.
orchestration-used = { $limit } sudah { $percent }% digunakan.
orchestration-near = { $limit } hampir dicapai.
orchestration-as-reached = { $limit } telah dicapai
orchestration-as-used = { $limit } sudah { $percent }% digunakan
orchestration-as-near = { $limit } hampir dicapai
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Had ini sudah ditetapkan semula.
orchestration-stays-once-usable = Anda boleh meneruskan perbualan ini setelah model boleh digunakan semula
orchestration-stays-after-reset = Anda boleh meneruskan perbualan ini selepas had ditetapkan semula
orchestration-stays = Anda boleh terus menggunakan perbualan ini seperti sekarang
orchestration-not-switched = “Jangan tukar”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Serah tugas orkestrator
orchestration-handoff-about = “Serahkan” menjadikan model yang anda pilih orkestrator baharu. Model itu mengambil alih kemajuan langkah dan kerja yang sedang berjalan, lalu meneruskannya. Perbualan ini dikekalkan.
orchestration-handoff-none = Tiada model yang boleh mengambil alih sekarang. Setiap model sama ada tidak tersedia atau hampir mencapai had penggunaan. Perbualan ini dikekalkan.
orchestration-handoff-best = Disyorkan
orchestration-handoff-keep = Jangan tukar
orchestration-handoff-go = Serahkan
orchestration-handoff-going = Menyerahkan…
orchestration-handoff-failed = Tidak berjaya. Cuba lagi.
orchestration-handoff-notice = Serah tugas “{ $session }”: { $says }
orchestration-rerouted = Ditukar daripada { $from } kepada { $to }
orchestration-trust = Kepercayaan folder
orchestration-trust-asks = Percayai folder ini dan mulakan “{ $name }”?
orchestration-trust-about = Jika anda mempercayainya, Claude Code boleh membaca dan menulis fail dalam folder ini serta menjalankan perintah. Tetapan dan hook dalam folder ini boleh berjalan tanpa bertanya kepada anda. Claude Code akan mengingati pilihan anda, dan anda tidak akan ditanya lagi.
orchestration-trust-changed = Amaran daripada Claude Code telah berubah, jadi folder ini belum dipercayai. Semak amaran yang baharu dan jawab sekali lagi.
orchestration-trust-refusing = “Jangan percaya”: tugas ini tidak dimulakan dan orkestrator dimaklumkan
orchestration-trust-refuse = Jangan percaya
orchestration-trust-go = Percaya dan mulakan
orchestration-trust-going = Memulakan…
orchestration-trust-notice = Kepercayaan folder untuk “{ $name }”: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } tidak dipasang
orchestration-logged-out = Belum log masuk ke { $agent }
orchestration-untold = Tidak dapat memeriksa status { $agent }
orchestration-no-account = Sambungan API ini tidak wujud

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count } peranan · { $changed }
orchestration-value-built-in = terbina dalam
orchestration-value-changed = diubah
orchestration-needs-update = Perlu dikemas kini
orchestration-old-hub = Tetapan ini memerlukan pelayan Gasho (gasho-hub) yang boleh menyimpannya. Kemas kini gasho-hub untuk mengubahnya di sini.
orchestration-old-daemon = Tiada pelayan kerja dengan gasho-daemon yang menyokong tetapan ini. Kemas kini gasho-daemon untuk mengubahnya di sini.
orchestration-not-saved-yet = Tetapan yang dipaparkan di sini belum disimpan. Peranti anda yang lain dan gasho-daemon masih menggunakan tetapan sebelumnya.
orchestration-not-kept = Tidak dapat menyimpannya: { $why }
orchestration-discard = Buang perubahan
orchestration-save-again = Simpan sekali lagi
orchestration-reset = Tetapkan semula kepada lalai
orchestration-reset-ask = Padamkan semua tetapan orkestrasi dan kembali kepada lalai terbina dalam? Peranan yang anda tambah dan kekuatan model yang anda ubah juga akan dipadamkan.
orchestration-reset-confirm = Kembali kepada lalai terbina dalam

## Its orchestrator

orchestration-commander = Orkestrator
orchestration-commander-about = Model yang dipilih terlebih dahulu apabila anda menghidupkan “Orkestrasi” pada skrin mula sesi
orchestration-commander-none = Tidak ditetapkan (pilih pada skrin mula sesi)
orchestration-own-model = Model lalai
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (sambungan API)
orchestration-api-of = Sambungan API untuk { $agent }

## Its roles

orchestration-roles = Model untuk setiap peranan
orchestration-roles-about = Peranan bagi kerja yang diagihkan oleh orkestrator. Calon pertama dari atas yang boleh digunakan akan memegang peranan itu. Sama pada setiap peranti.
orchestration-role = Peranan
orchestration-role-model = Model
orchestration-role-and-model = Peranan dan model
orchestration-role-own = Tersuai
orchestration-role-changed = Diubah
orchestration-role-no-model = Tiada model yang tersedia sekarang
orchestration-role-others = +{ $count } lagi
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon membaca senarai model { $agent } apabila pertama kali mengagihkan kerja kepadanya
orchestration-unread-short = Belum diketahui sama ada boleh digunakan
orchestration-role-reset = Tetapkan semula peranan ini
orchestration-role-delete = Padam peranan ini
orchestration-candidate-add = Tambah model…
orchestration-candidate-remove = Alih keluar daripada calon
orchestration-role-new = Tambah peranan
orchestration-role-new-name = Nama peranan (contoh: Terjemahan)
orchestration-role-new-model = Model…
orchestration-role-new-add = Tambah
orchestration-role-no-name = Masukkan nama peranan.
orchestration-role-there = “{ $name }” sudah wujud.
orchestration-role-pick-model = Pilih model untuk peranan ini.
orchestration-role-too-many = Jumlah peranan yang diubah dan ditambah tidak boleh melebihi { $max }.

## The Effort of a role

orchestration-effort-recommended = Disyorkan
orchestration-effort-recommended-of = Disyorkan ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Tetap
orchestration-effort-as-role = Sama seperti peranan
orchestration-effort-fixed-about = Kerja berjalan pada tahap ini, walau apa pun keputusan orkestrator. Jika model tiada tahap ini, tahap yang terdekat digunakan.
orchestration-effort-about = Orkestrator menentukannya mengikut kesukaran kerja.
orchestration-effort-usual-about = Biasanya { $usual }. Orkestrator mungkin mengubahnya supaya sesuai dengan kerja.
orchestration-effort-range-about = Biasanya { $usual }, dan { $hard } untuk kerja yang sukar. Orkestrator mungkin mengubahnya.

## What the models are good at

orchestration-models = Kekuatan model
orchestration-models-about = Orkestrator membacanya semasa memilih model untuk sesuatu kerja. Sama pada setiap peranti.
orchestration-models-others = Model lain ({ $count })
orchestration-models-none = Belum ada apa-apa yang ditulis
orchestration-tags = Kekuatan (asingkan dengan koma)
orchestration-tags-example = Contoh: pantas, penyelidikan
orchestration-tags-too-many = Anda boleh memasukkan hingga { $max } kekuatan sahaja.
orchestration-tag-too-long = Setiap kekuatan tidak boleh melebihi { $max } aksara.
orchestration-note = Nota
orchestration-note-example = Contoh: Mahir menyemak kod Rust
orchestration-model-reset = Kembali kepada asal
orchestration-model-clear = Kosongkan

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Apabila had penggunaan hampir dicapai
orchestration-limits-about = Bahagian had yang boleh digunakan sebelum bertukar kepada model lain, supaya kerja tidak terhenti. Kerja yang diagihkan ditukar secara automatik, manakala bagi orkestrator, anda ditanya dahulu. Sama pada setiap peranti.
orchestration-limits-worker = Kerja yang diagihkan
orchestration-limits-worker-about = Apabila penggunaan mencapai bahagian ini, kerja beralih secara automatik kepada calon seterusnya bagi peranan itu
orchestration-limits-commander-about = Apabila penggunaan mencapai bahagian ini, anda ditanya dalam perbualan sama ada mahu menyerahkannya kepada model lain
orchestration-limits-default = { $share }% (lalai)
