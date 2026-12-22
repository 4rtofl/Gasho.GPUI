# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Default ({ $model })
composer-model-default-note = Model default Claude Code (disarankan)
composer-model-default-note-checked = Model default Claude Code (disarankan, diperiksa { $ago })
composer-model-opus-note = Untuk pekerjaan rumit dan tugas sehari-hari
composer-model-fable-note = Untuk masalah yang paling sulit
composer-model-sonnet-note = Efisien untuk tugas sederhana
composer-model-haiku-note = Jawaban tercepat untuk pertanyaan singkat
composer-model-now = Model saat ini
composer-model-now-note = Model yang sedang digunakan sesi ini
composer-model-api-note = Model koneksi API (tidak dapat diganti)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Model lain
composer-now = Saat ini
composer-tool-on-now = Sedang aktif
composer-switches-on-send = Berganti saat Anda mengirim
composer-switches-on-send-to = Berganti ke { $names } saat Anda mengirim
composer-effort-low = Mengutamakan kecepatan
composer-effort-medium = Standar
composer-effort-high = Berpikir dengan saksama
composer-effort-xhigh = Berpikir lebih saksama lagi
composer-effort-max = Berpikir sesaksama mungkin
composer-effort-and-ultracode = Effort dan Ultracode
composer-tools-heading = Alat
composer-tools-both = Ultracode dan Fast
composer-ultracode-note = Menggunakan beberapa agen untuk setiap tugas (hanya sesi ini)
composer-fast-note = Mempercepat output (hanya sesi ini, memakai kredit penggunaan)

## The message box

composer-placeholder = Tulis prompt untuk agen…
composer-chat-placeholder = Tulis pesan…
composer-read-only = Tidak dapat menulis ke sesi ini dari Gasho
composer-shell = Shell
composer-send = Kirim
composer-send-run = Jalankan
composer-send-schedule = Jadwalkan
composer-send-stop = Hentikan (Esc)
composer-session-starting = Menunggu sesi dimulai…
composer-session-ended = Sesi ini sudah berakhir

## The line under the message box

composer-hint-send = { $keys } untuk mengirim
composer-hint-run = { $keys } untuk menjalankan perintah shell
composer-hint-break = { $keys } untuk baris baru
composer-hint-not-started-here = Sesi ini tidak dimulai dari Gasho, jadi Anda tidak dapat mengirim ke sini
composer-not-sent = Gagal mengirim. Tulisan Anda dikembalikan ke kotak pesan.
composer-too-long = Pesan Anda terlalu panjang
composer-waiting-to-send = { $count } pesan menunggu. Pesan akan dikirim berurutan setelah pekerjaan selesai.
composer-question-not-arrived = Pertanyaan ini belum sampai ke Gasho, jadi jawablah di terminal atau aplikasi resmi. (Ini terjadi jika gasho-daemon dimulai ulang atau waktu pertanyaan habis sebelum Anda menjawab, atau jika sesi dimulai sebelum pembaruan.)
composer-waiting-elsewhere = Menunggu Anda. Jawab di terminal atau aplikasi resmi.
composer-unsent-put-back = Kembalikan ke kotak pesan
composer-unsent-put-back-of = Kembalikan ke kotak pesan (tersisa { $count })
composer-unsent-dismiss = Tutup

## Attachments (src/attachment.rs)

composer-attach = Lampirkan file
composer-plus-tip = Lampirkan file dan lainnya
composer-drop = Lepaskan untuk melampirkan
composer-attach-not-to-shell = Tidak dapat melampirkan file ke perintah shell
composer-attach-shell = Tidak dapat melampirkan file ke perintah shell.
composer-attach-shell-remove = Tidak dapat melampirkan file ke perintah shell. Keluarkan lampirannya.
composer-attach-too-many = Anda dapat melampirkan maksimal { $count } file
composer-attach-too-large = { $name } melebihi { $size } MB
composer-attach-too-large-together = Total lampiran maksimal { $size } MB
composer-attach-too-large-to-send = Total lampiran maksimal { $size } MB.
composer-attach-unreadable = Gagal membaca { $name }: { $error }
composer-attach-folder = Tidak dapat melampirkan { $name } karena berupa folder
composer-attach-not-a-file = Tidak dapat melampirkan { $name } karena bukan file biasa
composer-attach-problems = { $first } (dan { $count } lagi)

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count } prompt terkirim
composer-waiting-cancel = Batalkan
composer-waiting-sending = Mengirim…
composer-waiting-until-done = Akan dikirim setelah pekerjaan selesai
composer-waiting-until-done-turn = Akan dikirim setelah pekerjaan selesai · menjadi giliran { $turn }
composer-waiting-for-step = Akan tiba setelah langkah saat ini · tidak dapat dibatalkan
composer-waiting-for-answer = Akan tiba setelah Anda menjawab permintaan
composer-waiting-to-join = Akan bergabung dengan pekerjaan dari prompt sebelumnya

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Jadwalkan pesan
composer-schedule-at = { $date } pukul { $hour }:{ $minute }
composer-schedule-sends = Akan dikirim pada { $time }
composer-schedule-failed = Pesan untuk { $time } gagal dikirim
composer-schedule-change = Ubah
composer-schedule-cancel = Batalkan
composer-schedule-dismiss = Hapus
composer-schedule-clear = Jangan jadwalkan
composer-schedule-no-files = Tidak dapat menjadwalkan pesan yang berisi lampiran. Keluarkan lampirannya, atau jangan jadwalkan pesan.
composer-schedule-past = Waktu pengirimannya sudah lewat. Pilih waktu lain.
composer-schedule-not-kept = Gagal menjadwalkan.
composer-schedule-not-kept-why = Gagal menjadwalkan: { $error }
composer-schedule-not-canceled = Gagal membatalkan.
composer-schedule-not-canceled-why = Gagal membatalkan: { $error }
composer-schedule-heading = Jadwalkan pesan
composer-schedule-edit-heading = Ubah waktu pengiriman
composer-schedule-note = gasho-daemon mengirimnya ke sesi ini pada waktu yang Anda pilih, meskipun Gasho ditutup.
composer-schedule-time = Waktu
composer-schedule-pick-later = Tidak dapat memilih waktu yang sudah lewat.
composer-schedule-confirm = Konfirmasi
composer-schedule-not-changed = Gagal mengubah waktu.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Giliran { $turn } · { $heading }
composer-next-if-stopped = Jika Anda menghentikannya tanpa menjawab, prompt pertama yang Anda kirim akan dikerjakan berikutnya
composer-next-if-denied = Jika Anda menolak, prompt pertama yang Anda kirim akan dikerjakan berikutnya
composer-write-instead = Tulis prompt

