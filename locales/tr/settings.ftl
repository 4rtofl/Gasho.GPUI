# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Ayarlar
settings-none-found = Eşleşen ayar yok.
settings-agents-heading = Yeni oturumların varsayılanları
settings-agents = Ajanlar

## 一般

settings-general = Genel
settings-general-value-on = Ctrl+Enter ile gönder: Açık
settings-general-value-off = Ctrl+Enter ile gönder: Kapalı
settings-general-words = Ctrl+Enter ile gönder Enter yeni satır satır sonu Return gönderme

settings-ctrl-enter-send = Ctrl+Enter ile gönder
settings-ctrl-enter-send-description = Açıkken, mesaj kutusunda Enter yeni satıra geçer, Ctrl+Enter (macOS’te ⌘+Enter) gönderir. Kapalıyken Enter gönderir, Shift+Enter yeni satıra geçer. Bu ayar yalnızca bu cihaz için geçerlidir.
settings-ctrl-enter-send-not-saved = Mesajların nasıl gönderileceği kaydedilemedi. { $error }

## 表示

settings-display = Görünüm
settings-display-value = Konuşma metni { $size }px
settings-display-words = konuşma metni boyutu yazı tipi yazı boyutu örnek varsayılana dön

settings-theme = Tema
settings-theme-description = Tüm ekranın renkleri. Tema seçene kadar, etkin olan tema eklentisinin renkleri kullanılır. Bu ayar yalnızca bu cihaz için geçerlidir.
settings-theme-gasho = Gasho (varsayılan)
settings-theme-light = Açık
settings-theme-not-saved = Tema kaydedilemedi. { $error }
settings-theme-plugin-note = Temayı Ayarlar’daki “Görünüm” bölümünden seçebilirsiniz.
settings-theme-words = tema renk düzeni renk şeması renkler

settings-island-header = Üst çubuğu Dynamic Island olarak göster
settings-island-header-description = Oturum ekranındaki üst çubuk, konuşmanın üzerinde Dynamic Island olarak durur. Normalde daraltılmıştır, işaretçiyi üzerine getirdiğinizde açılır. Bu ayar yalnızca bu cihaz için geçerlidir.
settings-island-header-not-saved = Üst çubuk ayarı kaydedilemedi. { $error }

settings-text-size = Konuşma metni boyutu
settings-text-size-description = Oturum ekranındaki konuşmanın metni. Mesaj kutusu değişmez. Bu ayar yalnızca bu cihaz için geçerlidir.
settings-text-size-description-plugins = Oturum ekranındaki konuşmanın ve eklenti ekranlarında okuduğunuz metin. Mesaj kutusu ve düğmeler değişmez. Bu ayar yalnızca bu cihaz için geçerlidir.
settings-text-size-standard = { " " }(varsayılan)
settings-text-size-reset = Varsayılana dön
settings-text-size-smaller = Küçült
settings-text-size-larger = Büyüt
settings-text-size-sample = Örnek
settings-text-size-not-saved = Metin boyutu kaydedilemedi. { $error }

settings-sample-request = Giriş düğmesine bazen basılamıyor. Nedenini bulup düzelt
settings-sample-cause = Sorun, düğmeyi devre dışı bırakan koşuldan kaynaklanıyormuş. Başında veya sonunda **boşluk** olan bir e-posta adresi geçersiz sayılıyordu.
settings-sample-trimmed = Artık denetimden önce adresin başındaki ve sonundaki boşluklar siliniyor
settings-sample-tested = `LoginForm` için bir test eklendi

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = “{ $title }” hakkında

## 通知

settings-notifications = Bildirimler
settings-notifications-on = Açık · { $count } tür
settings-notifications-off = Kapalı
settings-notifications-words = zil masaüstü bildirimleri bu cihazda bildirim göster ana sayfadaki bildirimler tamamlandı sizi bekliyor yeni istem için hazır hata

settings-notify = Bu cihazda bildirim göster
settings-notify-description = Gasho çalışırken sistem bildirimlerinde yalnızca oturumun adı ve bildirimin türü gösterilir, konuşmanın içeriği gösterilmez. Gasho öndeyken bu cihaza bildirim gönderilmez. Bu ayar yalnızca bu cihaz için geçerlidir.
settings-notify-choose = Hangi bildirimleri alacağınızı seçmek için bunu açın.
settings-notify-not-saved = Bildirim ayarları kaydedilemedi. { $error }
settings-notify-not-shown = Bu cihazda bildirim gösterilemedi: { $why }

