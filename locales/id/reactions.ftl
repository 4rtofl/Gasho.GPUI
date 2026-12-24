# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Otomatisasi
reactions-automations-list = Semua otomatisasi
reactions-automations-none = Belum ada otomatisasi. Untuk membuatnya, minta di sebuah sesi, misalnya “Jika PR di-review, jalankan /auto-review-triage.”
reactions-with-chrome = Dengan Chrome
reactions-with-chrome-tip = Sesi yang dimulainya dilengkapi Claude in Chrome
reactions-draft = Draf (apa yang dilakukan dan kapan belum ditentukan)
reactions-conditions = Syarat: { $conditions }
reactions-folder-undecided = Belum ditentukan
reactions-prompt = Prompt
reactions-working-server = Server kerja
reactions-last-run = Terakhir
reactions-never-ran = Belum pernah

## The list of the Reactions

reactions-new = Reaction baru
reactions-group-draft = Draf
reactions-group-enabled = Aktif
reactions-group-paused = Dijeda
reactions-enabled = Aktif
reactions-paused = Dijeda
reactions-none-yet = Belum ada Reaction
reactions-none-yet-how = Pilih emoji dan nama untuk membuatnya, lalu tentukan di percakapannya apa yang dilakukan dan kapan.
reactions-older-daemon = gasho-daemon di { $names } sudah usang, jadi otomatisasi di sana tidak ditampilkan di sini. Perbarui untuk melihatnya sebagai Reactions.

## A Reaction and its conversation

reactions-not-found = Reaction ini tidak ditemukan. Reaction sudah dihapus, atau server kerjanya sedang offline.
reactions-chat-preparing = Menyiapkan percakapan…
reactions-chat-failed = Gagal menyiapkan percakapan.
reactions-offline = { $server } sedang offline. Setelah terhubung lagi, Anda dapat melanjutkan percakapan ini.
reactions-intro-draft = Tentukan di percakapan ini apa yang dilakukan dan kapan. Misalnya, tulis “Jika ada review yang meminta perubahan pada PR di 4rtofl/Gasho.Epic, jalankan /auto-review-triage di worktree-nya.”
reactions-intro = Di percakapan ini, Anda dapat mengubah peristiwa, syarat, dan prompt-nya, atau menjedanya. Hasilnya diposting di sini setiap kali Reaction berjalan.
reactions-pause = Jeda
reactions-resume = Lanjutkan
reactions-resume-undecided = Dapat diaktifkan setelah apa yang dilakukan dan kapan ditentukan
reactions-run-now = Jalankan sekarang
reactions-run-undecided = Dapat dijalankan setelah apa yang dilakukan dan kapan ditentukan
reactions-run-needs-pr = Reaction ini berjalan di worktree branch PR, jadi tidak dapat dijalankan sekarang tanpa PR
reactions-run-needs-session = Reaction ini berjalan di folder sesi yang berhenti, jadi tidak dapat dijalankan sekarang tanpa sesi yang berhenti
reactions-edit = Ubah nama dan emoji
reactions-delete-note = Percakapannya juga dihapus.

## Its dialog

reactions-new-note = Pilih emoji dan nama yang muncul di bar samping dan daftar. Setelah dibuat, tentukan di percakapannya apa yang dilakukan dan kapan.
reactions-edit-note = Ubah emoji dan nama yang muncul di bar samping dan daftar.
reactions-emoji = Emoji ikon
reactions-no-emoji = Tanpa emoji (inisial nama)
reactions-create = Buat
reactions-creating = Membuat…
reactions-name-empty = Masukkan nama.
reactions-name-long = Nama maksimal { $max } karakter.
reactions-name-taken = Server kerja ini sudah memiliki Reaction dengan nama itu.
reactions-not-created = Gagal membuat.
reactions-not-run = Gagal menjalankan.

## What starts it (src/automation.rs)

