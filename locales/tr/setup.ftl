# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The server setup.

## The first page, and the one to choose how to set Gasho up on

setup-start = Başla
setup-method = Kurulum yöntemi
setup-method-note = Sunucu kurulumunu istediğiniz zaman yapabilirsiniz.
setup-quick = Hızlı kurulum
setup-quick-note-mac = Gasho’yu bu Mac’e kurar.
setup-quick-note-pc = Gasho’yu bu PC’ye kurar.
setup-servers = Sunucu kurulumu
setup-servers-note = Sunucularınıza SSH ile bağlanır ve Gasho’yu kurar.
setup-have-server = Zaten bir Gasho sunucunuz var mı?
setup-daemon-stopped = Daemon çalışmıyor
setup-daemon-not-ready = Daemon hazırlanamadı.
setup-back = Kuruluma dön

## The machines

setup-step-machines = Makineler
setup-step-software = Diğer yazılımlar
setup-machines-title = Ajanların çalışacağı makineler
setup-machines-note = Ajanların çalışma alanı olacak makineleri SSH ile ekleyin.
setup-machines-none = Daha önce bağlandığınız bir makine bulunamadı.
setup-machine-add = Makine ekle
setup-os-unknown = İşletim sistemi bilinmiyor
setup-connecting = Bağlanılıyor
setup-ssh-unreachable = { $host } adresine bağlanılamıyor. Adresi ve orada bir SSH sunucusunun çalışıp çalışmadığını denetleyin.
setup-next = İleri

## Adding a machine

setup-add-title = Makine ekle
setup-add-name = Görünen ad
setup-add-host = Ana makine adı
setup-add-more = Gelişmiş ayarlar
setup-add-port = Bağlantı noktası (isteğe bağlı)
setup-add = Ekle
setup-add-required = Görünen adı ve ana makine adını girin.
setup-port-invalid = 1 ile 65535 arasında bir bağlantı noktası numarası girin.
setup-add-already = { $host } zaten eklendi.

## Editing how a machine is connected to

setup-edit = Bağlantıyı düzenle
setup-edit-user = Kullanıcı adı
setup-edit-address = Makine adresi
setup-edit-port = Bağlantı noktası
setup-edit-rejoins = Kaydettiğinizde yeni bilgilerle yeniden bağlanılır.
setup-edit-required = Kullanıcı adını ve makine adresini girin.
setup-edit-listed = { $host } zaten listede.

## Connecting to a machine

setup-connect-title = Makineye bağlan
setup-ssh-going = SSH ile bağlanılıyor…
setup-trust = Bu makineye ilk kez bağlanılıyor. Parmak izini denetleyin. Bağlantı sürdürülsün mü?
setup-trust-yes = Evet
setup-trust-no = Hayır
setup-checking = Denetleniyor
setup-print-write = Parmak izini gir
setup-print-label = Makinede bulduğunuz parmak izi
setup-print-match = Karşılaştır ve bağlan
setup-print-required = Parmak izini girin.
setup-print-differs = Parmak izleri eşleşmiyor.
setup-password = Parola
setup-connect = Bağlan
setup-password-required = Parolayı girin.
setup-password-wrong = Parola yanlış. Yeniden girin.
setup-refused = SSH anahtarıyla bağlanılamadı ve makine parolayla bağlanmaya izin vermiyor.
setup-refused-mac = Bu Mac’in açık anahtarını makineye kaydedin, ardından yeniden bağlanın.
setup-refused-pc = Bu PC’nin açık anahtarını makineye kaydedin, ardından yeniden bağlanın.

## What is to be installed, before it is

setup-confirm-title = Yüklemeyi onayla
setup-confirm-daemon = Daemon yüklenecek makineler
setup-confirm-daemon-note = Daemon, Gasho’nun ajanları kontrol edebilmesi için sürekli çalışan bir uygulamadır.
setup-confirm-windows = Daemon, Windows makinelerine SSH ile yüklenemez.
setup-relay = Aktarma sunucusu
setup-relay-note = Gasho için tüm Daemon’ları bir araya getiren bir aktarma sunucusu gerekir.
setup-relay-windows = Windows makinesine aktarma sunucusunu kendiniz yüklersiniz. Bu dosyayı seçtiğiniz makinede açın. Diğer makinelerin bağlanabilmesi için o makinedeki Windows Güvenlik Duvarı’nda TCP 7742 bağlantı noktasına izin verin.
setup-relay-windows-off = Aktarma sunucusu { $machine } üzerinde çalışmıyor. İndirdiğiniz dosyayı o makinede açıp yeniden deneyin.
setup-relay-best = Önerilen
setup-relay-find = Makine ara
setup-relay-none = Makine bulunamadı.
setup-install = Yükle
setup-terminal-run = { $machine } üzerindeki bir terminalde şu komutu çalıştırın.

