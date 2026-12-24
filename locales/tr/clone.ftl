# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Yeni oturum başlat
clone-launch-note = Bir iş sunucusunda oturum başlatır. Oturuma Gasho’dan yazabilirsiniz.
clone-launch-note-claude = Bir iş sunucusunda { $command } başlatır. Oturuma Gasho’dan yazabilir, oturumu resmî uygulamadan da kullanabilirsiniz.
clone-launch-no-server = Oturum başlatabilecek iş sunucusu yok. Bağlı olan ve oturumlar için terminal açabilen bir iş sunucusu gerekir (gasho-daemon doctor çıktısındaki terminal satırına bakın).
clone-launch-server = İş sunucusu
clone-launch-name = Ad (isteğe bağlı)
clone-launch-name-claude = Ad (isteğe bağlı, resmî uygulamada görünür)
clone-launch-name-by-codex = Boşsa adı Codex verir
clone-launch-name-by-message = Boşsa ilk mesaj kullanılır
clone-launch-name-example = Örnek: Bobert araştırması
clone-launch-agent = Ajan
clone-launch-account-default = { $name } (varsayılan)
clone-launch-other-folder = Başka bir klasör gir…
clone-launch-folder-example = /home/rg/repos/… (mutlak yol)
clone-launch-folders-note = Listede, Claude Code’un güvendiği klasörler ve bunların üst klasörleri bulunur. Claude Code bir klasöre henüz güvenmiyorsa oturum orada başlamadan önce klasöre güvenip güvenmediğiniz sorulur.
clone-launch-folders-note-old = Listede, Claude Code’un zaten güvendiği klasörler bulunur. Başka bir klasör kullanmak için terminalde o klasöre geçip claude komutunu bir kez çalıştırın ve klasöre güvenin.
clone-launch-start = Başlat
clone-launch-starting = Başlatılıyor… (en fazla 30 saniye)
clone-launch-started = Oturum başladı.
clone-launch-open = Oturumu aç

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Klasör oluşturmak ve depo klonlamak için { $server } üzerindeki gasho-daemon’u 0.10.0 veya sonraki bir sürüme güncelleyin.
clone-launch-new-folder = Yeni klasör
clone-launch-from-github = GitHub’dan klonla
clone-launch-new-folder-name = Seçilen klasörde oluşturulacak klasörün adı
clone-launch-make = Oluştur
clone-launch-making = Oluşturuluyor…
clone-launch-made = Klasör oluşturuldu ve seçildi
clone-launch-not-made = Klasör oluşturulamadı.
clone-launch-repo = Depo (owner/name veya GitHub URL’si)
clone-launch-repo-example = Örnek: owner/repo
clone-launch-clone-name = Klasör adı (isteğe bağlı, boşsa deponun adı)
clone-launch-clone-name-empty = Deponun klonlanacağı klasör için bir ad girin.
clone-launch-clone-note = { $server } üzerindeki GitHub CLI ile { $command } komutunu çalıştırır. gh ile giriş yapılmış olmalıdır. Büyük depolar birkaç dakika sürer.
clone-launch-clone = Klonla
clone-launch-cloning = Klonlanıyor…
clone-launch-cloned = { $repo } klonlandı
clone-launch-pick-made = Bu klasörü kullan

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code bu klasöre henüz güvenmiyor
clone-trust-note = Güvenirseniz Claude Code bu klasördeki dosyaları okuyup yazabilir ve komut çalıştırabilir. Klasördeki ayarlar da kullanılır (.claude/settings.json içindeki izinler ve hook’lar gibi). Yalnızca kendi oluşturduğunuz klasörlere ve iyi bildiğiniz depolara güvenin. Claude Code seçiminizi hatırlar ve bu size bir daha sorulmaz.
clone-trust-warnings = Claude Code’un uyarıları
clone-trust-mcp = Klasörün .mcp.json dosyasında MCP sunucuları varsa Gasho bunları etkinleştirmez (oturum, bu sunucular kapalı olarak başlar).
clone-trust-start = Güven ve başlat

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Bir klasör adı girin.
clone-folder-name-spaces = Klasör adı boşlukla başlayamaz veya bitemez.
clone-folder-name-reserved = Bu ad kullanılamaz.
clone-folder-name-slash = Klasör adında / kullanılamaz.
clone-folder-name-control = Klasör adında satır sonu veya denetim karakteri kullanılamaz.
clone-folder-name-dash = Ad “-” ile başlayamaz.
clone-folder-name-long = Klasör adı çok uzun.
clone-repo-empty = Klonlanacak depoyu girin.
clone-repo-long = Deponun adı veya URL’si çok uzun.
clone-repo-form = Depoyu “owner/name” biçiminde veya GitHub URL’siyle girin.
clone-parent-empty = Deponun klonlanacağı klasörü girin.
clone-parent-not-absolute = Deponun klonlanacağı klasörün mutlak yolunu girin.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Klonlanacak depo (owner/name veya URL)
clone-search-place = Klasör arayın veya / ile başlayan yol girin
clone-search-name = Klasör adı
clone-step-repo = Depo
clone-step-place = Konum
clone-step-name = Ad
clone-step-clone = Klonla
clone-status-cloning = Klonlanıyor
clone-status-registering = Kenar çubuğuna ekleniyor
clone-status-done = Tamamlandı
clone-status-not-registered = Eklenemedi

## Its list where no working server can clone

clone-no-server = Klonlama yapabilecek iş sunucusu yok
clone-no-server-note = gasho-daemon’un 0.10.0 veya sonraki bir sürümünü çalıştıran, bağlı bir iş sunucusu gerekir.
clone-servers = İş sunucuları
clone-server-old = gasho-daemon 0.10.0 sürümünden eski

