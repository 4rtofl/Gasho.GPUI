# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automasi
reactions-automations-list = Semua automasi
reactions-automations-none = Tiada automasi. Untuk membuatnya, minta dalam sesi, contohnya “Apabila PR disemak, jalankan /auto-review-triage.”
reactions-with-chrome = Dengan Chrome
reactions-with-chrome-tip = Sesi yang dimulakan boleh menggunakan Claude in Chrome
reactions-draft = Draf (tugas dan masanya belum ditentukan)
reactions-conditions = Syarat: { $conditions }
reactions-folder-undecided = Belum ditentukan
reactions-prompt = Gesaan
reactions-working-server = Pelayan kerja
reactions-last-run = Terakhir
reactions-never-ran = Belum pernah

## The list of the Reactions

reactions-new = Reaction baharu
reactions-group-draft = Draf
reactions-group-enabled = Aktif
reactions-group-paused = Dijeda
reactions-enabled = Aktif
reactions-paused = Dijeda
reactions-none-yet = Belum ada Reaction
reactions-none-yet-how = Pilih emoji dan nama untuk menciptanya, kemudian tentukan tugas dan masanya dalam perbualan Reaction itu.
reactions-older-daemon = gasho-daemon pada { $names } sudah usang, jadi automasi di sana tidak dipaparkan di sini. Kemas kini gasho-daemon untuk melihatnya sebagai Reactions.

## A Reaction and its conversation

reactions-not-found = Reaction ini tidak ditemui. Reaction sudah dipadamkan, atau pelayan kerjanya berada di luar talian.
reactions-chat-preparing = Menyediakan perbualan…
reactions-chat-failed = Tidak dapat menyediakan perbualan.
reactions-offline = { $server } berada di luar talian. Anda boleh meneruskan perbualan setelah pelayan ini kembali dalam talian.
reactions-intro-draft = Tentukan tugas dan masanya dalam perbualan ini. Contohnya, tulis “Apabila semakan meminta perubahan pada PR dalam 4rtofl/Gasho.Epic, jalankan /auto-review-triage dalam worktree PR itu.”
reactions-intro = Dalam perbualan ini, anda boleh menukar peristiwa, syarat dan gesaannya, atau menjedanya. Hasilnya disiarkan di sini setiap kali Reaction dijalankan.
reactions-pause = Jeda
reactions-resume = Teruskan
reactions-resume-undecided = Reaction boleh dihidupkan setelah tugas dan masanya ditentukan
reactions-run-now = Jalankan sekarang
reactions-run-undecided = Reaction boleh dijalankan setelah tugas dan masanya ditentukan
reactions-run-needs-pr = Reaction ini berjalan dalam worktree cawangan PR, jadi tidak boleh dijalankan sekarang tanpa PR
reactions-run-needs-session = Reaction ini berjalan dalam folder sesi yang berhenti, jadi tidak boleh dijalankan sekarang tanpa sesi itu
reactions-edit = Tukar nama dan emoji
reactions-delete-note = Perbualannya turut dipadamkan.

## Its dialog

reactions-new-note = Pilih emoji dan nama yang dipaparkan dalam bar sisi dan senarai. Selepas dicipta, tentukan tugas dan masanya dalam perbualan Reaction itu.
reactions-edit-note = Tukar emoji dan nama yang dipaparkan dalam bar sisi dan senarai.
reactions-emoji = Emoji ikon
reactions-no-emoji = Tiada emoji (huruf awal nama)
reactions-create = Cipta
reactions-creating = Mencipta…
reactions-name-empty = Masukkan nama.
reactions-name-long = Nama tidak boleh melebihi { $max } aksara.
reactions-name-taken = Pelayan kerja ini sudah mempunyai Reaction dengan nama itu.
reactions-not-created = Tidak dapat menciptanya.
reactions-not-run = Tidak dapat menjalankannya.

## What starts it (src/automation.rs)

