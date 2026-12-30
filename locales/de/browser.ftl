# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = IntegratedBrowser öffnen
browser-close = IntegratedBrowser schließen

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Neuer Tab
browser-close-tab = Tab schließen
browser-widen = Über die Unterhaltung erweitern
browser-put-beside = Wieder neben die Unterhaltung setzen
browser-go-forward = Vorwärts
browser-stop-loading = Anhalten
browser-more-actions = Mehr
browser-address-hint = URL oder Portnummer

## The menu

browser-page-width = Seitenbreite
browser-width-of-panel = Panelbreite
browser-width-of-tablet = Tablet
browser-width-of-phone = Smartphone
browser-open-in-default = Im Standardbrowser öffnen
browser-clear-site-data = Cookies und gespeicherte Daten löschen

## The pages offered

browser-ports = Verwendete Ports
browser-ports-of = Verwendete Ports auf { $server }
browser-recent-pages = Zuletzt geöffnete Seiten

## Why there is no page

browser-starting = Browser wird geöffnet …
browser-not-opened = Browser konnte nicht geöffnet werden
browser-no-chromium = Chromium ist nicht installiert
browser-needs-chromium = Für den Browser muss Chromium auf { $server } heruntergeladen werden.
browser-fetch-chromium = Chromium herunterladen
browser-fetching-chromium = Chromium wird heruntergeladen
browser-unreachable = Keine Verbindung zu { $place } möglich
browser-port-unused = Auf { $server } lauscht kein Programm an diesem Port.
browser-open-place = { $place } öffnen
browser-reconnecting = Verbindung zum Gasho-Server wird wiederhergestellt …
browser-server-unknown = Über diesen Arbeitsserver ist nichts bekannt.
browser-old-daemon = gasho-daemon auf diesem Arbeitsserver ist zu alt, um einen Browser zu öffnen. Bitte gasho-daemon aktualisieren.
browser-session-gone = Diese Sitzung ist auf dem Arbeitsserver nicht vorhanden.

## Errors

browser-only-web = Nur Adressen mit http und https können geöffnet werden.
browser-address-unreadable = Diese Adresse kann nicht gelesen werden.
browser-address-too-long = Diese Adresse ist zu lang.
browser-not-copied = Kopieren fehlgeschlagen. { $error }
browser-copied-in-part = Der ausgewählte Text ist lang, daher wurden nur die ersten 100.000 Zeichen kopiert.
browser-paste-too-long = Der einzufügende Text ist zu lang (höchstens 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Nur die erste Option wird angezeigt
   *[other] Nur die ersten { $count } Optionen werden angezeigt
}

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Kommentar hinzufügen
browser-comment-end = Beenden (Esc)
browser-comment-hint = Kommentar schreiben
browser-comment-post-now = Sofort posten
browser-comment-post = Posten
browser-comment-put = Hinzufügen
browser-comment-delete = Löschen
browser-comment-maybe-sent = Möglicherweise nicht gesendet
browser-comments-show = Kommentarstapel anzeigen
browser-comments-hide = Kommentarstapel schließen
browser-comments-post-all = Alle Kommentare posten
browser-comments-post-all-now = Alle posten
browser-comments-count = { $count ->
    [one] { $count } Kommentar
   *[other] { $count } Kommentare
}
browser-comments-none = Keine Kommentare vorhanden.
browser-comments-not-sent = Kommentare konnten nicht gesendet werden
browser-comments-not-sent-why = Kommentare konnten nicht gesendet werden. { $why }
browser-session-takes-none = An diese Sitzung kann gerade nichts gesendet werden.
browser-comments-answer-first = Bitte zuerst die Frage oder Berechtigungsanfrage beantworten, dann posten.
browser-comments-too-long = Es können höchstens { $max } Zeichen auf einmal gesendet werden. Bitte Kommentare entfernen oder kürzen.
browser-comment-post-now-not-kept = Die Einstellung „Sofort posten“ konnte nicht gespeichert werden. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Screenshot an die Unterhaltung anhängen
browser-console-attach = An die Unterhaltung anhängen
browser-console-errors = Konsole ({ $count } Fehler)
browser-console-empty = Noch nichts vorhanden.

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Cookies und gespeicherte Daten löschen?
browser-data-note = Auf den Websites, die im Browser von „{ $session }“ geöffnet wurden, werden Sie abgemeldet.
browser-data-clear-now = Löschen
browser-data-clearing = Wird gelöscht …
browser-data-not-open = Der Browser ist nicht geöffnet.