reactions-when-review = Saat PR di { $repo } di-review
reactions-when-checks = Saat CI selesai pada PR di { $repo }
reactions-when-comment-issue = Saat issue di { $repo } dikomentari
reactions-when-comment-pr = Saat PR di { $repo } dikomentari
reactions-when-comment = Saat issue atau PR di { $repo } dikomentari
reactions-when-review-request = Saat review diminta pada PR di { $repo }
reactions-when-days = Setiap { $days } pukul { $time }
reactions-when-every-day = Setiap hari pukul { $time }
reactions-when-stopped-question = Saat sesi berhenti untuk bertanya
reactions-when-stopped-ended = Saat sesi menyelesaikan gilirannya
reactions-when-stopped-either = Saat sesi berhenti untuk bertanya atau menyelesaikan gilirannya
reactions-when-stopped = Saat sesi berhenti
reactions-when-unknown = Pemicu yang tidak dapat dibaca versi Gasho ini
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = Worktree branch PR
reactions-folder-of-stopped = Folder sesi yang berhenti

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = di-review oleh { $author }
reactions-if-approved = disetujui
reactions-if-changes-requested = perubahan diminta
reactions-if-commented = dikomentari
reactions-if-verdict = hasil review { $state }
reactions-if-body = teks berisi “{ $body }”
reactions-if-success = CI berhasil
reactions-if-failure = CI gagal
reactions-if-result = hasilnya { $state }
reactions-if-comment-by = komentar oleh { $author }
reactions-requested-of = diminta dari { $reviewer }
reactions-requested-of-me = diminta dari Anda
reactions-pr-of = PR oleh { $author }
reactions-if-session-in = sesi di { $folder }
reactions-if-question = pertanyaan berisi “{ $body }”
reactions-if-last-reply = balasan terakhir berisi “{ $body }”
reactions-if-question-or-reply = pertanyaan atau balasan terakhir berisi “{ $body }”

## The event that ran it

reactions-event-review = Review
reactions-event-checks = CI selesai
reactions-event-comment = Komentar
reactions-event-review-request = Permintaan review
reactions-event-question = Pertanyaan dari sesi
reactions-event-turn-ended = Giliran selesai
reactions-event-stopped = Sesi berhenti
reactions-event-schedule = Jadwal: { $time }
reactions-event-manual = Dijalankan manual
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = disetujui
reactions-verdict-changes-requested = perubahan diminta
reactions-verdict-commented = dikomentari
reactions-result-success = berhasil
reactions-result-failure = gagal

## What came of a run

reactions-skipped-no-worktree = Dilewati karena tidak ada worktree
reactions-skipped-daily-limit = Dilewati karena batas harian tercapai
reactions-not-started = Gagal memulai
reactions-running = Berjalan
reactions-no-reply = Tidak ada teks balasan
reactions-open-session = Buka sesi
reactions-session-ended = Sesi berakhir

## The records of the runs

reactions-history = Riwayat
reactions-history-note = Hal yang dilakukan Reactions setiap kali berjalan
reactions-filter-automations = Filter otomatisasi (nama, peristiwa)
reactions-filter = Filter Reactions (nama, peristiwa)
reactions-runs = { $count } kali berjalan
reactions-no-runs = Belum pernah berjalan.
reactions-runs-shown = Menampilkan { $shown } dari { $total }
reactions-runs-more = Tampilkan { $count } lagi
reactions-column-time = Waktu
reactions-column-automation = Otomatisasi
reactions-column-event = Peristiwa
reactions-column-result = Hasil
reactions-sort-none = Urutkan: Urutan default
reactions-sort-time = Urutkan: Waktu
reactions-sort-automation = Urutkan: Otomatisasi
reactions-sort-reaction = Urutkan: Reaction
reactions-name-deleted = { $name } (dihapus)
reactions-history-not-loaded = Gagal memuat riwayat.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Peristiwa:{ " " }
reactions-post-skipped = Dilewati
reactions-post-done = Selesai
reactions-post-working = Bekerja…
reactions-post-no-reply = Tidak ada teks balasan.
