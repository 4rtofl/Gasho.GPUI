# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Dosyalar
files-new = Yeni dosya
files-new-tip = Bu klasörde yeni dosya oluştur
files-edit = Düzenle
files-edit-tip = Bu dosyayı düzenle
files-edit-read-only = Bu dosyaya yazılamıyor (salt okunur)
files-stop-editing = Vazgeç
files-save-tip = Kaydet (Ctrl+S, ⌘S)

## A new file

files-new-name = Yeni dosyanın adı (bu klasörde oluşturulur)
files-create = Oluştur
files-creating = Oluşturuluyor…
files-not-created = Dosya oluşturulamadı.
files-name-missing = Dosya için bir ad girin.
files-name-spaces = Dosya adı boşlukla başlayamaz veya bitemez.
files-name-not-allowed = Bu ad kullanılamaz.
files-name-slash = Adda / kullanılamaz. Dosyayı başka bir klasörde oluşturmak için önce o klasörü açın.
files-name-control = Dosya adında satır sonu veya denetim karakteri kullanılamaz.
files-name-long = Dosya adı çok uzun.

## The files of a folder

files-empty-folder = Bu klasör boş.
files-truncated = Ada göre ilk { $count } öğe gösteriliyor.
files-read-at = Yüklendi: { $time }
files-outside = Klasör dışında
files-outside-tip = Oturumun klasörünün dışına giden bağlantılar açılamaz.
files-broken-link = Bozuk bağlantı
files-cannot-open = Açılamıyor
files-unsaved = Kaydedilmedi

## A file

files-changed = Güncellendi: { $time }
files-lines = { $count } satır
files-crlf = Bu dosyanın satır sonları CRLF. Kaydedilince de CRLF kalır.
files-read-only = Salt okunur
files-unsaved-changes = Kaydedilmemiş değişiklikler var
files-saved = Kaydedildi ({ $time })
files-view = Önizleme
files-source = Metin
files-wrap = Satır kaydır
files-wrap-tip = Uzun satırları alt satıra kaydır
files-too-large = Bu dosya gösterilemeyecek kadar büyük ({ $size }). Metin en fazla 1 MB, görseller en fazla 5 MB olabilir.
files-not-text = Bu bir metin dosyası olmadığından (ikili dosya veya kodlaması UTF-8 değil) gösterilmiyor.
files-empty-file = Bu dosya boş.
files-encoding-auto = Otomatik
files-view-only = Yalnızca görüntüleme
files-view-only-tip = Yalnızca UTF-8 olarak doğru okunan dosyalar düzenlenip kaydedilebilir
files-crlf-view-only = Bu dosyada CRLF satır sonları var.
files-loading = Yükleniyor…
files-line-too-long = Bir satır çok uzun olduğundan metin gösterilmiyor. Kodlama yanlışsa yukarıdaki alandan başka birini seçin.
files-not-text-in-encoding = Dosya metin olarak okunamadığından gösterilmiyor. Yukarıdaki alandan başka bir kodlama seçmeyi deneyin.

## Saving a file

files-not-saved = Dosya kaydedilemedi.
files-conflict = Bu dosya, siz düzenlemeye başladıktan sonra değişti (Claude değiştirmiş olabilir). Üzerine yazarsanız bu değişiklikler kaybolur.
files-conflict-refused = Dosya kaydedilmedi. Siz düzenlemeye başladıktan sonra değişti (Claude değiştirmiş olabilir). Üzerine yazarsanız bu değişiklikler kaybolur.
files-overwrite = Üzerine yaz
files-discard-and-reload = Düzenlemeleri at ve yeniden yükle
files-discard-and-reload-question = Düzenlemeleriniz atılıp dosyanın şu anki hâli yüklensin mi?
files-discard-question = Kaydedilmemiş değişiklikleriniz atılıp düzenleme bitirilsin mi?
files-leave-title = Siteden ayrılmak istiyor musunuz?
files-leave-detail = Yaptığınız değişiklikler kaydedilmeyebilir.
files-leave = Ayrıl
files-view-not-kept = Dosyaların nasıl gösterileceği kaydedilemedi. { $error }

## A picture

files-image-loading = Görsel yükleniyor…
files-image-format = Bu biçimdeki görseller gösterilemiyor ({ $type }).
files-image-unreadable = Görselin verileri okunamadı.
files-image-not-decoded = Görselin kodu çözülemedi. { $error }
files-image-not-read = Görsel olarak okunamadığından gösterilmiyor.
files-image-too-large = Bu görsel gösterilemeyecek kadar büyük ({ $size }). Görseller en fazla 5 MB olabilir.
files-image-previous = Önceki görsel (←)
files-image-next = Sonraki görsel (→)
files-image-scale = Yakınlaştırma
files-image-fit = Sığdır
files-image-fit-tip = Görselin tamamının sığdığı boyuta dön

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Oturuma dön
files-panel-width-not-kept = Panelin genişliği kaydedilemedi. { $error }
files-session-not-found = Bu oturum bulunamıyor. Oturum sona ermiş veya { $name } üzerindeki gasho-daemon bağlı değil.
files-session-not-found-unnamed = Bu oturum bulunamıyor. Oturum sona ermiş veya bu iş sunucusundaki gasho-daemon bağlı değil.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = Kabuğu sonlandır
files-terminal-opening = Açılıyor…
files-terminal-reopen = Yeniden aç
files-terminal-reconnecting = Gasho sunucusuna yeniden bağlanılıyor…
files-terminal-exited = Kabuk sona erdi.
files-terminal-exited-code = Kabuk sona erdi (çıkış kodu { $code }).
files-terminal-exited-error = Terminal sona erdi: { $error }
files-terminal-not-opened = Terminal açılamadı.
files-terminal-hub-old = Bu gasho-hub terminalleri desteklemiyor. gasho-hub’ı güncelleyin.
files-terminal-not-permitted = { $plugin } eklentisinin terminal açma izni yok (gasho-plugin.json içindeki permissions).
files-terminal-server-unknown = Bu iş sunucusu tanınmıyor.
files-terminal-daemon-old = Bu iş sunucusundaki gasho-daemon, terminal açamayacak kadar eski. gasho-daemon’u güncelleyin.
files-terminal-no-session = Bu oturum iş sunucusunda yok.
