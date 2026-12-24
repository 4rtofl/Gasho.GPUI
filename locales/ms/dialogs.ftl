# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Kemas kini gasho-daemon pada { $name } kepada 0.9.0 atau lebih baharu untuk menggunakan ciri ini.
dialogs-working-server = Pelayan kerja
dialogs-sessions = { $count } sesi
dialogs-rename-run = Tukar nama
dialogs-renaming = Menukar nama…
dialogs-not-renamed = Tidak dapat menukar nama
dialogs-not-deleted = Tidak dapat memadamkannya
dialogs-not-removed = “{ $name }”: { $error }
dialogs-session-gone = Sesi tidak ditemui

## Registering repositories

dialogs-repos-title = Urus repositori
dialogs-repos-note = Worktree bagi repositori yang anda tambah dipaparkan dalam bar sisi walaupun tanpa perbualan dalam Gasho. Setiap pelayan kerja mempunyai repositorinya sendiri.
dialogs-repos-no-server = Tiada pelayan kerja.
dialogs-repos-old = Versi gasho-daemon pada pelayan kerja ini terlalu lama untuk menambah repositori. Kemas kini gasho-daemon.
dialogs-repos-offline = Repositori yang anda tambah akan dipaparkan di sini setelah pelayan disambungkan.
dialogs-repos-none = Belum ada repositori yang ditambah.
dialogs-repos-worktrees = { $count } worktree
dialogs-repos-unregister = Alih keluar
dialogs-repos-unregistering = Mengalih keluar…
dialogs-repos-not-unregistered = Tidak dapat mengalih keluarnya.
dialogs-repos-offered = Repositori untuk ditambah
dialogs-repos-search = Tapis mengikut nama atau laluan repositori
dialogs-repos-no-match = Tiada repositori yang sepadan.
dialogs-repos-offers-old = Versi gasho-daemon pada pelayan kerja ini terlalu lama untuk mencadangkan repositori. Kemas kini gasho-daemon untuk melihat cadangan.
dialogs-repos-none-trusted = Tiada repositori Git dalam folder yang dipercayai oleh Claude Code.
dialogs-repos-all-registered = Semua repositori dalam folder yang dipercayai oleh Claude Code telah ditambah.
dialogs-repos-other-folder = Tambah folder yang tidak disenaraikan (bagi worktree, atau folder yang mengandungi worktree, repositorinya yang akan ditambah)
dialogs-repos-register = Tambah
dialogs-repos-not-absolute = Masukkan laluan mutlak folder.
dialogs-repos-registered = Telah ditambah: { $path }
dialogs-repos-not-registered = Tidak dapat menambahnya.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Alih keluar repositori ini?
dialogs-repo-unregister-does = Mengalih keluar { $name } daripada repositori yang ditambah pada { $server }. Folder dan failnya tidak dipadamkan.
dialogs-repo-unregister-staying = { $count } worktree yang ada sesi ({ $sessions }) akan kekal dalam senarai selepas ini.
dialogs-repo-unregister-leaving = { $count } worktree tanpa sesi akan hilang daripada senarai.
dialogs-repo-unregister-run = Alih keluar
dialogs-repo-unregister-running = Mengalih keluar…
dialogs-repo-unregister-failed = Tidak dapat mengalih keluar repositori.

## Naming a worktree, and several at once

dialogs-worktree-name-note = Bar sisi memaparkan nama ini sebagai ganti nama cawangan, pada setiap peranti. Kosongkan nama untuk kembali kepada nama cawangan.
dialogs-worktree-name-clear = Kosongkan nama
dialogs-worktree-names-title = Tukar nama { $count } worktree
dialogs-worktree-names-note = Menggantikan semua teks yang dicari dalam nama semasa (atau nama cawangan, jika tiada nama).
dialogs-worktree-names-search = Cari
dialogs-worktree-names-replace = Ganti dengan
dialogs-worktree-names-cleared = { $branch } (nama dikosongkan)
dialogs-worktree-names-unchanged = Tiada perubahan
dialogs-worktree-names-run = Tukar { $count } nama

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Padam worktree ini?
dialogs-worktree-remove-does = Memadamkan failnya daripada cakera (git worktree remove).
dialogs-worktree-remove-ends = Menamatkan { $count } sesi di dalamnya dan memadamkan failnya daripada cakera (git worktree remove).
dialogs-worktree-remove-ends-claude = Menamatkan Claude Code dalam { $count } sesi di dalamnya dan memadamkan failnya daripada cakera (git worktree remove).
dialogs-worktree-remove-stops = { " " }Sesi yang masih bekerja akan terhenti di pertengahan jalan.
dialogs-worktree-remove-kept = Rekod perbualan kekal pada { $server }.
dialogs-worktree-remove-branch = Padam juga cawangan tempatan { $branch }
dialogs-worktree-remove-forced = Buang perubahan dan padam
dialogs-worktree-no-branch = (tiada)
dialogs-changes-uncommitted = { $count } perubahan belum di-commit
dialogs-changes-unpushed = { $count } commit belum di-push
dialogs-worktree-kept = Worktree ini tidak dipadamkan kerana mempunyai { $changes }. Jika dipadamkan, semua itu akan hilang.
dialogs-worktree-removing = Sedang dipadamkan.
dialogs-worktree-server-gone = Pelayan kerjanya tiada lagi dalam senarai.
dialogs-bulk-remove-title = Padam { $count } worktree?
dialogs-bulk-remove-kept = Rekod perbualan kekal pada pelayan kerja masing-masing.
dialogs-bulk-remove-left-out = Worktree yang tidak akan dipadamkan
dialogs-bulk-remove-branches = Padam juga cawangan tempatan masing-masing
dialogs-bulk-remove-has = Mempunyai { $changes }
dialogs-bulk-remove-with-changes = { $count } worktree tidak dipadamkan kerana mempunyai perubahan yang belum di-commit atau commit yang belum di-push. Jika dipadamkan, semua itu akan hilang.
dialogs-bulk-remove-done = Dipadamkan
dialogs-bulk-remove-run = Padam { $count } worktree
dialogs-bulk-remove-running = Memadamkan… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Pindahkan perbualan worktree ini ke Gasho?
dialogs-end-outside-note = Menamatkan Claude Code dalam perbualan berikut yang terbuka di luar Gasho (dalam Orca atau terminal).
dialogs-end-outside-working = Menamatkan Claude Code dalam perbualan berikut yang terbuka di luar Gasho (dalam Orca atau terminal). Perbualan yang masih berjalan akan terhenti di pertengahan jalan.
dialogs-end-outside-kept = Rekod perbualan kekal pada { $server }. Anda boleh membuka semula perbualan yang ingin diteruskan dalam Gasho, daripada perbualan lalu di sebelah kiri tab.
dialogs-end-outside-run = Tamatkan Claude Code
dialogs-end-outside-running = Menamatkan…
dialogs-end-outside-failed = Tidak dapat menamatkan Claude Code
dialogs-end-outside-changed = Perbualan ini, atau status kerjanya, telah berubah. Semak senarai, kemudian tekan “Tamatkan Claude Code” sekali lagi.
dialogs-end-outside-none-left = Tiada lagi sesi di luar Gasho untuk ditamatkan.
dialogs-end-outside-no-server = Pelayan kerja tidak ditemui.
dialogs-end-outside-offline = Pelayan kerja berada di luar talian.
dialogs-end-outside-old = Pelayan kerja ini tidak boleh menamatkan sesi di luar Gasho.

