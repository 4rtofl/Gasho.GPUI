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
app-notification-open = o open

## Before the connection (src/ui/auth.rs)

app-connecting = mi linja tawa ilo gasho-hub…
app-connect-failed = mi ken ala linja tawa ilo gasho-hub
app-connect-failed-note = o lukin e URL pi ilo lawa, o linja sin.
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

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

# Goes back to the home.
app-home = tomo
app-worktree-not-listed = worktree ni li lon ala poka.
app-worktree-empty = worktree ni la tenpo pali li lon ala. “＋” lon poka pi lipu lili li open e tenpo pali sin. nena pi toki pini li open sin e toki pini.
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

app-new-name = nimi sin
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
app-no-server-launches = ilo pali ala li ken open e tenpo pali
app-folder-missing = o pana e poki
app-launched = mi open e ona
app-launched-warning = mi open e ona ({ $warning })
app-launch-failed = mi ken ala open
app-launch-failed-why = mi ken ala open: { $error }
app-not-launched = mi ken ala open.
# { $worktree }: its name. { $why }: a sentence.
app-not-launched-in = tenpo pali sin lon “{ $worktree }”: { $why }
# After what failed: 「起動できませんでした: 理由は不明です」.
app-unknown-reason = mi sona ala e tan
# Where cloning says that the folder could not be registered: in Gasho Canary, and in Gasho.
app-register-folder-in-panel = “o kama jo e poki pali” lon poka li ken kama jo e poki ni.
app-register-folder-in-menu = “o ante e kulupu pi poki pali…” lon nena alasa li ken kama jo e poki ni.

## The open session (src/ui/mod.rs)