settings-home-notify = Ana sayfadaki bildirimler
settings-home-notify-description = Ana sayfadaki listede, “Ana sayfa” yanındaki sayıda ve kenar çubuğu ile sekmelerdeki zillerde gösterilen türler. Kapattığınız türlerdeki bildirimler yine de saklanır. Bu cihaza hangilerinin ulaşacağını “Bu cihazda bildirim göster” belirler. Tüm cihazlarda aynıdır.

settings-notify-done = Tamamlandı
settings-notify-done-note = Ajan yanıtını bitirdiğinde
settings-notify-permission = Sizi bekliyor
settings-notify-permission-note = Bir izin isteği, soru veya plan cevabınızı beklediğinde
settings-notify-idle = Yeni istem için hazır
settings-notify-idle-note = Yanıttan sonra bir süre yeni istem gelmediğinde
settings-notify-error = Hata
settings-notify-error-note = Bir oturum hatayla durduğunda

## The agents' defaults

settings-agent-default = { $agent } varsayılanı
settings-no-effort = Effort yok
settings-claude-words = varsayılan ajan varsayılan model varsayılan Effort Opus Fable Sonnet Haiku
settings-agent-words = varsayılan ajan model Effort
settings-qwen-words = varsayılan ajan model Effort düşünme yok
settings-defaults-words = varsayılan ajan model Effort fiyatlar

