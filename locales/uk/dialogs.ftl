# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Щоб користуватися цим, оновіть gasho-daemon на { $name } до 0.9.0 або новішої версії.
dialogs-working-server = Робочий сервер
dialogs-sessions = { $count ->
    [one] { $count } сеанс
    [few] { $count } сеанси
    [many] { $count } сеансів
   *[other] { $count } сеансів
}
dialogs-rename-run = Перейменувати
dialogs-renaming = Перейменування…
dialogs-not-renamed = Не вдалося перейменувати
dialogs-not-deleted = Не вдалося видалити
dialogs-not-removed = «{ $name }»: { $error }
dialogs-session-gone = Сеанс не знайдено

## Registering repositories

dialogs-repos-title = Керування репозиторіями
dialogs-repos-note = Worktree доданого репозиторію видно на бічній панелі, навіть якщо в Gasho немає розмов. На кожному робочому сервері репозиторії додають окремо.
dialogs-repos-no-server = Робочих серверів немає.
dialogs-repos-old = gasho-daemon на цьому робочому сервері застарів і не може додавати репозиторії. Оновіть gasho-daemon.
dialogs-repos-offline = Додані репозиторії з’являться тут після підключення.
dialogs-repos-none = Жодного репозиторію не додано.
dialogs-repos-worktrees = { $count } worktree
dialogs-repos-unregister = Вилучити
dialogs-repos-unregistering = Вилучення…
dialogs-repos-not-unregistered = Не вдалося вилучити.
dialogs-repos-offered = Репозиторії, які можна додати
dialogs-repos-search = Фільтр за назвою чи шляхом репозиторію
dialogs-repos-no-match = Репозиторіїв не знайдено.
dialogs-repos-offers-old = gasho-daemon на цьому робочому сервері застарів і не може пропонувати репозиторії. Оновіть gasho-daemon, щоб бачити пропозиції.
dialogs-repos-none-trusted = У папках, яким довіряє Claude Code, немає репозиторіїв Git.
dialogs-repos-all-registered = Усі репозиторії в папках, яким довіряє Claude Code, уже додано.
dialogs-repos-other-folder = Додати папку, якої немає в списку (для worktree чи папки з кількома worktree буде додано їхній репозиторій)
dialogs-repos-register = Додати
dialogs-repos-not-absolute = Введіть абсолютний шлях до папки.
dialogs-repos-registered = Додано: { $path }
dialogs-repos-not-registered = Не вдалося додати.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Вилучити цей репозиторій?
dialogs-repo-unregister-does = Вилучає { $name } з репозиторіїв, доданих на { $server }. Його папки й файли не буде видалено.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree із сеансами ({ $sessions }) залишиться в списку.
    [few] { $count } worktree із сеансами ({ $sessions }) залишаться в списку.
    [many] { $count } worktree із сеансами ({ $sessions }) залишаться в списку.
   *[other] { $count } worktree із сеансами ({ $sessions }) залишаться в списку.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree без сеансів зникне зі списку.
    [few] { $count } worktree без сеансів зникнуть зі списку.
    [many] { $count } worktree без сеансів зникнуть зі списку.
   *[other] { $count } worktree без сеансів зникнуть зі списку.
}
dialogs-repo-unregister-run = Вилучити
dialogs-repo-unregister-running = Вилучення…
dialogs-repo-unregister-failed = Не вдалося вилучити репозиторій.

## Naming a worktree, and several at once

dialogs-worktree-name-note = На бічній панелі всіх пристроїв буде ця назва замість гілки. Щоб знову показувати гілку, очистьте назву.
dialogs-worktree-name-clear = Очистити назву
dialogs-worktree-names-title = Перейменувати { $count } worktree
dialogs-worktree-names-note = Замінює шуканий текст усюди в поточних назвах (або в назві гілки, якщо власної назви немає).
dialogs-worktree-names-search = Знайти
dialogs-worktree-names-replace = Замінити на
dialogs-worktree-names-cleared = { $branch } (назву очищено)
dialogs-worktree-names-unchanged = Без змін
dialogs-worktree-names-run = Перейменувати ({ $count })

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Видалити це worktree?
dialogs-worktree-remove-does = Видаляє файли на диску (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Завершує { $count } сеанс усередині й видаляє файли на диску (git worktree remove).
    [few] Завершує { $count } сеанси всередині й видаляє файли на диску (git worktree remove).
    [many] Завершує { $count } сеансів усередині й видаляє файли на диску (git worktree remove).
   *[other] Завершує { $count } сеансів усередині й видаляє файли на диску (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Завершує Claude Code у { $count } сеансі всередині й видаляє файли на диску (git worktree remove).
    [few] Завершує Claude Code у { $count } сеансах усередині й видаляє файли на диску (git worktree remove).
    [many] Завершує Claude Code у { $count } сеансах усередині й видаляє файли на диску (git worktree remove).
   *[other] Завершує Claude Code у { $count } сеансах усередині й видаляє файли на диску (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }Роботу, яка ще триває, буде перервано.
dialogs-worktree-remove-kept = Розмови залишаться на { $server }.
dialogs-worktree-remove-branch = Також видалити локальну гілку { $branch }
dialogs-worktree-remove-forced = Відкинути зміни й видалити
dialogs-worktree-no-branch = (немає)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } незакомічена зміна
    [few] { $count } незакомічені зміни
    [many] { $count } незакомічених змін
   *[other] { $count } незакомічених змін
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } коміт без push
    [few] { $count } коміти без push
    [many] { $count } комітів без push
   *[other] { $count } комітів без push
}
dialogs-worktree-kept = Не видалено, бо тут є { $changes }. Після видалення це буде втрачено.
dialogs-worktree-removing = Триває видалення.
dialogs-worktree-server-gone = Його робочого сервера вже немає в списку.
dialogs-bulk-remove-title = Видалити { $count } worktree?
dialogs-bulk-remove-kept = Розмови залишаться на своїх робочих серверах.
dialogs-bulk-remove-left-out = Worktree, які не буде видалено
dialogs-bulk-remove-branches = Також видалити їхні локальні гілки
dialogs-bulk-remove-has = Тут є { $changes }
dialogs-bulk-remove-with-changes = { $count } worktree не видалено, бо там є незакомічені зміни чи коміти без push. Після видалення їх буде втрачено.
dialogs-bulk-remove-done = Видалено
dialogs-bulk-remove-run = Видалити { $count } worktree
dialogs-bulk-remove-running = Видалення… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Перенести розмови цього worktree в Gasho?
dialogs-end-outside-note = Завершує Claude Code у цих розмовах, відкритих поза Gasho (в Orca чи терміналі).
dialogs-end-outside-working = Завершує Claude Code у цих розмовах, відкритих поза Gasho (в Orca чи терміналі). Роботу, яка в них ще триває, буде перервано.
dialogs-end-outside-kept = Розмови залишаться на { $server }. Ті, які хочете продовжити, можна знову відкрити в Gasho з минулих розмов ліворуч від вкладок.
dialogs-end-outside-run = Завершити Claude Code
dialogs-end-outside-running = Завершення…
dialogs-end-outside-failed = Не вдалося завершити Claude Code
dialogs-end-outside-changed = Розмови або стан роботи в них змінилися. Перевірте список і знову натисніть «Завершити Claude Code».
dialogs-end-outside-none-left = Поза Gasho більше немає сеансів, які можна завершити.
dialogs-end-outside-no-server = Робочий сервер не знайдено.
dialogs-end-outside-offline = Робочий сервер офлайн.
dialogs-end-outside-old = Цей робочий сервер не може завершувати сеанси поза Gasho.

