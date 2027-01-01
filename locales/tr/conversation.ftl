# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count } araç çağrısı
conversation-tool-input = Girdi
conversation-tool-result = Sonuç ({ $count } karakter)
conversation-tool-error = Hata ({ $count } karakter)
conversation-tool-result-label = Sonuç
conversation-tool-no-result = (Henüz yok)
conversation-tool-no-output = (Çıktı yok)
conversation-tool-failed = Hata
conversation-tools-failed = { $count } hata
conversation-subagent = Alt ajan
conversation-copy = Kopyala
conversation-copied = Kopyalandı

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = “{ $server }” iş sunucusu çevrimdışı. Bağlanınca devamı yüklenecek.
conversation-not-loaded = Konuşma yüklenemedi: { $error }
conversation-empty = Henüz mesaj yok
conversation-loading-older = Önceki mesajlar yükleniyor…

## Lines of the conversation

conversation-unreadable = Bu satır gösterilemiyor
conversation-interrupted = Yarıda kesildi
conversation-summarized = Konuşma özetlendi
conversation-link-disabled = Bağlantı güvenlik için devre dışı bırakıldı

## What the person sent

conversation-sent = Gönderdiğiniz mesajlar
conversation-image = Görsel
conversation-pending-command = Çalıştırılmayı bekliyor (iş bitince)
conversation-pending-running = Çalıştırılıyor…
conversation-pending-message = Gönderilmeyi bekliyor (iş bitince)
conversation-pending-step = Gönderilmeyi bekliyor (şu anki adımdan sonra)

## Files and images

conversation-press-to-show = { $name } (görüntülemek için tıklayın)
conversation-press-to-save = { $name } (kaydetmek için tıklayın)
conversation-press-to-enlarge = { $name } (büyütmek için tıklayın)
conversation-files-offline = İş sunucusu çevrimdışı olduğundan dosyalar kaydedilemiyor.
conversation-media-offline = İş sunucusu çevrimdışı olduğundan görseller ve videolar gösterilemiyor.
conversation-media-files-offline = İş sunucusu çevrimdışı olduğundan görseller ve videolar gösterilemiyor, dosyalar kaydedilemiyor.
conversation-files-not-sent = Gönderilemedi: { $error }
conversation-no-reason = (nedeni kaydedilmemiş)
conversation-image-named = Görsel: { $name }
conversation-image-unsupported = { $name }: Bu biçim gösterilemiyor ({ $type })
conversation-image-missing = { $name }: Gösterilemiyor (dosya silinmiş veya taşınmış olabilir)
conversation-type-unknown = türü bilinmiyor

## An image over the whole window

conversation-viewer-previous = Önceki (←)
conversation-viewer-next = Sonraki (→)
conversation-viewer-unsupported = Bu biçim gösterilemiyor ({ $type })
conversation-viewer-missing = Gösterilemiyor (dosya silinmiş veya taşınmış olabilir)
conversation-viewer-unreadable = Görsel okunamadı. Dosya artık mevcut olmayabilir veya iş sunucusu bağlı olmayabilir.
conversation-viewer-scale = Yakınlaştırma
conversation-viewer-fit = Sığdır
conversation-viewer-fit-tip = Görselin tamamını sığdır
conversation-subtasks = Verilen işler
conversation-subtask-open = Aç
conversation-subtask-stop = Durdur
conversation-subtask-stopping = Durduruluyor…
conversation-subtask-stop-tip = Bu işi yarıda keser. Konuşma kalır ve daha sonra açılabilir
conversation-subtask-not-stopped = Durdurulamadı
conversation-subtask-full = Tam ekranda aç
conversation-subtasks-given = Devredilen görevler: { $count }
conversation-subtask-working = Çalışıyor
conversation-subtask-done = Tamamlandı
conversation-subtask-stopped = Durduruldu
conversation-subtask-unfinished = Tamamlanmadı
conversation-subtask-not-started = Başlatılamadı: { $error }
conversation-subtasks-used = İş verilen ajanlar
conversation-subtasks-more = { $count } tane daha
