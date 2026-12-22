# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Ana sayfa
home-server-count = { $count } iş sunucusu
home-session-count = { $count } oturum
home-new-session = Yeni oturum
home-reset-order = Düzeni sıfırla
home-reset-order-tip = Kutucukları ilk sıralarına döndürür
home-order-not-saved = Kutucukların sırası kaydedilemedi. { $error }
home-tile-move = Taşımak için sürükleyin (ok tuşları da çalışır)

## The numbers at the top

home-busy = Çalışıyor
home-waiting = Sizi bekliyor
home-idle = Boşta
home-sent = Gönderilen istemler
home-tokens = Token
home-names-more = { $names } ve { $count } daha
home-names-none = Yok
home-last-day = Son 24 saat
home-last-day-both = Son 24 saat (Claude Code ve Codex)
home-last-day-subagents = Son 24 saat (alt ajanlar dahil)
home-day-before = Önceki 24 saate göre
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Oturumlar
home-sessions-none = Henüz Gasho’dan başlatılan oturum yok.
home-sessions-loading = Liste bekleniyor…
home-start-session = Oturum başlat
home-show-less = Daha az göster
home-show-all = Tümünü göster ({ $count })
home-queued = Sırada: { $count }
home-session-tokens = { $total } token
home-session-tokens-with = Bu oturumun şimdiye kadar kullandığı token’lar (alt ajanlar dahil)
home-session-tokens-without = Bu oturumun şimdiye kadar kullandığı token’lar (alt ajanlar hariç)
home-cost = ${ $cost }
home-needs-permission = İzin isteği
home-needs-answer = Cevap bekliyor
home-waits-for-answer = Bir soruyu cevaplamanızı bekliyor
home-waits-for-plan = Planı onaylamanızı bekliyor
home-waits = Sizi bekliyor

## The notifications

home-notifications = Bildirimler
home-notifications-count = { " " }({ $count })
home-notifications-spread = Genişlet
home-notifications-stack = Yığınla
home-notifications-read = Tümü okundu
home-notifications-none = Yeni bildirim yok

## The tokens

home-breakdown = Token dağılımı (son 24 saat)
home-breakdown-none = Son 24 saatte token kullanılmadı.
home-tokens-input = Girdi
home-tokens-output = Çıktı
home-tokens-cache-write = Önbelleğe yazma
home-tokens-cache-read = Önbellekten okuma
home-tokens-cache-read-note = Önbellekten okuma, o ana kadarki konuşmanın her seferinde yeniden okunmasıdır.
home-heatmap = Token ısı haritası
home-heatmap-loading = Yükleniyor…
home-heatmap-none = Henüz token kullanılmadı. Gasho’dan başlatılan bir oturum token kullanınca günlük miktarlar burada görünür.
home-heatmap-outdated = Günlük token sayılarını gönderen bir gasho-daemon yok. Bunları burada görmek için gasho-daemon’u güncelleyin.
home-heatmap-note = Günler Japonya saatine göredir. Alt ajanlar dahildir.
home-heatmap-note-both = Günler Japonya saatine göredir. Alt ajanlar Claude Code’da dahil, Codex’te hariçtir.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = token
home-heatmap-less = Az
home-heatmap-more = Çok
home-heatmap-best = En yoğun gün: { $date } ·{ " " }
home-heatmap-year = Son 1 yılda { $total } { $unit }
home-heatmap-months = Son { $count } ayda { $total } { $unit }
home-heatmap-weeks = Son { $count } haftada { $total } { $unit }

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count } dosya gönderildi
home-did-send-prompt = İstem gönderildi
home-did-what = { $did }: { $what }
home-did-allow = İzin verildi
home-did-allow-always = Her zaman izin verildi
home-did-deny = Reddedildi
home-did-answer = Soru cevaplandı
home-did-approve = Plan onaylandı
home-did-revise = Planda değişiklik istendi
home-did-answer-permission = İzin isteği cevaplandı
home-did-stop-at-question = Soru cevaplanmadan durduruldu
home-did-stop-at-plan = Plan onaylanmadan durduruldu
home-did-screen = Ekran işlemi
home-did-screen-times = { $count } ekran işlemi
home-did-screen-times-on = { $count } ekran işlemi · { $device }
home-did-screen-times-on-others = { $count } ekran işlemi · { $device } ve diğerleri
home-did-enable-plugin = Eklenti etkinleştirildi
home-did-disable-plugin = Eklenti devre dışı bırakıldı
home-did-move-plugin = Eklentinin iş sunucuları değiştirildi
home-did-set-plugin = Eklenti ayarı değiştirildi
home-did-add-plugin = Eklenti yüklendi
home-did-update-plugin = Eklenti güncellendi
home-did-remove-plugin = Eklenti kaldırıldı
home-did-update-daemon = gasho-daemon güncellendi
home-did-open-terminal = Terminal açıldı
home-did-close-terminal = Terminal kapatıldı
home-did-end-terminal = Terminal sonlandırıldı
home-did-create-folder = Klasör oluşturuldu
home-did-start = Başlatıldı
home-did-trust-and-start = Güvenildi ve başlatıldı
home-did-clone = Klonlandı
home-did-add-repo = Depo eklendi
home-did-remove-repo = Depo kaldırıldı
home-did-create-file = Dosya oluşturuldu
home-did-save-file = Dosya kaydedildi
home-did-interrupt = İş durduruldu
home-did-stop-task = Arka plan görevi durduruldu
home-did-stop-tasks = Tüm arka plan görevleri durduruldu
home-did-rename = Yeniden adlandırıldı
home-did-rename-unnamed = Oturum yeniden adlandırıldı
home-did-fork = Çatallandı
home-did-fork-unnamed = Oturum çatallandı
home-did-delete = Silindi
home-did-delete-unnamed = Oturum silindi
home-did-pin = Sekme sabitlendi
home-did-unpin = Sekmenin sabitlemesi kaldırıldı
home-did-end-outside = Gasho dışındaki konuşma sonlandırıldı
home-did-delete-worktree = Worktree silindi
home-did-delete-worktree-force = Worktree silindi (değişiklikler atıldı)
home-operations = Son işlemler
home-operations-none = Henüz işlem yok.
home-operation-of-plugin = Eklenti
home-operation-of-ended = Sona eren oturum

## The working servers

home-machines = İş sunucuları
home-machines-none = Kayıtlı iş sunucusu yok.
home-machine-sessions = { $count } oturum
home-machine-can-update = { $facts } (güncelleme var)
home-machine-offline = Çevrimdışı · Son bağlantı: { $when }

## The memory

home-memory = Bellek
home-memory-caution = Dikkat
home-memory-warning = Uyarı
home-memory-unsupported = Desteklenmiyor