reactions-when-review = Apabila PR dalam { $repo } disemak
reactions-when-checks = Apabila CI selesai pada PR dalam { $repo }
reactions-when-comment-issue = Apabila isu dalam { $repo } menerima komen
reactions-when-comment-pr = Apabila PR dalam { $repo } menerima komen
reactions-when-comment = Apabila isu atau PR dalam { $repo } menerima komen
reactions-when-review-request = Apabila semakan diminta pada PR dalam { $repo }
reactions-when-days = Setiap { $days } pada { $time }
reactions-when-every-day = Setiap hari pada { $time }
reactions-when-stopped-question = Apabila sesi berhenti untuk bertanya
reactions-when-stopped-ended = Apabila sesi menamatkan gilirannya
reactions-when-stopped-either = Apabila sesi berhenti untuk bertanya, atau menamatkan gilirannya
reactions-when-stopped = Apabila sesi berhenti
reactions-when-unknown = Pencetus yang tidak dapat dibaca oleh versi Gasho ini
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = Worktree cawangan PR
reactions-folder-of-stopped = Folder sesi yang berhenti

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = disemak oleh { $author }
reactions-if-approved = diluluskan
reactions-if-changes-requested = perubahan diminta
reactions-if-commented = dikomen
reactions-if-verdict = keputusan ialah { $state }
reactions-if-body = teks mengandungi “{ $body }”
reactions-if-success = CI lulus
reactions-if-failure = CI gagal
reactions-if-result = hasil ialah { $state }
reactions-if-comment-by = komen oleh { $author }
reactions-requested-of = diminta daripada { $reviewer }
reactions-requested-of-me = diminta daripada anda
reactions-pr-of = PR oleh { $author }
reactions-if-session-in = sesi dalam { $folder }
reactions-if-question = soalan mengandungi “{ $body }”
reactions-if-last-reply = balasan terakhir mengandungi “{ $body }”
reactions-if-question-or-reply = soalan atau balasan terakhir mengandungi “{ $body }”

## The event that ran it

reactions-event-review = Semakan
reactions-event-checks = CI selesai
reactions-event-comment = Komen
reactions-event-review-request = Permintaan semakan
reactions-event-question = Soalan daripada sesi
reactions-event-turn-ended = Giliran selesai
reactions-event-stopped = Sesi berhenti
reactions-event-schedule = Jadual: { $time }
reactions-event-manual = Dijalankan secara manual
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = diluluskan
reactions-verdict-changes-requested = perubahan diminta
reactions-verdict-commented = dikomen
reactions-result-success = lulus
reactions-result-failure = gagal

## What came of a run

reactions-skipped-no-worktree = Dilangkau kerana tiada worktree
reactions-skipped-daily-limit = Dilangkau kerana had harian telah dicapai
reactions-not-started = Tidak dapat dimulakan
reactions-running = Berjalan
reactions-no-reply = Tiada teks balasan
reactions-open-session = Buka sesi
reactions-session-ended = Sesi telah tamat

## The records of the runs

reactions-history = Sejarah
reactions-history-note = Perkara yang dilakukan oleh Reactions setiap kali dijalankan
reactions-filter-automations = Tapis mengikut nama atau peristiwa
reactions-filter = Tapis mengikut nama atau peristiwa
reactions-runs = { $count } rekod
reactions-no-runs = Belum ada rekod.
reactions-runs-shown = Memaparkan { $shown } daripada { $total }
reactions-runs-more = Tunjukkan { $count } lagi
reactions-column-time = Masa
reactions-column-automation = Automasi
reactions-column-event = Peristiwa
reactions-column-result = Hasil
reactions-sort-none = Isih: Susunan lalai
reactions-sort-time = Isih: Masa
reactions-sort-automation = Isih: Automasi
reactions-sort-reaction = Isih: Reaction
reactions-name-deleted = { $name } (dipadamkan)
reactions-history-not-loaded = Tidak dapat memuatkan sejarah.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Peristiwa:{ " " }
reactions-post-skipped = Dilangkau
reactions-post-done = Selesai
reactions-post-working = Bekerja…
reactions-post-no-reply = Tiada teks balasan.
