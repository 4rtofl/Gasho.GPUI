# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = IntegratedBrowser’ı aç
browser-close = IntegratedBrowser’ı kapat

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Yeni sekme
browser-close-tab = Sekmeyi kapat
browser-widen = Konuşmanın üzerine genişlet
browser-put-beside = Konuşmanın yanına geri al
browser-go-forward = İleri
browser-stop-loading = Durdur
browser-more-actions = Diğer
browser-address-hint = URL veya port numarası

## The menu

browser-page-width = Sayfa genişliği
browser-width-of-panel = Panel genişliği
browser-width-of-tablet = Tablet
browser-width-of-phone = Telefon
browser-open-in-default = Varsayılan tarayıcıda aç
browser-clear-site-data = Çerezleri ve kayıtlı verileri sil

## The pages offered

browser-ports = Kullanılan portlar
browser-ports-of = { $server } üzerinde kullanılan portlar
browser-recent-pages = Son sayfalar

## Why there is no page

browser-starting = Tarayıcı açılıyor…
browser-not-opened = Tarayıcı açılamadı
browser-no-chromium = Chromium yüklü değil
browser-needs-chromium = Tarayıcıyı kullanmak için { $server } üzerine Chromium indirilmesi gerekiyor.
browser-fetch-chromium = Chromium’u indir
browser-fetching-chromium = Chromium indiriliyor
browser-unreachable = { $place } adresine bağlanılamıyor
browser-port-unused = { $server } üzerinde bu portu dinleyen bir program yok.
browser-open-place = { $place } adresini aç
browser-reconnecting = Gasho sunucusuna yeniden bağlanılıyor…
browser-server-unknown = Bu iş sunucusu hakkında bilgi yok.
browser-old-daemon = Bu iş sunucusundaki gasho-daemon, tarayıcı açmak için çok eski. gasho-daemon’u güncelleyin.
browser-session-gone = Bu oturum iş sunucusunda yok.

## Errors

browser-only-web = Yalnızca http ve https adresleri açılabilir.
browser-address-unreadable = Bu adres okunamıyor.
browser-address-too-long = Bu adres çok uzun.
browser-not-copied = Kopyalanamadı. { $error }
browser-copied-in-part = Seçilen metin uzun olduğundan yalnızca ilk 100.000 karakter kopyalandı.
browser-paste-too-long = Yapıştırılacak metin çok uzun (en fazla 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = Yalnızca ilk { $count } seçenek gösteriliyor

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Çerezler ve kayıtlı veriler silinsin mi?
browser-data-note = “{ $session }” oturumunun tarayıcısında açılan sitelerden çıkış yapılacak.
browser-data-clear-now = Sil
browser-data-clearing = Siliniyor…
browser-data-not-open = Tarayıcı açık değil.