## Its list of the repositories

clone-repos-mine = GitHub depolarınız
clone-repos-loading = Yükleniyor
clone-repos-matching = Eşleşen depolar
clone-repos-no-match = Eşleşen depo yok. Yazdığınız depoyu doğrudan klonlamak için owner/name veya URL girin.
clone-repos-failed = Depolarınız alınamadı
clone-repos-failed-hint = Yazdığınız depoyu doğrudan klonlamak için owner/name veya URL girin.
clone-repo-typed = Tam olarak yazdığınız depoyu klonlar

## Its list of the folders to clone into

clone-place-typed = Yazdığınız klasör
clone-place-repos = İçinde eklediğiniz { $count } depo var
clone-place-holder = İçinde güvenilen { $count } klasör var
clone-place-trusted = Claude Code bu klasöre güveniyor
clone-place-no-match = Eşleşen klasör yok. Bir klasöre klonlamak için / ile başlayan yolunu girin.
clone-place-server-offline = Çevrimdışı, şu anda klonlayamaz
clone-place-server-old = Şu anda klonlayamaz: gasho-daemon 0.10.0 sürümünden eski

## Its folder's name

clone-name-at = Klonlanacak yer
clone-name-does = { $repo } deposunu { $server } üzerine klonlar
clone-name-taken = Bu klasör zaten var. Başka bir ad kullanın.
clone-name-server-offline = { $server } çevrimdışı olduğundan şu anda oraya klonlanamıyor. Başka bir konum seçin.
clone-name-server-old = { $server } üzerindeki gasho-daemon 0.10.0 sürümünden eski olduğundan şu anda oraya klonlanamıyor. Başka bir konum seçin.

## The clone as it goes, and how it ended

clone-stage-register = Kenar çubuğuna ekle
clone-stage-wait = Büyük depolar 10 dakikaya kadar sürebilir. Bitene kadar bu pencereyi kapatamazsınız.
clone-done-start = Burada oturum başlat
clone-failed = Klonlanamadı
clone-failed-unknown = Klonlanamadı.
clone-failed-again = Başka bir depo seç
clone-not-registered = Klonlandı ama eklenemedi
clone-not-registered-unknown = Nedeni bilinmiyor.
clone-not-registered-again = Yeniden eklemeyi dene

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Klonlanmamış olabilir
clone-lost-cloning-hub = Klonlama sırasında Gasho sunucusuyla bağlantı kesildi. Klonlama, iş sunucusunda hâlâ sürüyor olabilir.
clone-lost-cloning-server = Klonlama sırasında iş sunucusunun Gasho sunucusuyla bağlantısı kesildi. Klonlama orada hâlâ sürüyor olabilir.
clone-lost-cloning-hint = Klonlama bitince bu klasör oluşmuş olacak. { $register }
clone-lost-cloning-server-hint = Klonlama bitince bu klasör oluşmuş olacak. İş sunucusu yeniden bağlanana kadar bekleyin. { $register }
clone-lost-registering = Klonlandı ama eklenmemiş olabilir
clone-lost-registering-hub = Ekleme sırasında Gasho sunucusuyla bağlantı kesildi.
clone-lost-registering-server = Ekleme sırasında iş sunucusunun Gasho sunucusuyla bağlantısı kesildi.
clone-lost-registering-hint = Kenar çubuğundaki listede yok mu? { $register }
clone-lost-registering-server-hint = İş sunucusu yeniden bağlandıktan sonra da kenar çubuğundaki listede yok mu? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Klasör oluşturuldu: { $path }
clone-left-folder-not-made = Klasör oluşturulamadı: { $why }
clone-left-cloned = Klonlandı: { $path }
clone-left-not-cloned = Klonlanamadı: { $why }
clone-left-needs-trust = Claude Code bu klasöre güvenip güvenmediğinizi soruyor. Cevaplamak için oturumu yeniden başlatın.

## The panel that adds a repository, beside the worktrees' title

clone-add = Depo ekle
clone-add-search = Arayın veya / ile başlayan bir yol girin
clone-add-from-github = GitHub’dan klonla…
clone-add-offered = Eklenebilecek depolar
clone-add-typed = Yazdığınız klasör
clone-add-unreadable = Okunamayan depolar
clone-add-unregister = Kaldır
clone-add-done = Eklendi
clone-add-start = Oturum başlat
clone-add-registered = Zaten ekli
clone-add-failed = Eklenemedi.
clone-add-refused = { $name } eklenemedi: { $why }

## What the panel says in place of repositories

clone-add-no-server = İş sunucusu yok.
clone-add-none-connected = Bağlı iş sunucusu yok.
clone-add-server-offline = { $server } çevrimdışı. Bağlanınca depo ekleyebilirsiniz.
clone-add-server-old = { $server } üzerindeki gasho-daemon, depo ekleyemeyecek kadar eski. gasho-daemon’u güncelleyin.
clone-add-offers-old = { $server } üzerindeki gasho-daemon, depo öneremeyecek kadar eski. Önerileri görmek için gasho-daemon’u güncelleyin.
clone-add-no-match =
    Eşleşen depo yok.
    Listede olmayan bir klasörü eklemek için / ile başlayan yolunu girin.
clone-add-none-trusted =
    Claude Code’un güvendiği klasörlerde Git deposu yok.
    Başka bir klasör eklemek için / ile başlayan yolunu girin.
clone-add-all-registered =
    Bulunan tüm depolar zaten ekli.
    Başka bir klasör eklemek için / ile başlayan yolunu girin.

## The sidebar's list while it is empty

clone-add-none-yet = Henüz depo yok.
clone-add-none-shown = Gösterilecek depo yok.
