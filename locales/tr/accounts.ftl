# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Hesaplar
accounts-note = Her iş sunucusundaki hesaplar: Claude Code, Codex, Antigravity ve API bağlantıları.
accounts-note-two-agents = Her iş sunucusundaki Claude Code ve Codex hesapları.
accounts-no-machines = Henüz iş sunucusu yok.
accounts-awaiting-machines = İş sunucularının listesi bekleniyor…
accounts-no-agents = Claude Code veya Codex bulunamadı.
accounts-agents-untold = Bu gasho-daemon, ajanlarının durumunu bildirmiyor.
accounts-daemon-too-old = Bu gasho-daemon, bu ekrandan giriş yapmayı ve hesap değiştirmeyi desteklemiyor. Kullanmak için güncelleyin.
accounts-log-in-by-command = Giriş yapmak için bu komutu iş sunucusunda çalıştırın.
accounts-none = Hesap yok.
accounts-none-add = Hesap yok. + ile ekleyin.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API bağlantısı
accounts-how-claude = Tarayıcıda giriş yapıp kodu yapıştırın
accounts-how-codex = Tarayıcıda cihaz kodunu girin
accounts-how-antigravity = Google ile giriş yapıp kodu yapıştırın
accounts-how-api = URL, model ve API anahtarı kaydedin

## An account

accounts-home = Bu makinedeki mevcut giriş
accounts-no-address = Adresi bilinmeyen hesap
accounts-this-one = Bu hesap
accounts-state-ready = Kullanıma hazır
accounts-state-logged-out = Giriş yapılmadı
accounts-state-unchecked = Durumu denetlenemedi
accounts-state-unknown = Durumu bilinmiyor
accounts-no-limits = Claude.ai planı değil, kullanım sınırı yok
accounts-reading-usage = Kullanım yükleniyor…

## The buttons of the list

accounts-add = Hesap ekle
accounts-log-in = Giriş yap
accounts-log-out = Çıkış yap
accounts-make-default = Varsayılan yap

## What is asked before it is done

accounts-ask-switch = Şu anda { $count } Codex turu çalışıyor. Hesabı değiştirmek Codex’i yeniden başlatır ve çalışan turları durdurur. Yine de değiştirilsin mi?
accounts-ask-log-out = { $name } için çıkış yapılsın mı?
accounts-ask-log-out-default = { $name } için çıkış yapılsın mı? Varsayılan hesap bu olduğundan, çıkıştan sonra bu makinedeki mevcut giriş varsayılan olur.
accounts-ask-log-out-of = { $name } ({ $provider }) için çıkış yapılsın mı?
accounts-ask-log-out-in-use = { $name } aşağıdaki oturumlarda kullanılıyor. Çıkış yaparsanız bu oturumlar bu hesapla devam edemez. Yine de çıkış yapılsın mı?
accounts-ask-remove-api = “{ $name }” API bağlantısı kaldırılsın mı? Anahtarı da bu makineden silinir.
accounts-ask-remove-api-in-use = “{ $name }” API bağlantısı aşağıdaki oturumlarda kullanılıyor. Kaldırırsanız bu oturumlar bu bağlantıyla devam edemez. Yine de kaldırılsın mı?
accounts-switch-now = Durdur ve değiştir
accounts-log-out-now = Çıkış yap
accounts-remove-now = Kaldır

## What was done, under the accounts

accounts-logged-in = Giriş yapıldı.
accounts-logged-out = { $name } için çıkış yapıldı.
accounts-removed = { $name } kaldırıldı.
accounts-added = { $name } eklendi.
accounts-cvp-on = { $name } için CVP açıldı. Bu hesabın Opus, Sonnet ve Mythos oturumlarında model adının yanında “CVP” gösterilir.
accounts-cvp-off = { $name } için CVP kapatıldı.
accounts-switched = { $name } artık geçerli hesap. Yeni oturumlar bu hesabı kullanacak.
accounts-switched-stopped = { $name } artık geçerli hesap. { $count } Codex turu durduruldu.
accounts-default-set = { $name } artık { $provider } için varsayılan. Yeni oturumlar bu hesabı kullanacak.
accounts-default-set-stopped = { $name } artık { $provider } için varsayılan. { $count } Codex turu durduruldu.
accounts-failed = İşlem yapılamadı.

