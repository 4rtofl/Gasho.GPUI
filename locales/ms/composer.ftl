# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Lalai ({ $model })
composer-model-default-note = Model lalai (disyorkan) Claude Code
composer-model-opus-note = Untuk kerja yang kompleks dan tugas harian
composer-model-fable-note = Untuk masalah yang paling sukar
composer-model-sonnet-note = Cekap untuk tugas yang mudah
composer-model-haiku-note = Jawapan terpantas untuk soalan pendek
composer-model-now = Model semasa
composer-model-api-note = Model sambungan API (tidak boleh ditukar)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Model lain
composer-switches-on-send = Ditukar apabila anda menghantar
composer-switches-on-send-simplify = Ditukar apabila anda menghantar (Ringkaskan balasan: hidup)
composer-switches-on-send-to = Ditukar kepada { $names } apabila anda menghantar
composer-effort-low = Mengutamakan kelajuan
composer-effort-medium = Standard
composer-effort-high = Berfikir dengan teliti
composer-effort-xhigh = Berfikir dengan lebih teliti
composer-effort-max = Berfikir seteliti mungkin
composer-effort-and-ultracode = Effort dan Ultracode
composer-tools-heading = Alat
composer-tools-both = Ultracode dan Fast
composer-tools-simplify = Ringkaskan balasan
composer-tools-simplify-on = Ringkaskan balasan (hidup)
composer-tools-goal = Matlamat
composer-tools-goal-about = Menjadikan mesej seterusnya sebagai matlamat

## The message box

composer-placeholder = Tulis gesaan untuk ejen…
composer-chat-placeholder = Tulis mesej…
composer-read-only = Tidak boleh menulis kepada sesi ini daripada Gasho
composer-shell = Shell
composer-shell-tip = Input yang bermula dengan “!” dijalankan sebagai perintah shell dalam mod shell Claude Code
composer-send = Hantar
composer-send-run = Jalankan
composer-send-schedule = Jadualkan
composer-send-stop = Hentikan (Esc)
composer-session-starting = Menunggu sesi dimulakan…
composer-session-ended = Sesi ini telah tamat

## The line under the message box

composer-hint-send = { $keys } untuk menghantar
composer-hint-run = { $keys } untuk menjalankan perintah shell
composer-hint-break = { $keys } untuk baris baharu
composer-hint-not-started-here = Sesi ini tidak dimulakan daripada Gasho, jadi input tidak boleh dihantar
composer-too-long = Mesej anda terlalu panjang. Hadkannya kepada 20,000 aksara.
composer-waiting-to-send = { $count } mesej menunggu. Akan dihantar mengikut urutan setelah kerja selesai.
composer-waiting-elsewhere = Permintaan ini tidak boleh dijawab daripada Gasho. Jawab dalam terminal atau aplikasi rasmi.
composer-unsent = Sambungan terputus, jadi gesaan terakhir anda mungkin tidak sampai.
composer-unsent-put-back = Kembalikan ke kotak mesej
composer-unsent-put-back-of = Kembalikan ke kotak mesej ({ $count } lagi)
composer-session-no-model = Model tidak boleh ditukar dalam sesi ini.
composer-session-no-effort = Effort tidak boleh ditukar dalam sesi ini.
composer-session-no-ultracode = Ultracode tidak boleh digunakan dalam sesi ini.
composer-session-no-fast = Fast tidak boleh digunakan dalam sesi ini.
composer-model-no-model = Model semasa tidak boleh ditukar.
composer-model-no-effort = Effort tidak boleh ditukar dengan model semasa.
composer-model-no-ultracode = Ultracode tidak boleh digunakan dengan model semasa.
composer-model-no-fast = Fast tidak boleh digunakan dengan model semasa.

## Attachments (src/attachment.rs)