## The agents, Git and the GitHub CLI

setup-software-title = Diğer yazılımları yükle
setup-software-none = Claude Code, Codex, Antigravity ve Qwen Code araçlarından en az biri gerekir.
setup-install-all = Tümüne yükle
setup-login = Giriş yap
setup-git-set = Ayarla
setup-choose-machine = { $product } için makine seç
setup-do-install = { $machine } üzerine yükle
setup-do-login = { $machine } üzerinde giriş yap
setup-do-git = { $machine } üzerinde ayarla
setup-waiting = Bekliyor
setup-installing = Yükleniyor
setup-failed = Başarısız
setup-logged-in = Giriş yapıldı
setup-git-done = Ayarlandı
setup-optional = İsteğe bağlı
setup-left = { $count } makine kaldı
setup-installing-on = { $machines } üzerine yükleniyor
setup-core-installing = Aktarma sunucusu ve Daemon yükleniyor
setup-not-installed = { $machine } üzerine yüklenemedi: { $product }
setup-relay-unreachable = { $host } adresine bağlanılamıyor. Adresi ve aktarma sunucusunun çalışıp çalışmadığını denetleyin.
setup-relay-shut-out = { $host } adresindeki aktarma sunucusu Tailscale üzerinden gelen bağlantıları kabul etmiyor. O makinedeki ~/.config/gasho/hub.env dosyasına GASHO_ALLOW_NETS=lan,tailscale ekleyin ve gasho-hub’ı yeniden başlatın.
setup-relay-another = { $server }, seçtiğiniz aktarma sunucusu değil. Adresi denetleyin.
setup-daemon-left = { $machine } üzerindeki Daemon kaydı kaldırılamadı. Daemon’u oradaki bir terminalde durdurun.
setup-open = Gasho’yu aç
setup-quick-title-mac = Bu Mac’te Gasho
setup-quick-title-pc = Bu PC’de Gasho
setup-quick-installing-mac = Bu Mac’e yükleniyor
setup-quick-installing-pc = Bu PC’ye yükleniyor
setup-quick-agent = Bir ajan yükle
setup-quick-failed = { $count ->
    [one] { $count } öğe yüklenemedi
   *[other] { $count } öğe yüklenemedi
}

## The terms agreed to before a product is installed

setup-terms-title = { $product } yazılımını yükle
setup-terms-note = Yükleyerek aşağıdaki koşulları kabul etmiş olursunuz.
setup-terms-on = Yüklenecek makineler: { $machines }
setup-terms-use = Kullanım koşulları
setup-terms-commercial = Ticari kullanım koşulları
setup-terms-consumer = Tüketici koşulları
setup-terms-open = { $terms } sayfasını aç ({ $maker })
setup-agree = Kabul et ve yükle

## Logging in, and Git

setup-login-title = { $machine } üzerinde { $product } için giriş yap
setup-quick-login = { $product } için giriş yap
setup-login-next = Sırada { $machines } üzerinde giriş yapmak var.
setup-git-title = Git’i ayarla
setup-git-note = Bu ad ve e-posta adresi commit’lerinize kaydedilir.
setup-git-on = Makineler: { $machines }
setup-git-name = Ad
setup-git-email = E-posta adresi
setup-git-required = Adı ve e-posta adresini girin.
setup-git-email-invalid = E-posta adresinin biçimini denetleyin.

## The server the person has already

setup-hub-title = Aktarma sunucusuna bağlan
setup-hub-address = Aktarma sunucusunun adresi
setup-hub-required = Aktarma sunucusunun adresini girin.
setup-hub-invalid = Adresin biçimini denetleyin.
