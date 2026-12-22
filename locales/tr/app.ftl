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
app-notification-open = Aç

## Before the connection (src/ui/auth.rs)

app-connecting = gasho-hub’a bağlanılıyor…
app-connect-failed = gasho-hub’a bağlanılamıyor
app-connect-failed-note = Sunucunun URL’sini denetleyip yeniden bağlanın.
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

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Ana sayfa
app-worktree-not-listed = Bu worktree kenar çubuğunda yok.
app-worktree-empty = Bu worktree’de oturum yok. Sekmelerin sağındaki + ile yeni bir oturum başlatın veya soldaki geçmişten bir konuşmayı yeniden açın.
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

app-new-name = Yeni ad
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
app-no-server-launches = Oturum başlatabilecek iş sunucusu yok.
app-folder-missing = Bir klasör girin.
app-launched = Başlatıldı
app-launched-warning = Başlatıldı ({ $warning })
app-launch-failed = Başlatılamadı
app-launch-failed-why = Başlatılamadı: { $error }
app-not-launched = Başlatılamadı.
app-not-launched-in = “{ $worktree }” içinde yeni oturum: { $why }
app-unknown-reason = nedeni bilinmiyor
app-register-folder-in-panel = Bu klasörü kenar çubuğundaki “Depo ekle” ile ekleyebilirsiniz.
app-register-folder-in-menu = Bu klasörü filtre menüsündeki “Depo ekle veya kaldır…” ile ekleyebilirsiniz.

## The open session (src/ui/mod.rs)

app-result-lost = Sonuç gelmeden bağlantı kesildi. İletilmediyse yeniden gönderin.
app-refused = gasho-hub kabul etmedi: { $error }
app-send-failed = Gönderilemedi
app-send-failed-why = Gönderilemedi: { $error }
app-not-sent = Gönderilemedi.
app-sent-unknown = Gasho sunucusuyla bağlantı kesildiğinden isteminiz gönderilmemiş olabilir. Claude çalışırken ulaşan bir istem, iş bitince konuşmada görünür. Görünmezse mesaj kutusuna geri koyup yeniden gönderin.
app-sent-unknown-unread = Gasho sunucusuyla bağlantı kesildiğinden isteminiz gönderilmemiş olabilir. Claude çalışırken ulaşan bir istem, iş bitince konuşmada görünür. Bağlantı yokken konuşulanları yüklemek için yukarı kaydırın. Orada da yoksa mesaj kutusuna geri koyup yeniden gönderin.
app-hub-connection-lost = gasho-hub ile bağlantı kesildi.
app-resume-unknown = Bağlantı kesildiğinden oturum sürdürülememiş olabilir.
app-stopped = Yarıda kesildi
app-stop-failed = Yarıda kesilemedi
app-task-not-stopped = Durdurulamadı.
app-task-stop-failed = Durdurulamadı
app-not-answered = Cevap gönderilemedi.
app-cancel-failed = İptal edilemedi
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
app-history-read-failed = Geçmiş yüklenemedi. { $error }
app-history-resume-failed = Sürdürülemedi. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Çıkış yapılamadı: { $error }
app-not-marked-read = Okundu olarak işaretlenemedi: { $error }
app-worktree-not-moved = “{ $worktree }” taşınamadı ({ $reason }).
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

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Bu cihazın kaydı artık geçerli değil. Cihazı yeniden kaydedin.
app-hub-too-old = Bu gasho-hub çok eski. Protokolü { $protocol }; bu uygulama { $from }–{ $to } ile çalışır.
app-hub-too-new = Bu GPUI uygulaması çok eski. gasho-hub protokolü { $protocol }; bu uygulama { $from }–{ $to } ile çalışır.
app-hub-url = URL, http:// veya https:// ile başlamalıdır: { $url }
app-hub-not-there = { $url } gasho-hub olarak yanıt vermiyor ({ $why }). { $then }
app-hub-not-where-told = { $url } adresinin yönlendirdiği { $hub } gasho-hub olarak yanıt vermiyor ({ $why })
app-hub-no-answer = Bağlanılamıyor: { $error }
app-hub-unreachable = gasho-hub’a bağlanılamıyor: { $error }
app-hub-status = { $what } şunu döndürdü: { $status }
app-hub-status-why = gasho-hub { $status } döndürdü: { $why }
app-hub-odd-answer = { $path } adresinden gelen yanıt gasho-hub’a ait değil
app-hub-not-ok = { $path } şunu döndürdü: ok: false
app-hub-path-unread = { $path } okunamıyor: { $error }
app-hub-not-json = { $path } adresinden gelen yanıt, { "{" }"hub"{ "}" } içeren bir JSON değil
app-hub-not-url = { $path } içindeki hub bir URL değil: { $value }
app-hub-no-cookie = gasho-hub’ın yanıtında gasho_device çerezi yok
app-hub-answer-unread = Yanıt okunamıyor: { $error }
app-hub-file-unread = Dosya okunamadı ({ $status })
app-hub-file-unread-why = Dosya okunamadı ({ $status }): { $why }
app-hub-file-cut = Dosyanın tamamı okunamadı: { $error }
app-hub-file-too-large = Dosya çok büyük (sınır: { $limit } MiB)
app-hub-image-failed = Görsel okunamadı: { $error }
app-hub-image-unread = Görsel okunamadı ({ $status })
app-hub-download-failed = Dosya indirilemedi ({ $status })
app-hub-download-failed-why = Dosya indirilemedi ({ $status }): { $why }
app-hub-save-cut = Dosyanın tamamı kaydedilemedi: { $error }
app-hub-save-not-placed = Dosya kaydedileceği yere konulamadı: { $error }
app-hub-no-temporary = Geçici dosya oluşturulamadı
app-hub-no-temporary-why = Geçici dosya oluşturulamadı: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = { $url } adresine bağlanılamıyor: { $error }
app-ws-cookie = Kayıtlı erişim belirteci çereze konulamıyor
app-ws-no-wait = WebSocket için bekleme kurulamıyor: { $error }
app-ws-no-thread = WebSocket iş parçacığı başlatılamıyor: { $error }
app-ws-over = gasho-hub bağlantısı kapalı
app-ws-handshake = El sıkışma zaman aşımına uğradı
app-ws-ping = gasho-hub ping isteklerine yanıt vermiyor
app-ws-closed = gasho-hub bağlantıyı kapattı
app-ws-closed-code = gasho-hub bağlantıyı kapattı ({ $code })
app-ws-closed-why = gasho-hub bağlantıyı kapattı ({ $code }: { $reason })
app-ws-kind = Bu tür bir bağlantı için beklenemiyor
app-ws-address = { $host } için adres bulunamıyor