composer-attach = Lampirkan fail
composer-plus-tip = Lampirkan fail dan lain-lain
composer-drop = Lepaskan untuk melampirkan
composer-attach-not-to-shell = Fail tidak boleh dilampirkan pada perintah shell
composer-attach-shell = Fail tidak boleh dilampirkan pada perintah shell.
composer-attach-shell-remove = Fail tidak boleh dilampirkan pada perintah shell. Alih keluar lampiran.
composer-attach-too-many = Anda boleh melampirkan hingga { $count } fail sahaja
composer-attach-too-large = { $name } melebihi { $size } MB
composer-attach-too-large-together = Jumlah saiz lampiran tidak boleh melebihi { $size } MB
composer-attach-too-large-to-send = Jumlah saiz lampiran tidak boleh melebihi { $size } MB.
composer-attach-unreadable = Tidak dapat membaca { $name }: { $error }
composer-attach-folder = { $name } tidak boleh dilampirkan kerana ia sebuah folder
composer-attach-not-a-file = { $name } tidak boleh dilampirkan kerana ia bukan fail biasa
composer-attach-problems = { $first } (dan { $count } lagi)

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count } gesaan dihantar
composer-waiting-cancel = Batalkan
composer-waiting-sending = Menghantar…
composer-waiting-until-done = Akan dihantar setelah kerja selesai
composer-waiting-until-done-turn = Akan dihantar setelah kerja selesai · menjadi giliran { $turn }
composer-waiting-for-step = Akan sampai selepas langkah semasa · tidak boleh dibatalkan
composer-waiting-until-step = Akan sampai selepas langkah semasa
composer-waiting-for-answer = Akan sampai setelah anda menjawab permintaan
composer-waiting-to-join = Akan menyertai kerja bagi gesaan sebelumnya

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Jadualkan mesej
composer-schedule-at = { $date }, { $hour }:{ $minute }
composer-schedule-sending = Akan dihantar pada { $time } ({ $left })
composer-schedule-soon = sebentar lagi
composer-schedule-in-minutes = dalam { $count } minit
composer-schedule-in-hours = dalam { $count } jam
composer-schedule-in-hours-minutes = dalam { $hours } jam { $minutes } minit
composer-schedule-in-days = dalam { $count } hari
composer-schedule-in-days-hours = dalam { $days } hari { $hours } jam
composer-schedule-sends-note = { $sending }, walaupun skrin ini ditutup.
composer-schedule-failed = Mesej untuk { $time } gagal dihantar
composer-schedule-change = Tukar
composer-schedule-cancel = Batalkan
composer-schedule-dismiss = Buang
composer-schedule-no-files = Mesej dengan lampiran tidak boleh dijadualkan. Alih keluar lampiran, atau jangan jadualkan mesej ini.
composer-schedule-no-goal = Matlamat tidak boleh dijadualkan. Matikan Matlamat, atau jangan jadualkan mesej ini.
composer-schedule-past = Masa untuk menghantarnya sudah berlalu. Pilih masa lain.
composer-schedule-not-kept = Tidak dapat menjadualkannya.
composer-schedule-not-canceled = Tidak dapat membatalkannya.
composer-schedule-heading = Jadualkan mesej
composer-schedule-edit-heading = Tukar masa penghantaran
composer-schedule-time = Masa
composer-schedule-pick-later = Masa yang sudah berlalu tidak boleh dipilih.
composer-schedule-confirm = Sahkan
composer-schedule-not-changed = Tidak dapat menukar masa.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Giliran { $turn } · { $heading }
composer-next-if-stopped = Jika anda menghentikannya tanpa menjawab, gesaan pertama yang anda hantar akan menyusul
composer-next-if-denied = Jika anda menolaknya, gesaan pertama yang anda hantar akan menyusul

## A permission request

