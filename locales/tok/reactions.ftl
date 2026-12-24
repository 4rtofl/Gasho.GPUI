# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = pali ilo
# Over the automations; those they ran are under reactions-history.
reactions-automations-list = kulupu
reactions-automations-none = pali ilo li lon ala. o toki lon tenpo pali, sama ni: “PR li kama jo e lukin la o pali e /auto-review-triage”.
reactions-with-chrome = kepeken Chrome
reactions-with-chrome-tip = tenpo pali li open la ona li jo e ilo Claude in Chrome
reactions-draft = pali li pini ala (mi sona ala e ni: seme li pali lon tenpo seme)
# { $conditions }: the conditions below, with common-comma between them.
reactions-conditions = ni li wile: { $conditions }
reactions-folder-undecided = mi sona ala
# The text sent to the session it starts.
reactions-prompt = toki pana
reactions-working-server = ilo pali
reactions-last-run = pali pini
reactions-never-ran = ala

## The list of the Reactions

reactions-new = Reaction sin
# The groups, and the badges of the automations: 停止中 is one paused.
reactions-group-draft = pini ala
reactions-enabled = pali
reactions-paused = lape
reactions-none-yet = Reaction li lon ala
reactions-none-yet-how = o wile e sitelen pilin e nimi, o pali e ona. toki kama la o wile e ni: seme li pali lon tenpo seme.
# { $names }: working servers, with reactions-side-by-side between them.
reactions-older-daemon = ilo gasho-daemon lon { $names } li sin ala. tan ni la pali ilo ona li lon ala ni. sina sin e ilo gasho-daemon la ona li kama Reaction.

## A Reaction and its conversation

reactions-not-found = Reaction ni li lon ala. ken la ona li weka. ken la ilo pali ona li linja ala.
reactions-chat-preparing = mi pali e toki…
reactions-chat-failed = mi ken ala pali e toki.
reactions-offline = { $server } li linja ala. ona li linja la sina ken awen toki.
reactions-intro-draft = toki ni la o wile e ni: seme li pali lon tenpo seme. o sitelen sama ni: “lipu PR lon 4rtofl/Gasho.Epic li kama jo e wile ante la o pali e /auto-review-triage lon worktree ona”.
reactions-intro = toki ni la sina ken ante e ijo kama, e wile, e toki pana, li ken lape e ona. ona li pali la pini li kama lon ni.
reactions-pause = o lape
reactions-resume = o kama pali
reactions-resume-undecided = o wile e ni: seme li pali lon tenpo seme. ni li pini la ona li ken kama pali
reactions-run-now = o pali lon tenpo ni
reactions-run-undecided = o wile e ni: seme li pali lon tenpo seme. ni li pini la ona li ken pali
reactions-run-needs-pr = Reaction ni li pali lon worktree pi palisa PR. mi sona ala e PR la ona li ken ala pali lon tenpo ni
reactions-run-needs-session = Reaction ni li pali lon poki pi tenpo pali awen. mi sona ala e tenpo pali la ona li ken ala pali lon tenpo ni
reactions-edit = o ante e nimi e sitelen pilin
# Beside 削除する and やめる, in little room.
reactions-delete-note = toki ona li weka.

## Its dialog

reactions-new-note = o wile e sitelen pilin e nimi. ona li lon poka, li lon kulupu. ona li lon la toki ona li wile sona e ni: seme li pali lon tenpo seme.
reactions-edit-note = o ante e sitelen pilin e nimi. ona li lon poka, li lon kulupu.
reactions-emoji = sitelen pilin
reactions-no-emoji = sitelen pilin ala (sitelen nanpa 1 pi nimi ona)
reactions-create = o pali
reactions-creating = mi pali e ona…
reactions-name-empty = o sitelen e nimi.
reactions-name-long = nimi li ken jo e sitelen { $max } taso.
reactions-name-taken = ilo pali ni li jo e Reaction pi nimi sama.
reactions-not-created = mi ken ala pali e ona.
reactions-not-run = ona li ken ala pali.

## What starts it (src/automation.rs)

