# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

# The titles say what the Gasho server says in Japanese. { $session }: a session's name.
app-notification-done = { $session }: toki li pini
app-notification-error = { $session }: pakala li pini e pali
app-notification-question = { $session } li pana e toki seme
app-notification-plan = { $session } li wile e ni: sina ken e nasin pali
app-notification-permission = { $session } li wile ken
app-notification-idle = { $session } li awen e wile sina
# What a desktop notification says under the session’s name.
app-notice-done = toki li pini
app-notice-permission = ona li wile e sina
app-notice-idle = ona li awen e wile sina
app-notice-error = pakala li pini e pali
app-notification-open = o open

## Before the connection (src/ui/auth.rs)

app-connecting = mi linja tawa ilo lawa Gasho…
app-connect-failed = mi ken ala linja tawa ilo lawa Gasho
app-connect-failed-note = mi awen pali e ni: mi linja sin. sina ante e URL la o luka e “o linja sin”.
app-server-url = URL pi ilo lawa
app-reconnect = o linja sin
app-register-again = o kama jo sin
app-register-title = o kama jo e ilo ni
app-register-note = sina wile kepeken e ilo Gasho la o pana e nimi len. ilo Gasho li kama jo e ilo ni.
app-registration-code = nimi len
app-device-name = nimi pi ilo ni
app-code-how = nimi len li kama tan nasin ni. ona li pali lon 10 min, sina ken kepeken e ona lon tenpo 1 taso.
# { $command }: gasho-hub pair.
app-code-by-command = ilo lawa Gasho la o pali e { $command }
app-code-by-device = ilo ante li lon Gasho la o open e lipu “ilo” lon ona
app-connects-to = ilo lawa: { $url }
# Opens the field of the server's URL.
app-change-server = o ante

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = ilo lawa Gasho (gasho-hub) li sin ala, ilo ni li sin. ken la ijo li pakala. o sin e ilo lawa Gasho lon lipu “ilo”.
app-outdated = ilo GPUI (gasho-gpui) li sin ala, ilo lawa Gasho li sin. ken la ijo li pakala. o sin e ilo GPUI.
app-open-devices = o open e lipu ilo
app-open-releases = o open e lipu pi nanpa sin pi ilo GPUI
# Over the page too: a list the Gasho server sent could not be read. An earlier one stays in the first, and nothing in
# the second.
app-list-unread-newer = mi ken ala lukin e kulupu sin tan ilo lawa Gasho (gasho-hub). sina lukin e kulupu pini. ken la ijo lon ona li sin ala.
app-list-unread-first = mi ken ala lukin e kulupu tan ilo lawa Gasho (gasho-hub). tan ni la ilo pali en tenpo pali li ken ala lon lipu.
# { $told }: one of the two above.
app-list-unread-update = { $told } o sin e ilo GPUI e ilo lawa Gasho.
# In place of the list.
app-list-unread = mi ken ala lukin e kulupu.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

