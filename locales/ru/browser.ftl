# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Открыть IntegratedBrowser
browser-close = Закрыть IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Новая вкладка
browser-close-tab = Закрыть вкладку
browser-widen = Развернуть поверх беседы
browser-put-beside = Вернуть рядом с беседой
browser-go-forward = Вперёд
browser-stop-loading = Остановить
browser-more-actions = Ещё
browser-address-hint = URL или номер порта

## The menu

browser-page-width = Ширина страницы
browser-width-of-panel = Ширина панели
browser-width-of-tablet = Планшет
browser-width-of-phone = Телефон
browser-open-in-default = Открыть в браузере по умолчанию
browser-clear-site-data = Удалить cookie и сохранённые данные

## The pages offered

browser-ports = Используемые порты
browser-ports-of = Используемые порты на { $server }
browser-recent-pages = Недавние страницы

## Why there is no page

browser-starting = Открытие браузера…
browser-not-opened = Не удалось открыть браузер
browser-no-chromium = Chromium не установлен
browser-needs-chromium = Чтобы пользоваться браузером, нужно скачать Chromium на { $server }.
browser-fetch-chromium = Скачать Chromium
browser-fetching-chromium = Скачивание Chromium
browser-unreachable = Не удаётся подключиться к { $place }
browser-port-unused = На { $server } ни одна программа не слушает этот порт.
browser-open-place = Открыть { $place }
browser-reconnecting = Повторное подключение к серверу Gasho…
browser-server-unknown = Об этом рабочем сервере ничего не известно.
browser-old-daemon = gasho-daemon на этом рабочем сервере устарел и не может открыть браузер. Обновите gasho-daemon.
browser-session-gone = Этого сеанса нет на рабочем сервере.

## Errors

browser-only-web = Можно открывать только адреса http и https.
browser-address-unreadable = Не удаётся прочитать адрес.
browser-address-too-long = Адрес слишком длинный.
browser-not-copied = Не удалось скопировать. { $error }
browser-copied-in-part = Выделенный текст длинный, поэтому скопированы только первые 100{ "\u00A0" }000 символов.
browser-paste-too-long = Вставляемый текст слишком длинный (не более 64 КБ).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Показан только первый { $count } вариант
    [few] Показаны только первые { $count } варианта
    [many] Показаны только первые { $count } вариантов
   *[other] Показаны только первые { $count } вариантов
}

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Добавить комментарий
browser-comment-end = Завершить (Esc)
browser-comment-hint = Напишите комментарий
browser-comment-post-now = Публиковать сразу
browser-comment-post = Опубликовать
browser-comment-put = Добавить
browser-comment-delete = Удалить
browser-comment-maybe-sent = Возможно, не отправлено
browser-comments-show = Показать список комментариев
browser-comments-hide = Закрыть список комментариев
browser-comments-post-all = Опубликовать все комментарии
browser-comments-post-all-now = Опубликовать все
browser-comments-count = { $count ->
    [one] { $count } комментарий
    [few] { $count } комментария
    [many] { $count } комментариев
   *[other] { $count } комментариев
}
browser-comments-none = Комментариев нет.
browser-comments-not-sent = Не удалось отправить комментарии
browser-comments-not-sent-why = Не удалось отправить комментарии. { $why }
browser-session-takes-none = Сейчас в этот сеанс нельзя ничего отправить.
browser-comments-answer-first = Сначала ответьте на вопрос или запрос разрешения, затем публикуйте.
browser-comments-too-long = За один раз можно отправить не больше { $max } символов. Уберите часть комментариев или сократите их.
browser-comment-post-now-not-kept = Не удалось сохранить настройку «Публиковать сразу». { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Прикрепить снимок экрана к беседе
browser-console-attach = Прикрепить к беседе
browser-console-errors = { $count ->
    [one] Консоль ({ $count } ошибка)
    [few] Консоль ({ $count } ошибки)
    [many] Консоль ({ $count } ошибок)
   *[other] Консоль ({ $count } ошибок)
}
browser-console-empty = Пока ничего нет.

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Удалить cookie и сохранённые данные?
browser-data-note = Будет выполнен выход с сайтов, открытых в браузере сеанса «{ $session }».
browser-data-clear-now = Удалить
browser-data-clearing = Удаление…
browser-data-not-open = Браузер не открыт.
