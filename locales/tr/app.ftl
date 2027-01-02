# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } tamamlandı
app-notification-error = { $session } bir hatayla durdu
app-notification-question = { $session } size bir soru soruyor
app-notification-plan = { $session } planını onaylamanızı bekliyor
app-notification-permission = { $session } izninizi bekliyor
app-notification-idle = { $session } yeni istem için hazır
app-notice-done = Tamamlandı
app-notice-permission = Sizi bekliyor
app-notice-idle = Yeni istem için hazır
app-notice-error = Bir hatayla durdu
app-notification-open = Aç

## Before the connection (src/ui/auth.rs)

app-connecting = Gasho sunucusuna bağlanılıyor…
app-connect-failed = Gasho sunucusuna bağlanılamıyor
app-connect-failed-note = Otomatik olarak yeniden deneniyor. URL’yi değiştirdiyseniz “Yeniden bağlan” düğmesine basın.
app-server-url = Sunucu URL’si
app-reconnect = Yeniden bağlan
app-register-again = Yeniden kaydet
app-register-title = Bu cihazı kaydet
app-register-note = Gasho’yu kullanmak için bu cihazı bir kayıt koduyla kaydedin.
app-registration-code = Kayıt kodu
app-device-name = Bu cihazın adı
app-code-how = Kayıt kodunu şu iki yoldan biriyle alın. Kod 10 dakika geçerlidir ve yalnızca bir kez kullanılabilir.
app-code-by-command = Gasho sunucusunda { $command } çalıştırın
app-code-by-device = Kayıtlı bir cihazda Gasho’nun Cihazlar ekranını açın
app-connects-to = Sunucu: { $url }
app-change-server = Değiştir

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Gasho sunucusu (gasho-hub) bu uygulamadan eski olduğundan bazı şeyler düzgün çalışmaz. Gasho sunucusunu Cihazlar ekranından güncelleyin.
app-outdated = GPUI uygulaması (gasho-gpui) Gasho sunucusundan eski olduğundan bazı şeyler düzgün çalışmaz. GPUI uygulamasını güncelleyin.
app-open-devices = Cihazlar ekranını aç
app-open-releases = GPUI uygulamasının sürümlerini aç
app-list-unread-newer = Gasho sunucusundan (gasho-hub) gelen yeni liste okunamadı. Önceki liste gösterildiğinden bazı bilgiler güncel değil.
app-list-unread-first = Gasho sunucusundan (gasho-hub) gelen liste okunamadı. Bu yüzden iş sunucuları ve oturumlar gösterilemiyor.
app-list-unread-update = { $told } GPUI uygulamasını ve Gasho sunucusunu en son sürümlerine güncelleyin.
app-list-unread = Liste okunamadı.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = { $version } sürümü kullanılabilir. Uygulamayı, yüklerken kullandığınız yöntemle güncelleyin.
app-update-by-package = { $version } sürümü kullanılabilir. Uygulamayı bu komutla güncelleyebilirsiniz.
app-update-move-app = { $version } sürümü kullanılabilir. Buradan güncellemek için { $app }.app uygulamasını Uygulamalar klasörüne taşıyıp yeniden açın.
app-update-downloading = { $version } sürümü indiriliyor (%{ $percent })
app-update-checking = { $version } sürümü denetleniyor…
app-update-ready = { $version } sürümü hazır. Uygulamayı yeniden açarsanız göndermediğiniz metinler kaybolur.
app-update-ready-unsaved = { $version } sürümü hazır. Uygulamayı yeniden açarsanız göndermediğiniz metinler ve kaydetmediğiniz dosya değişiklikleri kaybolur.
app-update-leave = Yeniden aç
app-update-leaving = { $version } sürümüyle yeniden açılıyor…
app-update-failed = { $version } sürümüne güncellenemedi. { $why }.
app-update-again = Tekrar dene
app-update-open-release = Sürüm sayfasını aç
app-update-did-not-start = { $version } sürümü başlamadığından { $this } sürümüne geri dönüldü.
app-update-not-put = { $version } sürümüne geçilemediğinden uygulama { $this } sürümüyle yeniden açıldı.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Ana sayfa
app-worktree-not-listed = Bu worktree kenar çubuğunda yok.
app-worktree-empty = Bu worktree’de oturum yok. Sekmelerin sağındaki + ile yeni bir oturum başlatın veya soldaki geçmişten bir konuşmayı yeniden açın.
app-worktree-empty-without-tabs = Bu worktree’de oturum yok. Yeni bir oturum başlatın veya üstteki satırın solundaki geçmişten bir konuşmayı yeniden açın.
app-worktree-of-registered = Bu, eklediğiniz bir deponun worktree’si olduğundan Git onu listelediği sürece kenar çubuğunda kalır.
app-worktree-of-registered-named = Bu, eklediğiniz bir deponun ({ $repo }) worktree’si olduğundan Git onu listelediği sürece kenar çubuğunda kalır.
app-worktree-forget = Kenar çubuğundan kaldır
app-session-starting = Oturum başlatılıyor. Birazdan görünecek.
app-session-not-gasho = Bu oturum Gasho’dan başlatılmadığı için gösterilmiyor.
app-session-missing = Bu oturum bulunamıyor. Oturum sona ermiş veya bu iş sunucusundaki gasho-daemon bağlı değil.
app-session-missing-on = Bu oturum bulunamıyor. Oturum sona ermiş veya { $server } üzerindeki gasho-daemon bağlı değil.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Worktree, oturum ve işlem ara
app-palette-none = “{ $query }” ile eşleşen bir şey yok
app-palette-move = Gezin
app-palette-run = Çalıştır
app-palette-toggle = Aç veya kapat
app-palette-actions = İşlemler
app-palette-pages = Sayfalar
app-palette-worktrees = Worktree’ler
app-palette-sessions = Oturumlar
app-palette-open-sidebar = Kenar çubuğunu aç
app-palette-fold-sidebar = Kenar çubuğunu daralt
app-palette-next = Sonraki worktree’ye git
app-palette-no-next = Bu, kenar çubuğundaki son worktree.
app-palette-previous = Önceki worktree’ye git
app-palette-no-previous = Bu, kenar çubuğundaki ilk worktree.
app-palette-next-session = Sonraki oturuma git
app-palette-no-next-session = Bu, kenar çubuğundaki son oturum.
app-palette-previous-session = Önceki oturuma git
app-palette-no-previous-session = Bu, kenar çubuğundaki ilk oturum.
app-palette-delete-session = Açık oturumu sil…
app-palette-no-session = Bir oturum açıkken kullanılabilir.
app-palette-new-session = Yeni oturum…
app-palette-repos = Depo ekle veya kaldır…
app-palette-clone = Depo klonla…
app-palette-settings = Ayarlar
app-palette-accounts = Hesaplar
app-palette-branch = Dal: { $branch }
app-palette-folder = Klasör: { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = Yeni başlığın adı
app-heading-name = Başlığın adı
app-filter-conversations = İsteme veya ilk satıra göre filtrele
app-search-settings = Ayarlarda ara
app-login-code = Kod
app-api-name = Örnek: Şirket içi çıkarım sunucusu
app-reaction-name = Örnek: epic-review
app-folder-name = Örnek: my-workspace
app-clone-repo = owner/name veya GitHub URL’si
app-clone-folder = Boşsa deponun adı
app-other-answer = Diğer (kendi sözlerinizle cevaplayın)
app-plan-feedback = Neyin değişmesi gerektiğini yazın, Claude yeniden plan yapsın
app-screen-feedback = Nedenini veya bunun yerine ne yapılacağını { $agent } için yazın (isteğe bağlı)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Kullanmak için { $server } üzerindeki ~/.qwen/ içinde bir model ve API anahtarı ayarlayın.
app-agent-needs-login = Kullanmak için { $server } üzerinde { $command } komutunu çalıştırın.
app-agent-not-checked = { $server } üzerindeki { $agent } denetlenemiyor.
app-launch-tip = { $action }: { $agent } (ajan seçmek için sağ tıklayın veya basılı tutun)
app-folder-missing = Bir klasör girin.
app-launched = Başlatıldı
app-launched-warning = Başlatıldı ({ $warning })
app-not-launched = Başlatılamadı.
app-not-launched-in = “{ $worktree }” içinde yeni oturum: { $why }
app-unknown-reason = nedeni bilinmiyor
app-register-folder-in-panel = Bu klasörü kenar çubuğundaki “Depo ekle” ile ekleyebilirsiniz.
app-register-folder-in-menu = Bu klasörü filtre menüsündeki “Depo ekle veya kaldır…” ile ekleyebilirsiniz.

## The open session (src/ui/mod.rs)

app-send-failed = Gönderilemedi
app-not-sent = Gönderilemedi.
app-task-not-stopped = Durdurulamadı.
app-not-answered = Cevap gönderilemedi.
app-cancel-failed = İptal edilemedi.
app-background-not-kept = Arka plan listesinin açık olup olmadığı kaydedilemedi. { $error }
app-skills-outdated = Bu iş sunucusundaki gasho-daemon, beceri öneremeyecek kadar eski. gasho-daemon’u güncelleyin.
app-skills-failed = Beceriler yüklenemedi: { $error }
app-skills-not-loaded = nedeni bilinmiyor
app-skills-loading = Beceriler yükleniyor…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = Bu oturumda dosya eklenemez.
app-attach-remove = Bu oturumda dosya eklenemez. Ekleri kaldırın.
app-attach-pick = Eklenecek dosyaları seçin
app-attach-pick-failed = Dosya seçici açılamadı: { $error }
app-save-where-failed = Kaydetme penceresi açılamadı: { $error }
app-file-saved = Kaydedildi: { $path }
app-file-not-saved = Kaydedilemedi: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Geçmiş konuşmalar yüklenemedi.
app-history-not-reopened = Konuşma yeniden açılamadı.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Çıkış yapılamadı: { $error }
app-worktree-not-moved = { $worktrees } taşınamadı ({ $reason }).
app-worktree-not-moved-first = “{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, “{ $worktree }”
app-sidebar-not-kept = Kenar çubuğunun durumu kaydedilemedi. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Kullanılabilir
app-agent-logged-out = Giriş yapılmadı
app-agent-unknown = Denetlenemedi
app-agy-missing = agy bulunamıyor (PATH’e koyun veya GASHO_AGY_BIN ile gösterin)
app-agy-hub-outdated = Kullanmak için Gasho sunucusunu { $version } veya sonraki bir sürüme güncelleyin

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Açık
app-ref-draft = Taslak
app-ref-done = Tamamlandı
app-ref-not-planned = Planlanmıyor
app-ref-merged = Birleştirildi
app-ref-closed = Kapatıldı
app-ref-issue-opened = { $date } tarihinde açtı
app-ref-pr-opened = { $date } tarihinde açtı
app-ref-pr-merged = · { $date } tarihinde kapatıldı
app-ref-files = { $count } dosya
app-ref-no-changes = Değişiklik yok
app-ref-sub-issues = Alt issue { $done }/{ $total }
app-ref-no-sub-issues = Alt issue yok
app-ref-comments = { $count } yorum
app-ref-closed-on = { $date } tarihinde kapatıldı
app-ref-missing = #{ $number } bulunamıyor
app-ref-failed = GitHub’dan yüklenemedi
app-ref-gh-logged-out = Bu makinede gh ile giriş yapılmamış. Görmek için bir terminalde gh auth login komutunu çalıştırın.
app-ref-rate-limit = API sınırına ulaşıldı. Bir süre sonra yeniden deneyin.
app-ref-gh-missing = Bu makinede gh yüklü değil.

## Small parts

app-resize-tip = Boyutlandırmak için sürükleyin (sıfırlamak için çift tıklayın)
app-undo = Geri al
app-badge = { $count } oturum sizi bekliyor
app-desktop-comment = { $name } masaüstü uygulaması

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Ayar dosyasının yeri belirlenemiyor ({ $variable } değişkenini ayarlayın)
app-config-failed = Ayar dosyası okunamıyor veya yazılamıyor: { $error }
app-settings-not-kept = Ayarlar kaydedilemedi. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Bu cihaz kayıtlı değil.
app-hub-shuts-out = Gasho sunucusu, bu cihazın ağından gelen bağlantılara izin vermiyor. Sunucunun ayarlarını (GASHO_ALLOW_NETS) denetleyin veya https:// ile başlayan bir URL kullanın.
app-hub-too-old = Bu gasho-hub çok eski. Protokolü { $protocol }; bu uygulama { $from }–{ $to } ile çalışır.
app-hub-too-new = Bu GPUI uygulaması çok eski. gasho-hub protokolü { $protocol }; bu uygulama { $from }–{ $to } ile çalışır.
app-hub-url = URL, http:// veya https:// ile başlamalıdır: { $url }
app-hub-not-there = { $url } bir Gasho sunucusu olarak yanıt vermiyor ({ $why }). { $then }
app-hub-not-where-told = { $url } adresinin yönlendirdiği { $hub } bir Gasho sunucusu olarak yanıt vermiyor ({ $why })
app-hub-unreachable = Gasho sunucusuna bağlanılamıyor.
app-hub-status = { $path } şunu döndürdü: { $status }
app-hub-status-alone = Gasho sunucusu şunu döndürdü: { $status }
app-hub-status-why = Gasho sunucusu { $status } döndürdü: { $why }
app-hub-odd-answer = { $path } adresinden gelen yanıt, Gasho sunucusu yanıtı biçiminde değil
app-hub-not-ok = { $path } şunu döndürdü: ok: false
app-hub-not-json = { $path } adresinden gelen yanıt, { "{" }"hub"{ "}" } içeren bir JSON değil
app-hub-not-url = { $path } içindeki hub bir URL değil: { $value }
app-hub-redirect-not-followed = Bu uygulama, { $path } adresinin yönlendirdiği yere kendiliğinden geçmez. Sunucuyu taşıdıysanız cihazı yeni URL ile yeniden kaydedin.
app-hub-not-followed = Bu uygulama, { $path } içinde belirtilen { $hub } adresine kendiliğinden geçmez. Sunucuyu taşıdıysanız cihazı yeni URL ile yeniden kaydedin.
app-hub-no-cookie = Gasho sunucusunun yanıtında gasho_device çerezi yok
app-hub-refused-too-often = Çok fazla deneme yapıldı. Birkaç dakika bekleyip kodu yeniden girin.
app-hub-refused-code = Kod yanlış, daha önce kullanılmış veya süresi dolmuş.
app-hub-refused = Hata ({ $status }): { $why }
app-hub-answer-unread = Yanıt okunamıyor: { $error }
app-hub-file-unread = Dosya okunamadı ({ $status })
app-hub-file-unread-why = Dosya okunamadı ({ $status }): { $why }
app-hub-file-cut = Dosyanın tamamı okunamadı: { $error }
app-hub-file-cut-or-changed = Bağlantı yarıda kesildi ya da dosya okunurken değişti
app-hub-file-size-unknown = Dosyanın boyutu öğrenilemedi
app-hub-file-refused = İş sunucusu bu dosyayı okuyamadı (403)
app-hub-file-gone = Dosya yok (silinmiş ya da taşınmış)
app-hub-file-offline = İş sunucusu çevrimdışı olduğundan dosya okunamadı (503)
app-hub-file-no-answer = İş sunucusu yanıt vermedi (504)
app-hub-file-too-large = Dosya çok büyük (sınır: { $limit } MiB)
app-hub-image-failed = Görsel okunamadı: { $error }
app-hub-image-unread = Görsel okunamadı ({ $status })
app-hub-download-failed = Dosya indirilemedi ({ $status })
app-hub-download-failed-why = Dosya indirilemedi ({ $status }): { $why }
app-hub-save-cut = Dosyanın tamamı kaydedilemedi: { $error }
app-hub-save-not-placed = Dosya kaydedileceği yere konulamadı: { $error }
app-hub-no-temporary = Geçici dosya oluşturulamadı
app-hub-no-temporary-why = Geçici dosya oluşturulamadı: { $error }
app-hub-no-connection = gasho-hub ile bağlantı kurulamıyor: { $error }
app-hub-component-refused = Bileşen indirilemedi ({ $status })
app-hub-component-refused-why = Bileşen indirilemedi ({ $status }): { $why }
app-hub-component-failed = Bileşen indirilemedi: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = Başka bir güncelleme sürüyor. Bitmesini bekleyin.
app-update-unreachable = İndirme kaynağına bağlanılamıyor: { $error }
app-update-status = İndirme kaynağı { $status } yanıtını döndürdü
app-update-answer-unread = İndirme kaynağından gelen yanıt okunamıyor: { $error }
app-update-cut = İndirme yarıda kesildi: { $error }
app-update-no-folder = Güncelleme için klasör oluşturulamıyor: { $error }
app-update-no-lock = Güncelleme kilidi alınamıyor: { $error }
app-update-not-written = İndirilen dosya kaydedilemiyor: { $error }
app-update-wrong-size = { $file } dosyasının boyutu { $came } B, ancak indirme kaynağına göre { $told } B olmalı
app-update-wrong-sha256 = { $file } dosyasının SHA-256 değeri indirme kaynağındakiyle eşleşmiyor
app-update-not-unpacked = { $file } arşivi açılamıyor: { $error }
app-update-bad-path = Arşivde bir bağlantı veya arşivin dışına çıkan bir yol var: { $path }
app-update-without-app = { $file } içinde bu uygulama yok
app-update-no-program = Arşivde çalıştırılabilir dosya yok
app-update-not-run = Yeni sürüm çalıştırılamıyor: { $error }
app-update-run-failed = Yeni sürüm çalıştırılamıyor ({ $status })
app-update-says-nothing = Yeni sürüm hangi uygulama olduğunu bildirmiyor
app-update-says-unread = Yeni sürümün yanıtı okunamıyor
app-update-other-app = Arşivin içeriği { $told } değil, { $found }
app-update-not-started = Güncelleme işlemi başlatılamıyor: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = { $url } adresine bağlanılamıyor: { $error }
app-ws-cookie = Kayıtlı erişim belirteci çereze konulamıyor
app-ws-no-wait = WebSocket için bekleme kurulamıyor: { $error }
app-ws-no-thread = WebSocket iş parçacığı başlatılamıyor: { $error }
app-ws-handshake = El sıkışma zaman aşımına uğradı
app-ws-ping = gasho-hub ping isteklerine yanıt vermiyor
app-ws-closed = gasho-hub bağlantıyı kapattı
app-ws-closed-code = gasho-hub bağlantıyı kapattı ({ $code })
app-ws-closed-why = gasho-hub bağlantıyı kapattı ({ $code }: { $reason })
app-ws-cut = gasho-hub ile bağlantı kesildi
app-ws-kind = Bu tür bir bağlantı için beklenemiyor
app-ws-address = { $host } için adres bulunamıyor
app-ws-full = gasho-hub mesaj almadığından gönderilemedi
app-ws-too-large = Mesaj çok büyük olduğundan gönderilemedi

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = Sayfada gashoHost yok
app-page-version = gashoHost sürümleri uyuşmuyor (sayfa: { $page }, bu uygulama: { $app })
app-page-stopped = Uygulama durdu: { $error }
app-page-no-reason = Sayfa bir neden bildirmedi
app-page-no-answer = Sayfa yanıt vermedi
app-direct-registers-both = Bu makinedeki gasho-daemon da birlikte kaydedilir; başlıklarınız ve ayarlarınız korunur.
app-direct-back = Kaydetmeden kullan
app-direct-moved = Bu makinedeki gasho-daemon bir Gasho sunucusuna kaydedildi. Kaldığınız yerden devam etmek için bu cihazı da kaydedin.
app-direct-not-registered = Bu makinedeki gasho-daemon kaydedilemedi: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Android uygulaması bir host sağlamadı