composer-permission-heading = Permintaan kebenaran
composer-permission-input = Input
composer-permission-allow = Benarkan
composer-permission-always = Sentiasa benarkan ({ $what })
composer-permission-always-tip = Dibenarkan mulai sekarang tanpa bertanya: { $what }
composer-permission-deny = Tolak
composer-permission-deny-claude = Claude berhenti bekerja dan menunggu gesaan anda yang seterusnya
composer-permission-deny-agent = Memberitahu { $agent } bahawa anda menolaknya, dan { $agent } akan bertindak balas
composer-permission-old-daemon = Tidak boleh dijawab daripada Gasho kerana versi gasho-daemon pada pelayan kerja ini terlalu lama. Jawab dalam terminal atau aplikasi rasmi.

## A question

composer-question-from = Soalan daripada { $agent }
composer-question-many = Pilih seberapa banyak yang anda mahu
composer-question-as-message = Soalan ini tidak boleh dijawab terus daripada Gasho. Apabila anda menjawab, soalan dalam terminal akan ditutup dan jawapan anda dihantar kepada Claude sebagai mesej seterusnya.
composer-question-answered = { $answered } daripada { $total } dijawab
composer-question-sent = Dihantar
composer-question-answer = Jawab
composer-question-answer-all = Jawab semua soalan
composer-question-stop = Hentikan tanpa menjawab
composer-question-stop-claude = Menghentikan Claude tanpa menjawab. Claude menunggu gesaan anda yang seterusnya.
composer-question-stop-agent = Kembali kepada { $agent } tanpa jawapan
composer-question-bubble = ✋ Soalan

## A question to answer in the terminal

composer-terminal-badge = Jawab dalam terminal
composer-terminal-expired = Soalan ini telah tamat masa, jadi tidak lagi boleh dijawab daripada Gasho. Jawab dalam terminal.
composer-terminal-undelivered = Soalan ini tidak sampai ke Gasho, jadi tidak boleh dijawab dari sini. Jawab dalam terminal.
composer-terminal-unanswerable = Soalan ini tidak lagi boleh dijawab daripada Gasho. Jawab dalam terminal.
composer-terminal-attach = Jalankan perintah ini pada pelayan kerja untuk membuka terminal sesi ini (Ctrl+] untuk keluar).
composer-terminal-list = Jalankan perintah ini pada pelayan kerja untuk menyenaraikan terminal sesi.
composer-terminal-pick = Cari nama bagi folder sesi ini ({ $folder }) dalam senarai, dan buka dengan { $command } (Ctrl+] untuk keluar).
composer-terminal-pick-command = gasho-daemon attach <nama>
composer-open-official-app = Buka dalam aplikasi rasmi

## A plan to approve

composer-plan-heading = Kelulusan rancangan
composer-plan-question = { $agent } telah membuat rancangan. Teruskan dengan rancangan ini?
composer-plan-auto = Ya, dalam mod auto
composer-plan-edits = Ya, dan luluskan setiap suntingan
composer-plan-edits-tip = Meminta kebenaran setiap kali fail diedit
composer-plan-revise = Nyatakan apa yang perlu diubah
composer-plan-send = Hantar
composer-plan-stop = Hentikan
composer-plan-stop-tip = Menghentikan Claude tanpa meluluskan rancangan. Claude menunggu gesaan anda yang seterusnya.

## The work running in the background

composer-background-heading = Berjalan di latar belakang
composer-background-show = Tunjukkan perkara yang berjalan di latar belakang
composer-background-hide = Sembunyikan perkara yang berjalan di latar belakang
composer-background-stop = Hentikan
composer-background-stop-tip = Menghentikannya dalam senarai tugas Claude Code. Claude akan diberitahu bahawa tugas itu dihentikan.
composer-background-stop-all = Hentikan semua
composer-background-stop-all-tip = Menghentikan semua perkara yang berjalan di latar belakang
composer-background-stopping = Menghentikan…

## A paused session coming back

composer-resuming = Meneruskan { $agent }.
composer-not-resumed = Tidak dapat meneruskan: { $error }
composer-resume-again = Cuba lagi
