# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Відкрити IntegratedBrowser
browser-close = Закрити IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Нова вкладка
browser-close-tab = Закрити вкладку
browser-widen = Розгорнути поверх розмови
browser-put-beside = Повернути поруч із розмовою
browser-go-forward = Вперед
browser-stop-loading = Зупинити
browser-more-actions = Більше
browser-address-hint = URL або номер порту

## The menu

browser-page-width = Ширина сторінки
browser-width-of-panel = Ширина панелі
browser-width-of-tablet = Планшет
browser-width-of-phone = Телефон
browser-open-in-default = Відкрити в типовому браузері
browser-clear-site-data = Видалити файли cookie та збережені дані

## The pages offered

browser-ports = Порти, що використовуються
browser-ports-of = Порти, що використовуються на { $server }
browser-recent-pages = Останні сторінки

## Why there is no page

browser-starting = Відкриття браузера…
browser-not-opened = Не вдалося відкрити браузер
browser-no-chromium = Chromium не встановлено
browser-needs-chromium = Щоб користуватися браузером, потрібно завантажити Chromium на { $server }.
browser-fetch-chromium = Завантажити Chromium
browser-fetching-chromium = Завантаження Chromium
browser-unreachable = Не вдається підключитися до { $place }
browser-port-unused = На { $server } жодна програма не слухає цей порт.
browser-open-place = Відкрити { $place }
browser-reconnecting = Повторне підключення до сервера Gasho…
browser-server-unknown = Про цей робочий сервер нічого не відомо.
browser-old-daemon = gasho-daemon на цьому робочому сервері застарів і не може відкрити браузер. Оновіть gasho-daemon.
browser-session-gone = Цього сеансу немає на робочому сервері.

## Errors

browser-only-web = Можна відкривати лише адреси http і https.
browser-address-unreadable = Не вдається прочитати адресу.
browser-address-too-long = Адреса задовга.
browser-not-copied = Не вдалося скопіювати. { $error }
browser-copied-in-part = Вибраний текст довгий, тому скопійовано лише перші 100{ "\u00A0" }000 символів.
browser-paste-too-long = Текст для вставлення задовгий (не більше ніж 64 КБ).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Показано лише перший { $count } варіант
    [few] Показано лише перші { $count } варіанти
    [many] Показано лише перші { $count } варіантів
   *[other] Показано лише перші { $count } варіантів
}

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Видалити файли cookie та збережені дані?
browser-data-note = Буде виконано вихід із сайтів, відкритих у браузері сеансу «{ $session }».
browser-data-clear-now = Видалити
browser-data-clearing = Видалення…
browser-data-not-open = Браузер не відкрито.