settings-default-agent = Varsayılan ajan yap
settings-default-agent-claude = “+” Claude Code’u başlatır. Başka bir ajanı varsayılan yaptığınızda bu kapanır. Tüm cihazlarda aynıdır.
settings-default-agent-other = “+” { $agent } ile, { $agent } kullanamayan iş sunucularında ise Claude Code ile oturum başlatır. Claude Code’a dönmek için bunu kapatın. Tüm cihazlarda aynıdır.
settings-defaults-agent = Varsayılan ajan
settings-defaults-agent-description = “+” ile başlatılan ajan. Seçtiğiniz ajanı kullanamayan iş sunucularında Claude Code başlatılır. Tüm cihazlarda aynıdır.
settings-defaults-claude-description = Yeni Claude Code oturumlarının modeli ve Effort düzeyi (ekrandan, bir eklentiden veya gasho-daemon session launch ile başlatılanlar). Modelde bu Effort düzeyi yoksa oturum, modeldeki en yakın düzeyle başlar. Oturum başladıktan sonra ikisini de yalnızca o oturum için mesaj kutusundan değiştirebilirsiniz. Bir oturumu yeniden açarken veya çatallarken kullanılmaz. Tüm cihazlarda aynıdır.
settings-defaults-pick-model = Model seç
settings-defaults-models = { $agent } modelleri
settings-defaults-price = Girdi ${ $input } · Çıktı ${ $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Yeni Claude Code oturumlarının modeli (ekrandan, bir eklentiden veya gasho-daemon session launch ile başlatılanlar). Oturum başladıktan sonra modelini mesaj kutusundan değiştirebilirsiniz. Bir oturumu yeniden açarken veya çatallarken kullanılmaz. Tüm cihazlarda aynıdır.
settings-claude-effort-description = Yeni Claude Code oturumlarının Effort düzeyi. Modelde bu düzey yoksa oturum, modeldeki en yakın düzeyle başlar. Bir oturumu yeniden açarken veya çatallarken kullanılmaz. Tüm cihazlarda aynıdır.
settings-agent-model-description = Yeni { $agent } oturumlarının modeli ve Effort düzeyi (ekrandan, bir eklentiden veya gasho-daemon session launch ile başlatılanlar). İş sunucusundaki { $agent } bunlardan birini desteklemiyorsa oturum onsuz başlar ve bu, ekranda belirtilir. Bir oturumu yeniden açarken veya çatallarken kullanılmaz. Tüm cihazlarda aynıdır.
settings-agent-model-description-near = Yeni { $agent } oturumlarının modeli ve Effort düzeyi (ekrandan, bir eklentiden veya gasho-daemon session launch ile başlatılanlar). İş sunucusundaki { $agent } bu modeli desteklemiyorsa oturum onsuz başlar. Modelde bu Effort düzeyi yoksa en yakın düzey kullanılır. Her iki durum da ekranda belirtilir. Bir oturumu yeniden açarken veya çatallarken kullanılmaz. Tüm cihazlarda aynıdır.

settings-model-own = İş sunucusundaki { $agent } ayarı
settings-model-not-listed = Listede yok
settings-model-not-anywhere = Hiçbir iş sunucusunun listesinde yok
settings-model-not-on-pro = Pro planında kullanılamaz
settings-more-models = Diğer modeller
settings-no-fable-on-pro = Pro planındaki bir iş sunucusunda Fable kullanılamaz. Varsayılan model Fable olsa bile oradaki oturumlar Claude Code’un varsayılan modeliyle başlar.
settings-no-models-yet = Bir { $agent } oturumu açtığınızda { $agent } modelleri arasından burada seçim yapabilirsiniz.

settings-claude-effort-own = İş sunucusundaki Claude Code ayarıyla (effortLevel) başlar.
settings-agent-effort-own = { $agent } ayarıyla başlar.
settings-model-without-effort = { $model } modelinde Effort düzeyi yok.
settings-effort-none = Düşünme yok
settings-effort-none-note = Düşünmeden yanıtlar
settings-effort-minimal-note = Neredeyse hiç düşünmeden yanıtlar
settings-effort-ultra-note = En uzun düşünür ve işi kendiliğinden bölüp yürütür

settings-default-model-gone = Varsayılan model “{ $model }” hiçbir iş sunucusundaki { $agent } listesinde yok. Oturumlar bunun yerine { $agent } ajanının kendi varsayılan modeliyle başlar.
settings-default-effort-without = { $model } modelinde Effort düzeyi yok. Oturumlar varsayılan “{ $effort }” Effort düzeyi olmadan başlar.
settings-default-effort-near = { $model } modelinde varsayılan “{ $effort }” Effort düzeyi yok. Oturumlar modeldeki en yakın düzeyle başlar.
settings-default-effort-not-on-model = Varsayılan “{ $effort }” Effort düzeyi { $model } ile kullanılamaz. Oturumlar bunun yerine { $agent } ajanının kendi varsayılan Effort düzeyiyle başlar.
settings-default-effort-not-on-any = Varsayılan “{ $effort }” Effort düzeyi hiçbir { $agent } modeliyle kullanılamaz. Oturumlar bunun yerine { $agent } ajanının kendi varsayılan Effort düzeyiyle başlar.

## サイドバー

settings-sidebar = Kenar çubuğu
settings-sidebar-value-no-headings = Worktree başlığı yok
settings-sidebar-value-headings = { $count } worktree başlığı
settings-sidebar-value-items = { $count } öğe · { $hidden } gizli
settings-sidebar-words = worktree başlıkları kendi durumlarınız kenar çubuğu öğeleri yeniden sırala diğer araçlar ilk sırayı geri yükle

settings-item-look = Kenar çubuğu öğelerinin görünümü
settings-item-look-description = Kenar çubuğunun üst kısmındaki, Ana sayfadan Ayarlar’a kadar olan öğelerin nasıl gösterileceğini belirler. Bu ayar yalnızca bu cihaz için geçerlidir.
settings-item-look-names = Adlarıyla
settings-item-look-standard = (varsayılan)
settings-item-look-tiles = Yalnızca simgeler
settings-item-look-not-saved = Kenar çubuğu öğelerinin görünümü kaydedilemedi. { $error }
settings-item-look-words = kenar çubuğu öğelerinin görünümü adlarıyla yalnızca simgeler kutucuklar

settings-items = Kenar çubuğu öğeleri
settings-items-description = Yeniden sıralamak için sürükleyin veya ↑↓ kullanın. Bir eklentinin eklediği öğeyi kenar çubuğunda gizlemek için kapatın; öğeyi yine “Ayarlar” üstündeki “Diğer araçlar” içinden açabilirsiniz. Tüm cihazlarda aynıdır.
settings-items-reset = İlk sırayı geri yükle
settings-items-drag = Yeniden sıralamak için sürükleyin
settings-items-show = { $item } öğesini kenar çubuğunda göster
settings-items-of-gasho = Gasho’nun parçası
settings-items-of-plugin = { $plugin } eklentisi
settings-items-of-plugin-hidden = { $plugin } eklentisi · “Diğer araçlar” içinde
settings-items-more = Diğer araçlar
settings-items-more-holds = { $count } gizli öğe içerir. Her zaman “Ayarlar” üstündedir
settings-items-more-empty = Yalnızca gizli öğe varsa görünür
settings-items-last = Her zaman en sonda

settings-headings = Worktree başlıkları
settings-headings-description = Kenar çubuğunda worktree’ler “Kendi durumlarınız” seçeneğiyle gruplandığında kullanılan başlıklar. Başlıkları bu sırayla görmek için kenar çubuğundaki worktree listesinin ▤ menüsünü açıp “Kendi durumlarınız” seçeneğiyle gruplayın. Bir worktree’yi bir başlığın altına koymak için başlığın üzerine sürükleyin. Başlık altına koymadığınız ve başlığı silinen worktree’ler en sondaki “Diğer” altında listelenir. Başlıklar ve altlarındaki worktree’ler tüm cihazlarda aynıdır.
settings-headings-count = { $count } başlık
settings-headings-none = Henüz başlık yok. Tüm worktree’ler “Diğer” altında listelenir.
settings-headings-add = Başlık ekle
settings-headings-delete = Sil
settings-headings-too-long = Başlığın adı en fazla { $max } karakter olabilir.
settings-move-up = Yukarı taşı
settings-move-down = Aşağı taşı

## プラグイン

settings-plugins = Eklentiler
settings-plugins-words = eklenti ayarları
settings-orchestration-words = orkestratör roller rollere göre modeller adaylar Effort rol ekle kullanım sınırı azalan kullanım modellerin güçlü yönleri varsayılana dön

## バージョン

settings-versions = Sürümler
settings-versions-words = sürümler gasho-hub gasho-daemon gasho-gpui eklenti API kopyala güncelle
settings-versions-hub = Gasho sunucusu (gasho-hub)
settings-versions-build = Uygulama derlemesi
settings-versions-plugin-api = Eklenti API
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = Eklenti API { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Sürümleri kopyala
settings-versions-copied = Kopyalandı
settings-versions-update = { $version } sürümüne güncelle
settings-versions-newer = { $version } yayımlandı
settings-versions-open-updates = Cihazlar ekranındaki güncellemeleri aç

## ログ

settings-logs = Günlükler
settings-logs-words = log günlük kayıt hata uyarı dışa aktarma
settings-logs-source = Gösterilen günlük
settings-logs-level = Düzey
settings-logs-level-all = Tüm düzeyler
settings-logs-level-info = Bilgi ve üstü
settings-logs-level-warn = Uyarı ve üstü
settings-logs-level-error = Yalnızca hatalar
settings-logs-since = İlk gün
settings-logs-since-all = Baştan
settings-logs-since-day = Başlangıç: { $day }
settings-logs-until = Son gün
settings-logs-until-all = En yeniye kadar
settings-logs-until-day = Bitiş: { $day }
settings-logs-search = Sözcüklere göre filtrele
settings-logs-refresh = Yeniden yükle
settings-logs-export = Dışa aktar
settings-logs-offline = Bağlantı olmadığı için günlük okunamıyor.
settings-logs-outdated = Günlüğü okumak için şunları güncelleyin: { $programs }
settings-logs-off = Günlük tutma ayarlarda kapalı.
settings-logs-unreadable = Günlük okunamadı.
settings-logs-no-answer = Yanıt gelmedi.
settings-logs-none = Eşleşen satır yok.
settings-logs-empty = Henüz günlük yok.
settings-logs-end = Daha eski günlük yok.
settings-logs-searched = Buraya kadar eşleşen satır yok.
settings-logs-search-on = Aramaya devam et
settings-logs-skipped = Okunamayan satırlar: { $count }
settings-logs-saved = Kaydedildi: { $file }
settings-logs-not-saved = Kaydedilemedi: { $error }

## モニタ

settings-monitor = İzleme
settings-monitor-words = donanım izleme monitör CPU GPU bellek disk ağ yük kullanım
settings-monitor-every = Her 2 saniyede bir güncellenir
settings-monitor-outdated = Görmek için gasho-daemon’u ve Gasho sunucusunu güncelleyin.
settings-monitor-outdated-direct = Görmek için gasho-daemon’u güncelleyin.
settings-monitor-behind = Pencere başka bir pencerenin arkasındayken güncelleme duraklatılır.
settings-monitor-stopped = Güncelleme durdu.
settings-monitor-cores = { $count } çekirdek
settings-monitor-load = Yük { $load }
settings-monitor-disk = Disk
settings-monitor-network = Ağ
settings-monitor-read = Okuma { $speed }
settings-monitor-written = Yazma { $speed }
settings-monitor-received = Alınan { $speed }
settings-monitor-sent = Gönderilen { $speed }
settings-monitor-speed = { $amount }/sn
settings-monitor-highest = En yüksek { $speed }
settings-monitor-graph = Son 5 dakika: { $values }
settings-monitor-range = { $low } ile { $high } arası
settings-monitor-gpus-unreadable = GPU değerleri okunamıyor
settings-monitor-no-gpu = GPU yok
settings-monitor-gpu-driver = nvidia-smi kullanılamadığı için kullanım okunamıyor
settings-monitor-gpu-permission = İzin olmadığı için kullanım okunamıyor
settings-monitor-gpu-unsupported = Bu GPU’nun kullanımı okunamıyor
settings-monitor-unreadable = Okunamıyor
settings-monitor-disk-space-unreadable = Kullanılan alan okunamıyor
settings-monitor-disk-speed-unreadable = Okuma ve yazma hızı okunamıyor

## Errors

settings-file-missing = Ayar dosyası bulunamadı.
settings-not-saved = Kaydedilemedi: { $error }
settings-refused = Gasho sunucusu reddetti.
settings-no-answer = Yanıt gelmedi.