app-result-lost = linja li pakala. tan ni la mi sona ala e pini. ona li kama ala la o pana sin
app-refused = ilo gasho-hub li ken ala: { $error }
app-send-failed = mi ken ala pana
app-send-failed-why = mi ken ala pana: { $error }
app-not-sent = mi ken ala pana.
# Over the message box, for a prompt sent as the connection was lost.
app-sent-unknown = linja tawa ilo lawa Gasho li pakala. mi sona ala e ni: wile li pana ala pana. ilo Claude li pali la wile sina li kama lon toki lon pini pali. ona li kama ala la o tawa e ona tawa poki sitelen, o pana sin.
app-sent-unknown-unread = linja tawa ilo lawa Gasho li pakala. mi sona ala e ni: wile li pana ala pana. ilo Claude li pali la wile sina li kama lon toki lon pini pali. o tawa sewi lon toki la mi lukin e toki pi tenpo pakala. ona li lon ala la o tawa e ona tawa poki sitelen, o pana sin.
app-hub-connection-lost = linja tawa ilo gasho-hub li pakala
app-resume-unknown = linja li pakala. mi sona ala e ni: ona li kama ala kama pali
app-stopped = mi pini e pali
app-stop-failed = mi ken ala pini e pali
app-task-not-stopped = mi ken ala pini e pali.
app-task-stop-failed = mi ken ala pini e pali
app-not-answered = mi ken ala pana e sona.
app-cancel-failed = mi ken ala weka e pana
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
app-history-read-failed = mi ken ala lukin e toki pini. { $error }
app-history-resume-failed = ona li ken ala kama pali. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = sina ken ala tawa selo: { $error }
app-not-marked-read = mi ken ala awen e ni: sina lukin e ona: { $error }
# { $worktree }: its name. { $reason } may be app-unknown-reason.
app-worktree-not-moved = mi ken ala tawa e “{ $worktree }” ({ $reason }).
app-sidebar-not-kept = mi ken ala awen e poka. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = sina ken kepeken
app-agent-logged-out = sina lon ala insa
app-agent-unknown = mi ken ala lukin e ona
app-agy-missing = mi lukin ala e agy (o pana e ona tawa PATH, anu o toki e nasin ona lon GASHO_AGY_BIN)
app-agy-hub-outdated = sina sin e ilo lawa Gasho tawa { $version } la sina ken kepeken e ona

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-done = pini
app-ref-not-planned = pali ala
app-ref-merged = kama wan
app-ref-closed = pini, wan ala
# After the name of who opened it, in bold. { $date }: such as 12月20日 17:22.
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
app-ref-gh-logged-out = gh lon ilo ni li lon ala insa. o pali e gh auth login lon ilo sitelen la ona li kama.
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

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = ilo lawa li sona ala e ilo ni. o kama jo sin e ona
app-hub-too-old = ilo gasho-hub li sin ala mute. protocol ona li { $protocol }. ilo ni li ken { $from } – { $to }.
app-hub-too-new = ilo GPUI ni li sin ala mute. protocol pi ilo lawa li { $protocol }. ilo ni li ken { $from } – { $to }.
app-hub-url = URL o open kepeken http:// anu https://: { $url }
# { $why } and { $then } are other errors of this list.
app-hub-not-there = { $url } li toki ala sama ilo gasho-hub ({ $why }). { $then }
# { $url }: the address given, which said that gasho-hub is at { $hub }.
app-hub-not-where-told = { $url } li toki e { $hub }. taso ona li toki ala sama ilo gasho-hub ({ $why })
app-hub-no-answer = mi ken ala linja: { $error }
app-hub-unreachable = mi ken ala linja tawa ilo gasho-hub: { $error }
# { $what }: a path, such as /api/health, or gasho-hub. { $status }: such as 502.
app-hub-status = { $what } li pana e { $status }
app-hub-status-why = ilo gasho-hub li pana e { $status }: { $why }
app-hub-odd-answer = toki tan { $path } li sama ala toki pi ilo gasho-hub
app-hub-not-ok = { $path } li pana e ok: false
app-hub-path-unread = mi ken ala lukin e { $path }: { $error }
app-hub-not-json = toki tan { $path } li JSON { "{" }"hub"{ "}" } ala
app-hub-not-url = hub lon { $path } li URL ala: { $value }
app-hub-no-cookie = toki pi ilo gasho-hub li jo ala e Cookie gasho_device
app-hub-answer-unread = mi ken ala lukin e toki: { $error }
app-hub-file-unread = mi ken ala lukin e lipu ({ $status })
app-hub-file-unread-why = mi ken ala lukin e lipu ({ $status }): { $why }
app-hub-file-cut = mi ken ala lukin e lipu ale: { $error }
app-hub-file-too-large = lipu li suli ike (selo: { $limit } MiB)
app-hub-image-failed = mi ken ala lukin e sitelen: { $error }
app-hub-image-unread = mi ken ala lukin e sitelen ({ $status })
app-hub-download-failed = mi ken ala kama jo e lipu ({ $status })
app-hub-download-failed-why = mi ken ala kama jo e lipu ({ $status }): { $why }
app-hub-save-cut = mi ken ala awen e lipu ale: { $error }
app-hub-save-not-placed = mi ken ala pana e lipu tawa poki ona: { $error }
app-hub-no-temporary = mi ken ala pali e lipu pi tenpo lili
app-hub-no-temporary-why = mi ken ala pali e lipu pi tenpo lili: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = mi ken ala linja tawa { $url }: { $error }
app-ws-cookie = nimi len awen li ken ala kama Cookie
app-ws-no-wait = mi ken ala pali e ilo awen WebSocket: { $error }
app-ws-no-thread = mi ken ala pali e linja pali WebSocket: { $error }
app-ws-over = linja tawa ilo gasho-hub li pini
app-ws-handshake = tenpo pi open linja li pini
app-ws-ping = ilo gasho-hub li toki ala tawa ping
app-ws-closed = ilo gasho-hub li pini e linja
app-ws-closed-code = ilo gasho-hub li pini e linja ({ $code })
app-ws-closed-why = ilo gasho-hub li pini e linja ({ $code }: { $reason })
app-ws-kind = mi ken ala awen e linja pi nasin ni
app-ws-address = mi lukin ala e ma pi { $host }