## Forking a session

dialogs-fork-title = Форк
dialogs-fork-note = Запускає в тій самій папці новий сеанс із розмовою до цього моменту. Початковим сеансом можна користуватися далі.
dialogs-fork-name = Назва нового сеансу (її видно і в офіційному застосунку)
dialogs-fork-name-codex = Назва нового сеансу (її видно і в Codex)
dialogs-fork-name-of = { $name } (форк)
dialogs-fork-name-empty = Введіть назву.
dialogs-fork-name-long = Назва може містити до 60 символів.
dialogs-fork-name-control = Назва не може містити розривів рядка чи символів керування.
dialogs-fork-account-own = { $name } (як у початкового сеансу)
dialogs-fork-run = Створити форк
dialogs-fork-running = Запуск…
dialogs-fork-failed = Не вдалося створити форк сеансу.
dialogs-fork-opened = Форк відкрито.

## Renaming a session

dialogs-session-rename-claude = Змінює назву в Gasho й офіційному застосунку. Claude Code дізнається про це через /rename (якщо він працює — після завершення роботи).
dialogs-session-rename-codex = Змінює назву в Gasho і Codex.
dialogs-session-rename-antigravity = Змінює назву в Gasho. Назва розмови в Antigravity не зміниться.
dialogs-session-rename-qwen = Змінює назву в Gasho. Назва розмови у Qwen Code не зміниться.
dialogs-session-renamed = Назву змінено.
dialogs-session-not-renamed = Не вдалося змінити назву.

## Deleting a session

dialogs-session-remove-title = Видалити цей сеанс?
dialogs-session-remove-does = Вилучає «{ $name }» зі списку Gasho.
dialogs-session-remove-does-claude = Завершує Claude Code у «{ $name }» і вилучає сеанс зі списку Gasho.
dialogs-session-remove-stops = { " " }Роботу буде перервано.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } повідомлення з черги не буде надіслано.
    [few] { " " }{ $count } повідомлення з черги не буде надіслано.
    [many] { " " }{ $count } повідомлень із черги не буде надіслано.
   *[other] { " " }{ $count } повідомлень із черги не буде надіслано.
}
dialogs-session-remove-kept = Розмова залишиться на { $server }. Її можна знову відкрити з минулих розмов ліворуч від вкладок.
dialogs-session-remove-kept-terminal = Розмова залишиться на { $server }. Її можна знову відкрити командою { $command } у терміналі.
dialogs-session-remove-kept-codex = Розмова залишиться в Codex. Її можна відкрити командою codex resume на { $server }.
dialogs-session-remove-kept-agent = Розмова залишиться в { $agent } на { $server }. Її можна знову відкрити з минулих розмов ліворуч від вкладок (без надісланих зображень).

## The menus a right click opens

dialogs-menu-rename = Перейменувати…
dialogs-menu-delete = Видалити…
dialogs-menu-unregister = Вилучити…
dialogs-menu-unregister-named = Вилучити { $name }…
dialogs-menu-worktrees = Вибрано worktree: { $count }
dialogs-menu-worktrees-kept = Жодне з вибраних worktree не можна видалити.
dialogs-menu-fork = Створити форк…
dialogs-menu-pin = Закріпити вкладку
dialogs-menu-unpin = Відкріпити вкладку
dialogs-menu-account-add = Додати на { $server }
dialogs-menu-account-add-old = Спершу оновіть gasho-daemon
dialogs-menu-account-default = Зробити типовим ({ $provider })
dialogs-menu-account-cvp = CVP увімкнено
dialogs-menu-account-cvp-note = Показувати «CVP» біля назви моделі в сеансах Opus, Sonnet і Mythos
dialogs-menu-account-remove = Вилучити…
dialogs-menu-account-logout = Вийти…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Підтвердження
dialogs-plugin-button-yes = Продовжити