# { $repo }: such as 4rtofl/Gasho.Epic.
reactions-when-review = PR lon { $repo } li kama jo e lukin
reactions-when-checks = PR lon { $repo } la CI li pini
reactions-when-comment-issue = Issue lon { $repo } li kama jo e toki lili
reactions-when-comment-pr = PR lon { $repo } li kama jo e toki lili
reactions-when-comment = Issue anu PR lon { $repo } li kama jo e toki lili
reactions-when-review-request = PR lon { $repo } li kama jo e wile lukin
# { $time }: such as 09:00. { $days }: of time-weekdays, with reactions-side-by-side between them.
reactions-when-days = { $days } la { $time }
reactions-when-every-day = tenpo suno ale la { $time }
# Of the sessions in a folder.
reactions-when-stopped-question = tenpo pali li pana e toki seme, li awen
reactions-when-stopped-ended = tenpo pali li pini e wan toki
reactions-when-stopped-either = tenpo pali li pana e toki seme, li awen, anu li pini e wan toki
# How it stops is one this app does not know.
reactions-when-stopped = tenpo pali li kama awen
reactions-when-unknown = nanpa Gasho ni li sona ala e tenpo ni
# Between days of the week, or working servers: { $before } is one or more of them, and { $next } the next.
reactions-side-by-side = { $before } · { $next }
reactions-worktree-of-pr = worktree pi palisa PR
reactions-folder-of-stopped = poki pi tenpo pali awen

## The conditions on it, listed after reactions-conditions

# { $author }, { $reviewer }: logins on GitHub.
reactions-if-reviewed-by = lukin tan { $author }
reactions-if-approved = lukin li pona
reactions-if-changes-requested = lukin li wile ante
reactions-if-commented = lukin li toki taso
# A verdict this app has no words for, as GitHub names it.
reactions-if-verdict = lukin li { $state }
reactions-if-body = toki li jo e “{ $body }”
reactions-if-success = pini li pona
reactions-if-failure = pini li pakala
reactions-if-result = pini li { $state }
reactions-if-comment-by = toki lili tan { $author }
# Also in an event, with the next two: of whom the review was requested, and whose PR it is.
reactions-requested-of = wile lukin tawa { $reviewer }
reactions-requested-of-me = wile lukin tawa sina
reactions-pr-of = PR tan { $author }
# { $folder }: its path.
reactions-if-session-in = tenpo pali lon { $folder }
# Of the question the session asks, or of its last reply.
reactions-if-question = toki seme li jo e “{ $body }”
reactions-if-last-reply = toki pini pi jan ilo li jo e “{ $body }”
reactions-if-question-or-reply = toki seme anu toki pini pi jan ilo li jo e “{ $body }”

## The event that ran it

reactions-event-review = lukin
reactions-event-checks = pini CI
reactions-event-comment = toki lili
reactions-event-review-request = wile lukin
reactions-event-question = toki seme tan tenpo pali
reactions-event-turn-ended = pini pi wan toki
reactions-event-stopped = awen pi tenpo pali
reactions-event-schedule = tenpo { $time }
# By ▷.
reactions-event-manual = sina open e ona
# { $kind }: one of the first four above. { $what }: the number and title of what it was on, such as #12 Fix it.
reactions-event = { $kind } { $what }
# { $detail }: who, and the verdict or the result, with common-dot between them.
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = pona
reactions-verdict-changes-requested = wile ante
reactions-verdict-commented = toki taso
reactions-result-success = pona
reactions-result-failure = pakala

## What came of a run

reactions-skipped-no-worktree = worktree li lon ala. tan ni la ona li pali ala
reactions-skipped-daily-limit = tenpo suno 1 la open li jo e selo. selo li kama. tan ni la ona li pali ala
reactions-not-started = mi ken ala open
reactions-running = ona li pali
reactions-no-reply = toki ala li kama
reactions-open-session = o open e tenpo pali
reactions-session-ended = tenpo pali pini

## The records of the runs

reactions-history = lipu pali
reactions-history-note = lipu pi pali Reaction
reactions-filter-automations = o alasa kepeken nimi anu ijo kama
reactions-filter = o alasa kepeken nimi Reaction anu ijo kama
reactions-runs = pali { $count }
reactions-no-runs = lipu pali li jo e ala.
reactions-runs-shown = mi lukin e pali { $shown } / { $total }
reactions-runs-more = o lukin e pali ante { $count }
# The headings of the columns; the name is under 自動処理, or Reaction as it is.
reactions-column-time = tenpo
reactions-column-automation = pali ilo
reactions-column-event = ijo kama
reactions-column-result = pini
reactions-sort-none = nasin: nanpa wan
reactions-sort-time = nasin: tenpo
reactions-sort-automation = nasin: pali ilo
reactions-sort-reaction = nasin: Reaction
reactions-name-deleted = { $name } (ona li weka)
reactions-history-not-loaded = mi ken ala lukin e lipu pali.
# { $server }: the working server whose records could not be read, and { $why } such as the text above.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

# Before the event, on its line.
reactions-post-event = ijo kama:{ " " }
reactions-post-skipped = pali ala
reactions-post-done = pini
reactions-post-working = ona li pali…
reactions-post-no-reply = toki ala li kama.
