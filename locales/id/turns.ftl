# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Selesai
turns-state-ask = Pertanyaan
turns-state-wait = Menunggu
turns-state-working = Bekerja
turns-state-progress = Berlangsung
turns-state-post = Postingan

## What the message box says while it is empty

turns-placeholder-reaction = Tulis apa yang harus dilakukan, dan kapan
turns-placeholder-next = Kirim prompt lanjutan
turns-placeholder-next-number = Prompt ini akan menjadi giliran { $turn }, dan Anda dibawa ke yang terbaru
turns-placeholder-interrupt = Kirim prompt selagi agen bekerja
turns-placeholder-interrupt-number = Prompt ini akan masuk ke pekerjaan di giliran { $turn }
turns-placeholder-after-work = Prompt yang dikirim setelah pekerjaan ini
turns-placeholder-after-work-number = Prompt ini akan menjadi giliran { $turn } setelah pekerjaan ini

## The button to the latest turn, over the message box

turns-latest = Kembali ke yang terbaru (giliran { $turn })
turns-latest-working = Mengerjakan giliran { $turn } · Lihat
turns-latest-waiting = Giliran { $turn } menunggu Anda · Lihat
turns-latest-ask = Giliran { $turn } punya pertanyaan untuk Anda · Lihat
turns-latest-done = Giliran { $turn } selesai · Lihat

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count } sebelumnya
turns-preview = Giliran { $turn } · { $from } → { $to }
turns-preview-state = Giliran { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Anda: { $prompt }

## The list of the turns

turns-list = Daftar
turns-list-all = { $count } giliran, terbaru dahulu
turns-list-found = { $count } giliran
turns-list-none = Tidak ada giliran yang cocok
turns-list-gap = — Kosong dari { $from } hingga { $to }

## A turn's page

turns-heading = Giliran { $turn } · Anda
turns-heading-at = Giliran { $turn } · Anda · { $time }
turns-heading-post = Giliran { $turn } · { $name } berjalan · { $time }
turns-post-event = Peristiwa: { $event }
turns-post-ran = { $name } telah berjalan
turns-answers-ask = Menjawab pertanyaan di giliran { $turn }
turns-answered-by = Jawaban Anda: “{ $prompt }” (giliran { $turn })
turns-took = { $time } · { $minutes } mnt
turns-added = Ditambahkan
turns-added-at = Ditambahkan · diterima pukul { $time }
turns-stop-hook = Dilanjutkan oleh hook Stop
turns-steps-hidden = Tidak ditampilkan: { $said } pesan di tengah pekerjaan dan { $tools } panggilan alat
turns-steps-show = Tampilkan
turns-steps-hide = Sembunyikan

## A turn just sent, or under way

turns-sent-sending = Mengirim…
turns-sent-starting = Mulai bekerja…
turns-working-tool = Bekerja · panggilan alat ke-{ $call }
turns-answer-comes = Jawaban akan muncul di sini setelah pekerjaan selesai.
turns-waiting = Menunggu Anda
turns-waiting-tip = Jawab di kotak pesan

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Mengizinkan { $what }
turns-answer-always = Mengizinkan { $what } mulai sekarang
turns-answer-deny = Menolak { $what }
turns-answer-question = Menjawab pertanyaan: { $what }
turns-answer-approve = Menyetujui rencana
turns-answer-revise = Meminta perubahan rencana: { $what }

## Skills

turns-skill = Skill
turns-skill-started = { $skill } dimulai
turns-skills-used = Skill yang digunakan
turns-skill-by-person = Diketik oleh Anda
turns-skill-by-claude = Digunakan oleh Claude
turns-skill-args = Argumen
turns-skill-tools = { $count } panggilan alat selama berjalan
turns-skill-using = Menggunakan { $skill }
turns-skill-using-since = Menggunakan { $skill } · sejak { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Membuat balasan
turns-reply-complete = Selesai
turns-reply-error = Error
turns-reply-cancelled = Dihentikan
turns-working-since = Bekerja · sejak { $time }
turns-reply-haiku = Judul ditulis oleh Haiku
turns-reply-regenerate = Buat ulang
turns-reply-not-regenerated = Gagal membuat ulang balasan: { $error }
turns-reply-not-sent = Gagal mengirim prompt.
turns-reply-maybe-sent = Prompt mungkin belum terkirim. Jika tidak ada di percakapan, coba lagi.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP diaktifkan di pengaturan akun
turns-cvp-on = CVP aktif

## What the agent does while it works

turns-now = Saat ini
turns-awaiting-what = Menunggu
turns-awaiting-then = Setelah itu
turns-told = Yang ditulis agen
turns-activity-empty = Belum ada yang dilakukan
turns-activity-waiting = Siaga
turns-activity-more = { $count } langkah lagi
turns-activity-less = Tampilkan lebih sedikit

## Its steps, and the tool calls in them

turns-steps = Langkah
turns-steps-done = { $done } dari { $count } selesai
turns-waiting-steps = Langkah
turns-waiting-steps-at = Langkah { $step } / { $steps }
turns-step-tools = { $count } panggilan alat
turns-step-errors = { $count } error
turns-step-running = Berjalan
turns-step-success = Berhasil
turns-step-error = Error
turns-step-stopped = Berhenti
turns-step-no-result = Tidak ada hasil
turns-step-said = Pesan di tengah pekerjaan
turns-step-args = Argumen
turns-step-no-args = (Tidak ada)

## What runs in the background

turns-background = Berjalan di latar belakang
turns-background-still = Masih berjalan
turns-task-monitor = Pemantauan
turns-task-agent = Subagen
turns-task-workflow = Alur kerja
turns-task-shell = Shell
turns-task-since = selama { $time }
turns-task-stop = Hentikan
turns-task-stopping = Menghentikan…
turns-task-stop-tip = Menghentikannya di daftar tugas Claude Code, dan memberi tahu Claude