## A permission request

composer-permission-heading = Permintaan izin
composer-permission-input = Input
composer-permission-allow = Izinkan
composer-permission-always = Selalu izinkan ({ $what })
composer-permission-always-tip = Mulai sekarang diizinkan tanpa bertanya: { $what }
composer-permission-deny = Tolak
composer-permission-deny-claude = Claude berhenti bekerja dan menunggu prompt Anda berikutnya
composer-permission-deny-agent = Memberi tahu { $agent } bahwa Anda menolaknya, lalu { $agent } menanggapinya
composer-permission-old-daemon = Tidak dapat menjawab dari Gasho karena gasho-daemon di server kerja ini sudah usang. Jawab di terminal atau aplikasi resmi.

## A question

composer-question-from = Pertanyaan dari { $agent }
composer-question-many = Pilih sebanyak yang Anda mau
composer-question-as-message = Pertanyaan ini tidak dapat dijawab langsung dari Gasho. Saat Anda menjawab, pertanyaan di terminal ditutup, lalu jawaban Anda dikirim ke Claude sebagai pesan berikutnya.
composer-question-answered = { $answered } dari { $total } terjawab
composer-question-sent = Terkirim
composer-question-answer = Jawab
composer-question-answer-all = Jawab semua pertanyaan
composer-question-stop = Hentikan tanpa menjawab
composer-question-stop-claude = Menghentikan Claude tanpa menjawab. Claude menunggu prompt Anda berikutnya.
composer-question-stop-agent = Dikembalikan ke { $agent } tanpa jawaban
composer-question-bubble = ✋ Pertanyaan

## A question to answer in the terminal

composer-terminal-badge = Jawab di terminal
composer-terminal-expired = Waktu pertanyaan habis, jadi tidak dapat lagi dijawab dari Gasho. Jawab di terminal.
composer-terminal-undelivered = Pertanyaan ini tidak sampai ke Gasho, jadi tidak dapat dijawab dari sini. Jawab di terminal.
composer-terminal-unanswerable = Pertanyaan ini tidak dapat lagi dijawab dari Gasho. Jawab di terminal.
composer-terminal-attach = Jalankan perintah ini di server kerja untuk membuka terminal sesi ini (Ctrl+] untuk keluar).
composer-terminal-list = Jalankan perintah ini di server kerja untuk melihat daftar terminal sesi.
composer-terminal-pick = Cari nama untuk folder sesi ini ({ $folder }) di daftar, lalu buka dengan { $command } (Ctrl+] untuk keluar).
composer-terminal-pick-command = gasho-daemon attach <nama>
composer-open-official-app = Buka di aplikasi resmi

## A plan to approve

composer-plan-heading = Persetujuan rencana
composer-plan-question = { $agent } sudah membuat rencana. Lanjutkan dengan rencana ini?
composer-plan-auto = Ya, dalam mode auto
composer-plan-edits = Ya, dan setujui setiap pengeditan
composer-plan-edits-tip = Meminta izin setiap kali file diedit
composer-plan-revise = Tulis apa yang perlu diubah
composer-plan-send = Kirim
composer-plan-stop = Hentikan
composer-plan-stop-tip = Menghentikan Claude tanpa menyetujui rencana. Claude menunggu prompt Anda berikutnya.

## The work running in the background

composer-background-heading = Berjalan di latar belakang
composer-background-show = Tampilkan yang berjalan di latar belakang
composer-background-hide = Sembunyikan yang berjalan di latar belakang
composer-background-stop = Hentikan
composer-background-stop-tip = Menghentikannya di daftar tugas Claude Code. Claude diberi tahu bahwa tugas itu dihentikan.
composer-background-stop-all = Hentikan semua
composer-background-stop-all-tip = Menghentikan semua yang berjalan di latar belakang
composer-background-stopping = Menghentikan…

## A paused session coming back

composer-resuming = Melanjutkan { $agent }.
composer-not-resumed = Gagal melanjutkan: { $error }
composer-resume-again = Coba lagi