## A login under way

accounts-open-login-page = Giriş sayfasını aç
accounts-copy-url = URL’yi kopyala
accounts-login-page = 1. Giriş sayfasını açıp giriş yapın.
accounts-login-enter-code = 2. Sayfada bu kodu girin.
accounts-login-paste-code = 2. Giriş yaptıktan sonra sayfada gösterilen kodu yapıştırın.
accounts-code = Kod
accounts-send-code = Gönder
accounts-login-waiting = Girişin tamamlanması bekleniyor…
accounts-cancel-login = İptal

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = { $provider } hesabı ekle
accounts-add-api-title = API bağlantısı kaydet
accounts-add-saved-on = { $machine } üzerinde saklanacak
accounts-add-done = { $detail } eklendi
accounts-step-page = Giriş sayfasını açıp giriş yapın
accounts-step-google = Google hesabınızla giriş yapın
accounts-step-enter-code = Sayfada bu kodu girin
accounts-step-paste-code = Giriş yaptıktan sonra sayfada gösterilen kodu yapıştırın
accounts-step-paste-code-google = Sayfada gösterilen yetkilendirme kodunu yapıştırın
accounts-step-wait = Girişin tamamlanmasını bekleyin
accounts-login-starting = Giriş başlatılıyor…
accounts-login-again = Yeniden başlat
accounts-login-not-started = Giriş başlatılamadı.
accounts-code-refused = Kod kabul edilmedi.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = Anthropic uyumlu bir API’nin URL’si
accounts-api-model = Model adı
accounts-api-context = Bağlam (isteğe bağlı)
accounts-api-key = API anahtarı
accounts-api-key-note = Yalnızca bu iş sunucusuna kaydedilir. Gasho sunucusunda saklanmaz.
accounts-api-key-show = Anahtarı göster
accounts-api-key-hide = Anahtarı gizle
accounts-api-name-wrong = Ad 1–{ $max } karakter olmalı ve denetim karakteri içermemelidir.
accounts-api-model-wrong = Model adı 1–{ $max } karakter olmalı ve denetim karakteri içermemelidir.
accounts-api-context-wrong = Bağlam 1–{ $max } token olmalıdır.
accounts-api-key-wrong = API anahtarı 1–{ $max } baytlık tek bir satır olmalı, boşluk veya denetim karakteri içermemelidir.
accounts-api-url-wrong = URL geçerli değil.
accounts-api-url-scheme = URL, https:// veya http:// ile başlamalıdır.
accounts-api-url-login = URL, kullanıcı adı veya parola içeremez.
accounts-api-url-far = http URL’leri yalnızca bu makine, özel adresler ve Tailscale adresleri için kullanılabilir. Diğerleri için https kullanın.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Hesap değiştir
accounts-switch-about = Bu oturumu duraklatır ve aynı konuşmayı seçtiğiniz hesapla sürdürür. İstem önbelleği kaybolduğundan sonraki yanıt daha uzun sürer ve kullanım sınırınızı daha hızlı tüketir.
accounts-switch-about-paused = Bu oturum duraklatıldı. Bir sonraki sürdürülüşünde seçtiğiniz hesabı kullanacak.
accounts-switch-current = Geçerli hesap: { $name }
accounts-switch-run = Değiştir
accounts-switch-running = Değiştiriliyor…
accounts-switch-failed = Hesap değiştirilemedi.
accounts-switch-not-claude = Hesap yalnızca Claude Code oturumlarında değiştirilebilir.
accounts-switch-api-stays = API bağlantısıyla çalışan bir konuşmada başka bir hesaba geçilemez (içeriği farklı bir hizmete gönderilmesin diye).
accounts-switch-in-turn = Tur sürerken hesap değiştirilemez. Oturum yeni istem için hazır olunca değiştirin.
accounts-switch-input-waits = Gönderilme sırasını bekleyen bir istem var. İstem gönderilip oturum yeni istem için hazır olunca değiştirin.
accounts-switch-background = Arka planda çalışan işler var. Bittiklerinde veya siz durdurduğunuzda değiştirin.
accounts-switch-no-target = Geçilebilecek bir hesap yok. Hesaplar ekranından giriş yapın.