# Where the app can't replace itself: as it was installed by a package manager, for one.
app-update-by-hand = nanpa sin { $version } li lon. sina kama jo e ilo kepeken nasin la o sin e ona kepeken nasin sama.
app-update-by-package = nanpa sin { $version } li lon. o sin e ilo kepeken nimi lawa ni.
app-update-move-app = nanpa sin { $version } li lon. o tawa e { $app }.app tawa poki pi ilo ale, o open sin. ni li pini la mi ken sin tan ni.
app-update-downloading = mi kama jo e nanpa { $version }… ({ $percent }%)
app-update-checking = mi lukin e nanpa { $version }…
# Drawn with the button app-update-leave.
app-update-ready = nanpa { $version } li ken open. sina open sin la toki pi pana ala li weka.
app-update-ready-unsaved = nanpa { $version } li ken open. sina open sin la toki pi pana ala en ante lipu pi awen ala li weka.
app-update-leave = o open sin
app-update-leaving = mi open sin kepeken nanpa { $version }…
# { $why }: one of the errors of the app's own updates, below. Drawn with the button app-update-again.
app-update-failed = mi ken ala sin tawa { $version }. { $why }.
app-update-again = o pali sin
app-update-open-release = o open e lipu pi nanpa sin
# Once the app is open again. { $version }: the one that did not go through. { $this }: the one that is open.
app-update-did-not-start = nanpa { $version } li ken ala open. tan ni la nanpa pini { $this } li kama sin.
app-update-not-put = mi ken ala ante tawa nanpa { $version }. tan ni la mi open sin kepeken nanpa { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

# Goes back to the home.
app-home = tomo
app-worktree-not-listed = worktree ni li lon ala poka.
app-worktree-empty = worktree ni la tenpo pali li lon ala. “+” lon poka pi lipu lili li open e tenpo pali sin. nena pi toki pini li open sin e toki pini.
app-worktree-empty-without-tabs = worktree ni la tenpo pali li lon ala. o open e tenpo pali sin, anu o open sin e toki pini kepeken nena pi toki pini lon linja sewi.
app-worktree-of-registered = ni li worktree pi poki pali pi jo sina. ona li lon kulupu git la ona li lon poka.
app-worktree-of-registered-named = ni li worktree pi poki pali { $repo } pi jo sina. ona li lon kulupu git la ona li lon poka.
app-worktree-forget = o jo ala lon poka
app-session-starting = mi open e tenpo pali. tenpo lili la ona li kama.
app-session-not-gasho = ilo Gasho li open ala e tenpo pali ni. tan ni la mi lukin ala e ona.
app-session-missing = tenpo pali ni li lon ala. ken la ona li pini. ken la ilo gasho-daemon lon ilo pali ni li linja ala.
# { $server }: a working server's name.
app-session-missing-on = tenpo pali ni li lon ala. ken la ona li pini. ken la ilo gasho-daemon lon { $server } li linja ala.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = o alasa e worktree e tenpo pali e pali
app-palette-none = ijo ala li sama “{ $query }”
# What the keys beside each do: ↑↓, Enter and Ctrl+K.
app-palette-move = tawa
app-palette-run = o pali
app-palette-toggle = open · len
# The headings of its rows. No two of them may be the same.
app-palette-actions = pali
app-palette-pages = lipu
app-palette-worktrees = worktree
app-palette-sessions = tenpo pali
app-palette-open-sidebar = o open e poka
app-palette-fold-sidebar = o len e poka
app-palette-next = o tawa worktree anpa
app-palette-no-next = ni li worktree pini lon poka.
app-palette-previous = o tawa worktree sewi
app-palette-no-previous = ni li worktree open lon poka.
# In place of the worktrees', while the sidebar lists the sessions under a plugin's categories.
app-palette-next-session = o tawa tenpo pali anpa
app-palette-no-next-session = tenpo pali anpa li lon ala.
app-palette-previous-session = o tawa tenpo pali sewi
app-palette-no-previous-session = tenpo pali sewi li lon ala.
app-palette-delete-session = o weka e tenpo pali ni…
app-palette-no-session = tenpo pali li open la ni li ken.
app-palette-new-session = tenpo pali sin…
app-palette-repos = o ante e kulupu pi poki pali…
app-palette-clone = o clone e poki pali…
app-palette-settings = nasin ilo
app-palette-accounts = nimi jan
# Beside a worktree given a name: what the name stands in for.
app-palette-branch = palisa { $branch }
app-palette-folder = poki { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = nimi kulupu sin
app-heading-name = nimi kulupu
app-filter-conversations = o alasa lon wile, lon linja nanpa 1
app-search-settings = o alasa e nasin ilo
# The code to log in to an account with.
app-login-code = nimi len
# The name of an API connection.
app-api-name = sama ni: ilo sona pi kulupu mi
app-reaction-name = sama ni: epic-review
app-folder-name = sama ni: my-workspace
app-clone-repo = owner/name anu URL lon ilo GitHub
app-clone-folder = ala la nimi pi poki pali
app-other-answer = ante (kepeken toki sina)
app-plan-feedback = o sitelen e ante wile. ilo Claude li pali sin e nasin pali
# { $agent }: an agent's name.
app-screen-feedback = o toki e tan, e wile ante tawa { $agent } (sina sitelen ala la nena “o ken ala” li awen pali)

## Starting a session (src/launch.rs, src/ui/mod.rs)

# { $server }: a working server's name.
app-agent-needs-model = o pana e lawa sona e nimi len API tawa ~/.qwen/ lon { $server }. ni la sina ken kepeken e ona.
app-agent-needs-login = o pali e { $command } lon { $server }. ni la sina ken kepeken e ona.
app-agent-not-checked = mi ken ala lukin e { $agent } lon { $server }.
# { $action }: what the + does, such as 「この worktree で新しいセッションを起動」.
app-launch-tip = { $action }: { $agent } (o luka poka anu o luka lon tenpo suli: sina ken wile e jan ilo)
app-folder-missing = o pana e poki
app-launched = mi open e ona
app-launched-warning = mi open e ona ({ $warning })
app-not-launched = mi ken ala open.
# { $worktree }: its name. { $why }: a sentence.
app-not-launched-in = tenpo pali sin lon “{ $worktree }”: { $why }
# After what failed: 「起動できませんでした: 理由は不明です」.
app-unknown-reason = mi sona ala e tan
# Where cloning says that the folder could not be registered: in Gasho Canary, and in Gasho.
app-register-folder-in-panel = “o kama jo e poki pali” lon poka li ken kama jo e poki ni.
app-register-folder-in-menu = “o ante e kulupu pi poki pali…” lon nena alasa li ken kama jo e poki ni.

## The open session (src/ui/mod.rs)

app-send-failed = mi ken ala pana
app-not-sent = mi ken ala pana.
app-task-not-stopped = mi ken ala pini e pali.
app-not-answered = mi ken ala pana e sona.
app-cancel-failed = mi ken ala weka e pana.
app-background-not-kept = mi ken ala awen e open pi kulupu monsi. { $error }
app-skills-outdated = ilo gasho-daemon lon ilo pali ni li sin ala. tan ni la mi ken ala pana e sona pali. o sin e ilo gasho-daemon.
app-skills-failed = mi ken ala lukin e sona pali: { $error }
# { $error } of the text above, where the reason is not known.
app-skills-not-loaded = mi ken ala lukin e ona.
app-skills-loading = mi lukin e sona pali…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = tenpo pali ni li ken ala jo e lipu.
app-attach-remove = tenpo pali ni li ken ala jo e lipu. o weka e lipu.
# In the OS's window where files are picked.
app-attach-pick = o wile e lipu
app-attach-pick-failed = mi ken ala open e kulupu lipu: { $error }
app-save-where-failed = mi ken ala open e kulupu poki: { $error }
app-file-saved = mi awen e ona: { $path }
app-file-not-saved = mi ken ala awen e ona: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = mi ken ala lukin e toki pini.
app-history-not-reopened = mi ken ala open sin e toki.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = sina ken ala tawa selo: { $error }
# { $worktree }: its name. { $reason } may be app-unknown-reason.
app-worktree-not-moved = mi ken ala tawa e { $worktrees } ({ $reason }).
# The { $worktrees } above: the first of them, and one after others.
app-worktree-not-moved-first = “{ $worktree }”
app-worktree-not-moved-next = { $worktrees } e “{ $worktree }”
app-sidebar-not-kept = mi ken ala awen e poka. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = sina ken kepeken
app-agent-logged-out = sina lon ala insa
app-agent-unknown = mi ken ala lukin e ona
app-agy-missing = mi lukin ala e agy (o pana e ona tawa PATH, anu o toki e nasin ona lon GASHO_AGY_BIN)
app-agy-hub-outdated = sina sin e ilo lawa Gasho tawa { $version } la sina ken kepeken e ona
app-ref-open = open
app-ref-draft = pini ala

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-done = pini
app-ref-not-planned = pali ala
app-ref-merged = kama wan
app-ref-closed = pini, wan ala
# After the name of who opened it, in bold. { $date }: such as Dec 20, 17:22.
app-ref-issue-opened = { " " }li open e ni lon { $date }
app-ref-pr-opened = { " " }li open e ni lon { $date }
app-ref-pr-merged = · ona li pini lon { $date }
app-ref-files = lipu { $count }
app-ref-no-changes = ante ala
app-ref-sub-issues = sub-issue { $done }/{ $total }
app-ref-no-sub-issues = sub-issue ala
app-ref-comments = toki lili { $count }
app-ref-closed-on = ona li pini lon { $date }
app-ref-missing = #{ $number } li lon ala
app-ref-failed = mi ken ala kama jo tan ilo GitHub
app-ref-gh-logged-out = gh lon ilo ni li kama ala insa. sina pali e gh auth login lon ilo sitelen la ona li kama.
app-ref-rate-limit = selo API li kama. tenpo lili la ona li kama.
app-ref-gh-missing = ilo ni li jo ala e gh.

## Small parts

# An edge dragged to change a width (src/ui/resize_edge.rs).
app-resize-tip = o ante e suli kepeken luka (o luka lon tenpo 2: suli open)
app-undo = o tawa tenpo pini
# What a screen reader says of the badge on the app's icon (src/app_badge.rs).
app-badge = wile e sina { $count }
# What the desktop says of the app (src/app_icon.rs). { $name }: Gasho or Gasho Canary.
app-desktop-comment = ilo { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = mi sona ala e ni: lipu pi nasin ilo li lon seme (o pana e { $variable })
app-config-failed = mi ken ala lukin, li ken ala sitelen lon lipu pi nasin ilo: { $error }
# { $why }: why, as a sentence.
app-settings-not-kept = mi ken ala awen e nasin ilo. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = ilo lawa Gasho li jo ala e ilo ni.
app-hub-shuts-out = ilo lawa Gasho li ken ala e linja tan kulupu linja pi ilo ni. o lukin e nasin pi ilo lawa (GASHO_ALLOW_NETS), anu o kepeken e URL https://.
app-hub-too-old = ilo gasho-hub li sin ala mute. protocol ona li { $protocol }. ilo ni li ken { $from } – { $to }.
app-hub-too-new = ilo GPUI ni li sin ala mute. protocol pi ilo lawa li { $protocol }. ilo ni li ken { $from } – { $to }.
app-hub-url = URL o open kepeken http:// anu https://: { $url }
# { $why } and { $then } are other errors of this list.
app-hub-not-there = { $url } li toki ala sama ilo lawa Gasho ({ $why }). { $then }
# { $url }: the address given, which said that gasho-hub is at { $hub }.
app-hub-not-where-told = { $url } li toki e { $hub }. taso ona li toki ala sama ilo lawa Gasho ({ $why })
app-hub-unreachable = mi ken ala linja tawa ilo lawa Gasho.
# { $what }: a path, such as /api/health, or gasho-hub. { $status }: such as 502.
app-hub-status = { $path } li pana e { $status }
app-hub-status-alone = ilo lawa Gasho li pana e { $status }
app-hub-status-why = ilo lawa Gasho li pana e { $status }: { $why }
app-hub-odd-answer = toki tan { $path } li sama ala toki pi ilo lawa Gasho
app-hub-not-ok = { $path } li pana e ok: false
app-hub-not-json = toki tan { $path } li JSON { "{" }"hub"{ "}" } ala
app-hub-not-url = hub lon { $path } li URL ala: { $value }
# { $path }: such as /.well-known/gasho.json, by which the server at the saved URL says where it is now.
app-hub-redirect-not-followed = { $path } li tawa e mi tawa URL ante. taso mi ante ala. ilo lawa li tawa la o kama jo sin kepeken URL sin.
app-hub-not-followed = { $path } li toki e { $hub }. taso mi ante ala tawa ona. ilo lawa li tawa la o kama jo sin kepeken URL sin.
app-hub-no-cookie = toki pi ilo lawa Gasho li jo ala e Cookie gasho_device
# Why this device could not be registered.
app-hub-refused-too-often = pana sina li mute ike. o awen lon tenpo lili, o pana sin e nimi len.
app-hub-refused-code = ken la nimi len li pakala. ken la jan li kepeken e ona lon tenpo pini. ken la tenpo ona li pini.
app-hub-refused = pakala ({ $status }): { $why }
app-hub-answer-unread = mi ken ala lukin e toki: { $error }
app-hub-file-unread = mi ken ala lukin e lipu ({ $status })
app-hub-file-unread-why = mi ken ala lukin e lipu ({ $status }): { $why }
app-hub-file-cut = mi ken ala lukin e lipu ale: { $error }
app-hub-file-cut-or-changed = linja li pakala, anu lipu li ante lon tenpo lukin
app-hub-file-size-unknown = mi sona ala e suli lipu
app-hub-file-refused = ilo pali li ken ala lukin e lipu ni (403)
app-hub-file-gone = lipu li lon ala (ona li weka anu tawa)
app-hub-file-offline = ilo pali li linja ala. tan ni la mi ken ala lukin e lipu (503)
app-hub-file-no-answer = ilo pali li toki ala (504)
app-hub-file-too-large = lipu li suli ike (selo: { $limit } MiB)
app-hub-image-failed = mi ken ala lukin e sitelen: { $error }
app-hub-image-unread = mi ken ala lukin e sitelen ({ $status })
app-hub-download-failed = mi ken ala kama jo e lipu ({ $status })
app-hub-download-failed-why = mi ken ala kama jo e lipu ({ $status }): { $why }
app-hub-save-cut = mi ken ala awen e lipu ale: { $error }
app-hub-save-not-placed = mi ken ala pana e lipu tawa poki ona: { $error }
app-hub-no-temporary = mi ken ala pali e lipu pi tenpo lili
app-hub-no-temporary-why = mi ken ala pali e lipu pi tenpo lili: { $error }
app-hub-no-connection = mi ken ala linja tawa ilo gasho-hub: { $error }
# The component: of a plugin, the part of it that runs in the app.
app-hub-component-refused = mi ken ala kama jo e component ({ $status })
app-hub-component-refused-why = mi ken ala kama jo e component ({ $status }): { $why }
app-hub-component-failed = mi ken ala kama jo e component: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = sin ante li awen pali. ona li pini ala la o awen.
# Of where the app's releases are downloaded from.
app-update-unreachable = mi ken ala linja tawa ma pi nanpa sin: { $error }
app-update-status = ma pi nanpa sin li pana e { $status }
app-update-answer-unread = mi ken ala lukin e toki tan ma pi nanpa sin: { $error }
app-update-cut = mi kama jo la linja li pakala: { $error }
app-update-no-folder = mi ken ala pali e poki tawa nanpa sin: { $error }
app-update-no-lock = ken la sin ante li pali. mi ken ala pini e ona: { $error }
app-update-not-written = mi ken ala awen e lipu pi nanpa sin: { $error }
# { $file }: the archive's name. { $came }, { $told }: numbers of bytes.
app-update-wrong-size = suli pi lipu { $file } li { $came } B. taso ma pi nanpa sin li toki e { $told } B
app-update-wrong-sha256 = SHA-256 pi lipu { $file } li sama ala SHA-256 tan ma pi nanpa sin
# { $error }: such as app-update-bad-path.
app-update-not-unpacked = mi ken ala open e poki { $file }: { $error }
app-update-bad-path = poki li jo e linja anu nasin tawa selo: { $path }
app-update-without-app = poki { $file } li jo ala e ilo ni
app-update-no-program = poki li jo ala e ilo pi ken open
app-update-not-run = mi ken ala open e nanpa sin: { $error }
app-update-run-failed = mi ken ala open e nanpa sin ({ $status })
# The new version is asked which app it is, and of which version.
app-update-says-nothing = nanpa sin li toki ala e ni: ona li ilo seme
app-update-says-unread = mi ken ala lukin e toki pi nanpa sin
# { $found }, { $told }: an app's id and its version, such as gasho-gpui 1.2.3.
app-update-other-app = insa li { $found }. mi wile e { $told }
app-update-not-started = mi ken ala open e ilo pi ante nanpa: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = mi ken ala linja tawa { $url }: { $error }
app-ws-cookie = nimi len awen li ken ala kama Cookie
app-ws-no-wait = mi ken ala pali e ilo awen WebSocket: { $error }
app-ws-no-thread = mi ken ala pali e linja pali WebSocket: { $error }
app-ws-handshake = tenpo pi open linja li pini
app-ws-ping = ilo gasho-hub li toki ala tawa ping
app-ws-closed = ilo gasho-hub li pini e linja
app-ws-closed-code = ilo gasho-hub li pini e linja ({ $code })
app-ws-closed-why = ilo gasho-hub li pini e linja ({ $code }: { $reason })
app-ws-cut = linja tawa ilo gasho-hub li pakala
app-ws-kind = mi ken ala awen e linja pi nasin ni
app-ws-address = mi lukin ala e ma pi { $host }
app-ws-full = mi ken ala pana, tan ni: toki mute li awen tawa ilo gasho-hub
app-ws-too-large = mi ken ala pana, tan ni: toki li suli mute

## Errors of the page the app is in, on the web (src/web_host.rs)

# gashoHost: what the page gives the app, by its name in JavaScript.
app-page-no-host = lipu li jo ala e gashoHost
# { $page }: a number, or common-unknown.
app-page-version = version pi gashoHost li sama ala (lipu: { $page }, ilo ni: { $app })
app-page-stopped = ilo ni li pini e pali: { $error }
app-page-no-reason = lipu li toki ala e tan
app-page-no-answer = lipu li pana ala e toki
app-direct-registers-both = ilo lawa Gasho li kama jo e ilo gasho-daemon pi ilo ni lon tenpo sama. nimi kulupu en nasin ilo li awen.
app-direct-back = o kepeken, o kama jo ala
app-direct-moved = ilo lawa Gasho li kama jo e ilo gasho-daemon pi ilo ni. sina kama jo e ilo ni la sina ken awen pali.
app-direct-not-registered = mi ken ala kama jo e ilo gasho-daemon pi ilo ni: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = ilo selo li pana ala e ilo wile