## Forking a session

dialogs-fork-title = Fork
dialogs-fork-note = Memulakan sesi baharu dalam folder yang sama dengan perbualan setakat ini. Anda boleh terus menggunakan sesi asal.
dialogs-fork-name = Nama sesi baharu (juga dipaparkan dalam aplikasi rasmi)
dialogs-fork-name-codex = Nama sesi baharu (juga dipaparkan dalam Codex)
dialogs-fork-name-of = { $name } (fork)
dialogs-fork-name-empty = Masukkan nama.
dialogs-fork-name-long = Nama tidak boleh melebihi 60 aksara.
dialogs-fork-name-control = Nama tidak boleh mengandungi pemisah baris atau aksara kawalan.
dialogs-fork-account-own = { $name } (sama seperti sesi asal)
dialogs-fork-run = Buat fork
dialogs-fork-running = Memulakan…
dialogs-fork-failed = Tidak dapat membuat fork sesi ini.
dialogs-fork-opened = Sesi fork telah dibuka.

## Renaming a session

dialogs-session-rename-claude = Menukar nama dalam Gasho dan aplikasi rasmi. Claude Code dimaklumkan dengan /rename (jika sedang bekerja, setelah kerjanya selesai).
dialogs-session-rename-codex = Menukar nama dalam Gasho dan Codex.
dialogs-session-rename-antigravity = Menukar nama dalam Gasho. Tajuk perbualan dalam Antigravity tidak berubah.
dialogs-session-rename-qwen = Menukar nama dalam Gasho. Tajuk perbualan dalam Qwen Code tidak berubah.
dialogs-session-renamed = Nama telah ditukar.
dialogs-session-not-renamed = Tidak dapat menukar nama.

## Deleting a session

dialogs-session-remove-title = Padam sesi ini?
dialogs-session-remove-does = Mengalih keluar “{ $name }” daripada senarai Gasho.
dialogs-session-remove-does-claude = Menamatkan Claude Code dalam “{ $name }” dan mengalih keluarnya daripada senarai Gasho.
dialogs-session-remove-stops = { " " }Kerjanya akan terhenti di pertengahan jalan.
dialogs-session-remove-unsent = { " " }{ $count } mesej yang menunggu tidak akan dihantar.
dialogs-session-remove-kept = Rekod perbualan kekal pada { $server }. Anda boleh membukanya semula daripada perbualan lalu di sebelah kiri tab.
dialogs-session-remove-kept-terminal = Rekod perbualan kekal pada { $server }. Anda boleh membukanya semula dengan { $command } dalam terminal.
dialogs-session-remove-kept-codex = Perbualan kekal dalam Codex. Anda boleh membukanya dengan codex resume pada { $server }.
dialogs-session-remove-kept-agent = Perbualan kekal dalam { $agent } pada { $server }. Anda boleh membukanya semula daripada perbualan lalu di sebelah kiri tab (tanpa imej yang anda hantar).

## The menus a right click opens

dialogs-menu-rename = Tukar nama…
dialogs-menu-delete = Padam…
dialogs-menu-unregister = Alih keluar…
dialogs-menu-unregister-named = Alih keluar { $name }…
dialogs-menu-worktrees = { $count } worktree dipilih
dialogs-menu-worktrees-kept = Tiada satu pun worktree yang dipilih boleh dipadamkan.
dialogs-menu-fork = Buat fork…
dialogs-menu-pin = Semat tab
dialogs-menu-unpin = Nyahsemat tab
dialogs-menu-account-add = Tambah pada { $server }
dialogs-menu-account-add-old = Perlu kemas kini gasho-daemon
dialogs-menu-account-default = Jadikan lalai { $provider }
dialogs-menu-account-cvp = CVP didayakan
dialogs-menu-account-cvp-note = Paparkan “CVP” di sebelah nama model bagi sesi Opus, Sonnet dan Mythos
dialogs-menu-account-remove = Alih keluar…
dialogs-menu-account-logout = Log keluar…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Sahkan
dialogs-plugin-button-yes = Teruskan
