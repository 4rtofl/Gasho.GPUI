# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Beranda
sidebar-devices = Perangkat
sidebar-devices-update = Perbarui
sidebar-plugins = Plugin
sidebar-automations = Otomatisasi
sidebar-more = Alat lainnya
sidebar-more-plugin = Plugin { $name }
sidebar-more-settings = Sesuaikan bar samping
sidebar-settings = Pengaturan
sidebar-accounts = Akun
sidebar-accounts-login = Perlu login
sidebar-mark-updates = { $count } pembaruan tersedia
sidebar-mark-notices = { $count } notifikasi
sidebar-mark-update = Pembaruan tersedia
sidebar-reconnecting = Menghubungkan ulang…

## The Reactions

sidebar-reactions-none = Belum ada Reaction
sidebar-reactions-unfold = Perluas
sidebar-reactions-fold = Ciutkan
sidebar-reactions-by-run = Urut dari yang terakhir berjalan
sidebar-reactions-not-run = Belum pernah berjalan

## The list of worktrees

sidebar-worktrees = Worktree
sidebar-worktrees-of = Worktree · { $repos }
sidebar-clone = Clone repositori
sidebar-order-reset = Kembalikan ke urutan terakhir digunakan
sidebar-list-not-started = Belum dijalankan
sidebar-list-not-shown = Menampilkan worktree karena daftar { $plugin } tidak dapat ditampilkan (alasannya ada di halaman plugin).
sidebar-list-trouble = Daftar sesi di bar samping: { $why }
sidebar-worktree-deleting = Menghapus
sidebar-worktree-waiting = Menunggu
sidebar-worktree-unfold = Perluas
sidebar-worktree-fold = Ciutkan
sidebar-worktree-branch = Branch { $branch }
sidebar-worktree-folder = Folder { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Filter menurut repositori
sidebar-filter-grouping = Kelompokkan menurut
sidebar-filter-flat = Tidak dikelompokkan
sidebar-filter-by-repo = Repositori
sidebar-filter-by-status = Bekerja atau siaga
sidebar-filter-by-hand = Status buatan sendiri
sidebar-filter-view = Tampilan
sidebar-filter-nest = Tampilkan worktree bertingkat
sidebar-filter-manage = Tambah/keluarkan repositori…
sidebar-filter-button = Filter dan kelompokkan
sidebar-filter-button-on = Filter dan kelompokkan ({ $states })
sidebar-filter-on-repos = filter: { $repos }
sidebar-filter-on-grouping = kelompokkan menurut: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Menunggu Anda
sidebar-group-waiting-tip = Worktree dengan sesi yang menunggu Anda menjawab permintaan izin atau pertanyaan, atau menyetujui rencana
sidebar-group-busy = Bekerja
sidebar-group-busy-tip = Worktree dengan sesi yang sedang dikerjakan Claude
sidebar-group-idle = Siaga
sidebar-group-idle-tip = Worktree dengan Claude yang siap menerima prompt berikutnya
sidebar-group-offline-tip = Worktree dengan sesi di server kerja yang tidak terhubung
sidebar-group-none = Tanpa sesi
sidebar-group-none-tip = Worktree tanpa sesi (yang sesinya sudah berakhir dan yang berasal dari repositori yang ditambahkan, termasuk di server kerja yang tidak terhubung)
sidebar-group-other = Lainnya
sidebar-group-outside = Di luar repositori
sidebar-group-outside-tip = { $machine } · Folder di luar repositori
sidebar-group-folder-unknown = Folder tidak diketahui
sidebar-group-waiting-count = { $count } menunggu

## Starting a session from a heading

sidebar-launch-in = Mulai sesi baru di { $group }
sidebar-launch-with-agent = Pilih agen, lalu mulai
sidebar-launch-with-account = Pilih agen dan akun, lalu mulai
sidebar-launch-failed = Gagal memulai sesi.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Melanjutkan
sidebar-state-waiting = Menunggu
sidebar-state-failed = Error
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = { $count } lainnya

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Masukkan nama.
sidebar-name-too-long = Nama maksimal { $count } karakter.
sidebar-name-control = Nama tidak boleh berisi jeda baris atau karakter kontrol.
sidebar-delete-outside = Folder di luar repositori Git tidak dapat dihapus dari Gasho.
sidebar-delete-main = Worktree utama repositori (folder repositori itu sendiri) tidak dapat dihapus.
sidebar-delete-outdated = gasho-daemon di { $machine } sudah usang, jadi tidak dapat menghapus worktree. Perbarui gasho-daemon.
sidebar-remove-outdated = gasho-daemon di { $machine } sudah usang, jadi tidak dapat mengeluarkan repositori. Perbarui gasho-daemon.
sidebar-remove-not-added = Repositori ini belum ditambahkan di { $machine }.
