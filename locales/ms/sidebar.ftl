# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Laman utama
sidebar-devices = Peranti
sidebar-devices-update = Kemas kini
sidebar-plugins = Pemalam
sidebar-automations = Automasi
sidebar-more = Alat lain
sidebar-more-plugin = Pemalam { $name }
sidebar-more-settings = Sesuaikan bar sisi
sidebar-settings = Tetapan
sidebar-accounts = Akaun
sidebar-accounts-login = Log masuk
sidebar-mark-updates = { $count } kemas kini tersedia
sidebar-mark-notices = { $count } pemberitahuan
sidebar-mark-update = Kemas kini tersedia
sidebar-reconnecting = Menyambung semula…

## The Reactions

sidebar-reactions-none = Belum ada Reaction
sidebar-reactions-unfold = Kembangkan
sidebar-reactions-fold = Runtuhkan
sidebar-reactions-by-run = Terbaharu dijalankan dahulu
sidebar-reactions-not-run = Belum pernah dijalankan

## The list of worktrees

sidebar-worktrees = Worktree
sidebar-worktrees-of = Worktree · { $repos }
sidebar-clone = Klon repositori
sidebar-order-reset = Pulihkan susunan mengikut penggunaan terakhir
sidebar-list-not-started = Belum dimulakan
sidebar-list-not-shown = Memaparkan worktree kerana senarai { $plugin } tidak dapat dipaparkan (sebabnya ada pada skrin pemalam).
sidebar-list-trouble = Senarai sesi dalam bar sisi: { $why }
sidebar-worktree-deleting = Memadamkan
sidebar-worktree-waiting = Menunggu
sidebar-worktree-unfold = Kembangkan
sidebar-worktree-fold = Runtuhkan
sidebar-worktree-branch = Cawangan { $branch }
sidebar-worktree-folder = Folder { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Tapis mengikut repositori
sidebar-filter-grouping = Kumpulkan mengikut
sidebar-filter-flat = Tiada
sidebar-filter-by-repo = Repositori
sidebar-filter-by-status = Bekerja atau bersedia
sidebar-filter-by-hand = Status anda sendiri
sidebar-filter-view = Paparan
sidebar-filter-nest = Susun worktree bertingkat
sidebar-filter-manage = Urus repositori…
sidebar-filter-button = Tapis dan kumpulkan
sidebar-filter-button-on = Tapis dan kumpulkan ({ $states })
sidebar-filter-on-repos = tapisan: { $repos }
sidebar-filter-on-grouping = kumpulkan mengikut: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Menunggu anda
sidebar-group-waiting-tip = Worktree dengan sesi yang menunggu anda menjawab permintaan kebenaran atau soalan, atau meluluskan rancangan
sidebar-group-busy = Bekerja
sidebar-group-busy-tip = Worktree dengan sesi yang sedang dikerjakan oleh Claude
sidebar-group-idle = Bersedia
sidebar-group-idle-tip = Worktree dengan Claude yang sedia menerima gesaan anda yang seterusnya
sidebar-group-offline-tip = Worktree dengan sesi pada pelayan kerja yang tidak disambungkan
sidebar-group-none = Tiada sesi
sidebar-group-none-tip = Worktree tanpa sesi (yang sesinya sudah tamat dan yang daripada repositori yang ditambah, termasuk pada pelayan kerja yang tidak disambungkan)
sidebar-group-other = Lain-lain
sidebar-group-outside = Di luar repositori
sidebar-group-outside-tip = { $machine } · Folder di luar repositori
sidebar-group-folder-unknown = Folder tidak diketahui
sidebar-group-waiting-count = { $count } menunggu

## Starting a session from a heading

sidebar-launch-in = Mulakan sesi baharu dalam { $group }
sidebar-launch-with-agent = Mulakan dengan ejen pilihan
sidebar-launch-with-account = Mulakan dengan ejen dan akaun pilihan
sidebar-launch-failed = Tidak dapat memulakan sesi.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Meneruskan
sidebar-state-waiting = Menunggu
sidebar-state-failed = Ralat
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = { $count } lagi

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Masukkan nama.
sidebar-name-too-long = Nama tidak boleh melebihi { $count } aksara.
sidebar-name-control = Nama tidak boleh mengandungi pemisah baris atau aksara kawalan.
sidebar-delete-outside = Folder di luar repositori Git tidak boleh dipadamkan daripada Gasho.
sidebar-delete-main = Worktree utama repositori (folder repositori itu sendiri) tidak boleh dipadamkan.
sidebar-delete-outdated = Versi gasho-daemon pada { $machine } terlalu lama untuk memadamkan worktree. Kemas kini gasho-daemon.
sidebar-remove-outdated = Versi gasho-daemon pada { $machine } terlalu lama untuk mengalih keluar repositori. Kemas kini gasho-daemon.
sidebar-remove-not-added = Repositori ini belum ditambah pada { $machine }.
