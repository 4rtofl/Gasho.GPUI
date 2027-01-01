# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Ana sayfa
sidebar-devices = Cihazlar
sidebar-devices-update = Güncelleme
sidebar-plugins = Eklentiler
sidebar-automations = Otomasyonlar
sidebar-more = Diğer araçlar
sidebar-more-plugin = { $name } eklentisi
sidebar-more-settings = Kenar çubuğunu özelleştir
sidebar-settings = Ayarlar
sidebar-accounts = Hesaplar
sidebar-accounts-login = Giriş gerekli
sidebar-mark-updates = { $count } güncelleme var
sidebar-mark-notices = { $count } bildirim
sidebar-mark-update = Güncelleme var
sidebar-reconnecting = Yeniden bağlanılıyor…

## The Reactions

sidebar-reactions-none = Henüz Reaction yok
sidebar-reactions-unfold = Genişlet
sidebar-reactions-fold = Daralt
sidebar-reactions-by-run = En son çalışan başta
sidebar-reactions-not-run = Henüz çalışmadı

## The list of worktrees

sidebar-worktrees = Worktree’ler
sidebar-worktrees-of = Worktree · { $repos }
sidebar-clone = Depo klonla
sidebar-order-reset = Son kullanılma sırasına dön
sidebar-list-not-started = Henüz başlatılmadı
sidebar-list-not-shown = { $plugin } listesi gösterilemediğinden worktree’ler gösteriliyor (nedeni eklentinin ekranında).
sidebar-list-trouble = Kenar çubuğundaki oturum listesi: { $why }
sidebar-worktree-deleting = Siliniyor
sidebar-worktree-waiting = Bekliyor
sidebar-worktree-unfold = Genişlet
sidebar-worktree-fold = Daralt
sidebar-worktree-branch = Dal: { $branch }
sidebar-worktree-folder = Klasör: { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Depoya göre filtrele
sidebar-filter-grouping = Gruplama
sidebar-filter-flat = Yok
sidebar-filter-by-repo = Depo
sidebar-filter-by-status = Çalışıyor veya boşta
sidebar-filter-by-hand = Kendi durumlarınız
sidebar-filter-view = Görünüm
sidebar-filter-nest = Worktree’leri iç içe göster
sidebar-filter-manage = Depo ekle veya kaldır…
sidebar-filter-button = Filtrele ve grupla
sidebar-filter-button-on = Filtrele ve grupla ({ $states })
sidebar-filter-on-repos = filtre: { $repos }
sidebar-filter-on-grouping = gruplama: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Sizi bekliyor
sidebar-group-waiting-tip = İzin isteğini veya soruyu cevaplamanızı ya da planı onaylamanızı bekleyen bir oturumu olan worktree’ler
sidebar-group-busy = Çalışıyor
sidebar-group-busy-tip = Claude’un çalıştığı bir oturumu olan worktree’ler
sidebar-group-idle = Boşta
sidebar-group-idle-tip = Claude’un sonraki isteminiz için hazır olduğu worktree’ler
sidebar-group-offline-tip = Bağlı olmayan bir iş sunucusunda oturumu olan worktree’ler
sidebar-group-none = Oturum yok
sidebar-group-none-tip = Oturumu olmayan worktree’ler (oturumları sona erenler ve eklenen depolara ait olanlar; bağlı olmayan bir iş sunucusundakiler de dahil)
sidebar-group-other = Diğer
sidebar-group-outside = Depo dışı
sidebar-group-outside-tip = { $machine } · Depoların dışındaki klasörler
sidebar-group-folder-unknown = Bilinmeyen klasör
sidebar-group-waiting-count = { $count } bekliyor

## Starting a session from a heading

sidebar-launch-in = { $group } içinde yeni oturum başlat
sidebar-launch-with-agent = Ajan seçerek başlat
sidebar-launch-with-account = Ajan ve hesap seçerek başlat
sidebar-launch-failed = Oturum başlatılamadı.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Sürdürülüyor
sidebar-state-waiting = Bekliyor
sidebar-state-failed = Hata
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = { $count } tane daha

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Bir ad girin.
sidebar-name-too-long = Ad en fazla { $count } karakter olabilir.
sidebar-name-control = Adda satır sonu veya denetim karakteri kullanılamaz.
sidebar-delete-outside = Git deposu dışındaki klasörler Gasho’dan silinemez.
sidebar-delete-main = Bir deponun ana worktree’si (deponun klasörünün kendisi) silinemez.
sidebar-delete-outdated = { $machine } üzerindeki gasho-daemon, worktree silemeyecek kadar eski. gasho-daemon’u güncelleyin.
sidebar-remove-outdated = { $machine } üzerindeki gasho-daemon, depo kaldıramayacak kadar eski. gasho-daemon’u güncelleyin.
sidebar-remove-not-added = Bu depo { $machine } üzerine eklenmemiş.
