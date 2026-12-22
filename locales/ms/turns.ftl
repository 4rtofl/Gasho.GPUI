# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Selesai
turns-state-ask = Soalan
turns-state-wait = Menunggu
turns-state-working = Bekerja
turns-state-progress = Masih berjalan
turns-state-post = Siaran

## What the message box says while it is empty

turns-placeholder-reaction = Tulis apa yang perlu dibuat, dan bila
turns-placeholder-next = Hantar gesaan susulan
turns-placeholder-next-number = Hantar untuk memulakan giliran { $turn } dan pergi ke yang terkini
turns-placeholder-interrupt = Hantar gesaan semasa ejen bekerja
turns-placeholder-interrupt-number = Hantar untuk menambah kepada kerja dalam giliran { $turn }
turns-placeholder-after-work = Gesaan untuk dihantar selepas kerja ini
turns-placeholder-after-work-number = Hantar untuk memulakan giliran { $turn } selepas kerja ini

## The button to the latest turn, over the message box

turns-latest = Kembali ke yang terkini (giliran { $turn })
turns-latest-working = Giliran { $turn } sedang dikerjakan · Lihat
turns-latest-waiting = Giliran { $turn } menunggu anda · Lihat
turns-latest-ask = Giliran { $turn } ada soalan untuk anda · Lihat
turns-latest-done = Giliran { $turn } selesai · Lihat

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count } sebelumnya
turns-preview = Giliran { $turn } · { $from } → { $to }
turns-preview-state = Giliran { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Anda: { $prompt }

## The list of the turns

turns-list = Senarai
turns-list-all = { $count } giliran, terbaharu dahulu
turns-list-found = { $count } giliran
turns-list-none = Tiada giliran yang sepadan
turns-list-gap = — Tiada apa-apa dari { $from } hingga { $to }

## A turn's page

turns-heading = Giliran { $turn } · Anda
turns-heading-at = Giliran { $turn } · Anda · { $time }
turns-heading-post = Giliran { $turn } · { $name } dijalankan · { $time }
turns-post-event = Peristiwa: { $event }
turns-post-ran = { $name } dijalankan
turns-answers-ask = Menjawab soalan dalam giliran { $turn }
turns-answered-by = Jawapan anda: “{ $prompt }” (giliran { $turn })
turns-took = { $time } · { $minutes } minit
turns-added = Ditambah
turns-added-at = Ditambah · diterima pada { $time }
turns-stop-hook = Diteruskan oleh hook Stop
turns-steps-hidden = Tidak ditunjukkan: { $said } mesej sepanjang kerja dan { $tools } panggilan alat
turns-steps-show = Tunjukkan
turns-steps-hide = Sembunyikan

## A turn just sent, or under way

turns-sent-sending = Menghantar…
turns-sent-starting = Memulakan kerja…
turns-working-tool = Bekerja · panggilan alat ke-{ $call }
turns-answer-comes = Jawapan akan muncul di sini setelah kerja selesai.
turns-waiting = Menunggu anda
turns-waiting-tip = Jawab dalam kotak mesej

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = { $what } dibenarkan
turns-answer-always = { $what } dibenarkan mulai sekarang
turns-answer-deny = { $what } ditolak
turns-answer-question = Soalan dijawab: { $what }
turns-answer-approve = Rancangan diluluskan
turns-answer-revise = Perubahan pada rancangan diminta: { $what }

## Skills

turns-skill = Kemahiran
turns-skill-started = { $skill } dimulakan
turns-skills-used = Kemahiran yang digunakan
turns-skill-by-person = Ditaip oleh anda
turns-skill-by-claude = Digunakan oleh Claude
turns-skill-args = Argumen
turns-skill-tools = { $count } panggilan alat semasa kemahiran ini berjalan
turns-skill-using = Menggunakan { $skill }
turns-skill-using-since = Menggunakan { $skill } · sejak { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Menjana
turns-reply-complete = Selesai
turns-reply-error = Ralat
turns-reply-cancelled = Dihentikan
turns-working-since = Bekerja · sejak { $time }
turns-reply-haiku = Tajuk ditulis oleh Haiku
turns-reply-regenerate = Jana semula
turns-reply-not-regenerated = Tidak dapat menjana semula balasan: { $error }
turns-reply-not-sent = Tidak dapat menghantar gesaan.
turns-reply-maybe-sent = Gesaan mungkin tidak dihantar. Jika tiada dalam perbualan, cuba lagi.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP dihidupkan dalam tetapan akaun
turns-cvp-on = CVP dihidupkan

## What the agent does while it works

turns-now = Sekarang
turns-awaiting-what = Menunggu
turns-awaiting-then = Selepas itu
turns-told = Teks yang ditulis
turns-activity-empty = Belum ada apa-apa dilakukan
turns-activity-waiting = Menanti
turns-activity-more = { $count } langkah lagi
turns-activity-less = Tunjukkan kurang

## Its steps, and the tool calls in them

turns-steps = Langkah
turns-steps-done = { $done } daripada { $count } selesai
turns-waiting-steps = Langkah
turns-waiting-steps-at = Langkah { $step } / { $steps }
turns-step-tools = { $count } panggilan alat
turns-step-errors = { $count } ralat
turns-step-running = Berjalan
turns-step-success = Berjaya
turns-step-error = Ralat
turns-step-stopped = Terhenti
turns-step-no-result = Tiada hasil
turns-step-said = Mesej sepanjang kerja
turns-step-args = Argumen
turns-step-no-args = (Tiada)

## What runs in the background

turns-background = Berjalan di latar belakang
turns-background-still = Masih berjalan
turns-task-monitor = Pemantau
turns-task-agent = Subejen
turns-task-workflow = Aliran kerja
turns-task-shell = Shell
turns-task-since = selama { $time }
turns-task-stop = Hentikan
turns-task-stopping = Menghentikan…
turns-task-stop-tip = Menghentikannya dalam senarai tugas Claude Code, dan memaklumkan Claude
