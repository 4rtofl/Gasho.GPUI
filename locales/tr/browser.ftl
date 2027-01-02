# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = IntegratedBrowser’ı aç
browser-close = IntegratedBrowser’ı kapat
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = IntegratedBrowser’ı aç (kontrol { $agent } ajanında)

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

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Yorum ekle
browser-comment-end = Bitir (Esc)
browser-comment-hint = Yorum yazın
browser-comment-post-now = Hemen paylaş
browser-comment-post = Paylaş
browser-comment-put = Ekle
browser-comment-delete = Sil
browser-comment-maybe-sent = Gönderilmemiş olabilir
browser-comments-show = Yorum listesini göster
browser-comments-hide = Yorum listesini kapat
browser-comments-post-all = Tüm yorumları paylaş
browser-comments-post-all-now = Tümünü paylaş
browser-comments-count = { $count } yorum
browser-comments-none = Yorum yok.
browser-comments-not-sent = Yorumlar gönderilemedi
browser-comments-not-sent-why = Yorumlar gönderilemedi. { $why }
browser-session-takes-none = Şu anda bu oturuma bir şey gönderilemiyor.
browser-comments-answer-first = Önce soruyu veya izin isteğini cevaplayın, sonra paylaşın.
browser-comments-too-long = Tek seferde en fazla { $max } karakter gönderilebilir. Yorumları azaltın veya kısaltın.
browser-comment-post-now-not-kept = “Hemen paylaş” ayarı kaydedilemedi. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Ekran görüntüsünü konuşmaya ekle
browser-console-attach = Konuşmaya ekle
browser-console-errors = Konsol ({ $count } hata)
browser-console-empty = Henüz bir şey yok.

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = Kontrol { $agent } ajanında
browser-agent-held = Kontrol sizde. { $agent } bekliyor
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = Kontrolü al
# The button beside browser-agent-held.
browser-agent-give = { $agent } ajanına geri ver

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = “{ $name }” öğesini göster
browser-cursor-click-of = “{ $name }” öğesine tıkla
browser-cursor-click = Tıkla
browser-cursor-type-of = “{ $name }” içine yaz
browser-cursor-type = Yaz
browser-cursor-key-of = “{ $name }” içinde tuşa bas
browser-cursor-key = Tuşa bas
browser-cursor-scroll-of = “{ $name }” içinde kaydır
browser-cursor-scroll = Kaydır
browser-cursor-navigate-of = “{ $name }” sayfasını aç
browser-cursor-navigate = Sayfa aç
browser-cursor-read-of = “{ $name }” öğesini oku
browser-cursor-read = Sayfayı oku
browser-cursor-console-of = “{ $name }” için konsolu oku
browser-cursor-console = Konsolu oku
browser-cursor-screenshot-of = “{ $name }” için ekran görüntüsü al
browser-cursor-screenshot = Ekran görüntüsü al

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = Tarayıcı izni
browser-ask = { $site } sitesini kontrol et
# What senju-answer-session says under the pointer.
browser-ask-session-tip = Bu oturum boyunca { $site } sitesini tarayıcıda aç ve kontrol et

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Çerezler ve kayıtlı veriler silinsin mi?
browser-data-note = “{ $session }” oturumunun tarayıcısında açılan sitelerden çıkış yapılacak.
browser-data-clear-now = Sil
browser-data-clearing = Siliniyor…
browser-data-not-open = Tarayıcı açık değil.
