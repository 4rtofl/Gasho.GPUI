# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automations
# Over the automations; those they ran are under reactions-history.
reactions-automations-list = All automations
reactions-automations-none = There are no automations. To make one, ask for it in a session, such as “When a PR is reviewed, run /auto-review-triage.”
reactions-with-chrome = With Chrome
reactions-with-chrome-tip = The sessions it starts have Claude in Chrome
reactions-draft = Draft (what it does and when isn’t decided yet)
# { $conditions }: the conditions below, with common-comma between them.
reactions-conditions = Conditions: { $conditions }
reactions-folder-undecided = Not decided yet
# The text sent to the session it starts.
reactions-prompt = Prompt
reactions-working-server = Working server
reactions-last-run = Last run
reactions-never-ran = Never

## The list of the Reactions

reactions-new = New Reaction
# The groups.
reactions-group-draft = Drafts
reactions-group-enabled = Active
reactions-group-paused = Paused
# The badge of one automation.
reactions-enabled = Active
reactions-paused = Paused
reactions-none-yet = No Reactions yet
reactions-none-yet-how = Pick an emoji and a name to create one, then decide in its conversation what it does and when.
# { $names }: working servers, with reactions-side-by-side between them.
reactions-older-daemon = gasho-daemon is outdated on { $names }, so the automations there aren’t shown here. Update it to see them as Reactions.

## A Reaction and its conversation

reactions-not-found = This Reaction can’t be found. It was deleted, or its working server is offline.
reactions-chat-preparing = Getting the conversation ready…
reactions-chat-failed = Couldn’t get the conversation ready.
reactions-offline = { $server } is offline. You can continue the conversation once it connects.
reactions-intro-draft = Decide in this conversation what it does and when. For example, write “When a review requests changes on a PR in 4rtofl/Gasho.Epic, run /auto-review-triage in its worktree.”
reactions-intro = In this conversation, you can change its event, conditions, and prompt, or pause it. What it did is posted here each time it runs.
reactions-pause = Pause
reactions-resume = Resume
reactions-resume-undecided = You can turn it on once what it does and when are decided
reactions-run-now = Run now
reactions-run-undecided = You can run it once what it does and when are decided
reactions-run-needs-pr = This Reaction runs in the worktree of a PR’s branch, so it can’t run now without a PR
reactions-run-needs-session = This Reaction runs in the folder of a session that stopped, so it can’t run now without one
reactions-edit = Change name and emoji
# Beside 削除する and やめる, in little room.
reactions-delete-note = Deletes its conversation too.

## Its dialog

reactions-new-note = Pick the emoji and name shown in the sidebar and the list. Once it’s created, you decide in its conversation what it does and when.
reactions-edit-note = Change the emoji and name shown in the sidebar and the list.
reactions-emoji = Icon emoji
reactions-no-emoji = No emoji (the name’s initials)
reactions-create = Create
reactions-creating = Creating…
reactions-name-empty = Enter a name.
reactions-name-long = Names can be up to { $max } characters long.
reactions-name-taken = This working server already has a Reaction with that name.
reactions-not-created = Couldn’t create it.
reactions-not-run = Couldn’t run it.

## What starts it (src/automation.rs)

# { $repo }: such as 4rtofl/Gasho.Epic.
reactions-when-review = When a PR in { $repo } is reviewed
reactions-when-checks = When CI finishes on a PR in { $repo }
reactions-when-comment-issue = When an issue in { $repo } gets a comment
reactions-when-comment-pr = When a PR in { $repo } gets a comment
reactions-when-comment = When an issue or PR in { $repo } gets a comment
reactions-when-review-request = When a review is requested on a PR in { $repo }
# { $time }: such as 09:00. { $days }: of time-weekdays, with reactions-side-by-side between them.
reactions-when-days = Every { $days } at { $time }
reactions-when-every-day = Every day at { $time }
# Of the sessions in a folder.
reactions-when-stopped-question = When a session stops with a question
reactions-when-stopped-ended = When a session finishes its turn
reactions-when-stopped-either = When a session stops with a question or finishes its turn
# How it stops is one this app does not know.
reactions-when-stopped = When a session stops
reactions-when-unknown = A trigger this version of Gasho can’t read
# Between days of the week, or working servers: { $before } is one or more of them, and { $next } the next.
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = The worktree of the PR’s branch
reactions-folder-of-stopped = The folder of the session that stopped

## The conditions on it, listed after reactions-conditions

# { $author }, { $reviewer }: logins on GitHub.
reactions-if-reviewed-by = reviewed by { $author }
reactions-if-approved = approved
reactions-if-changes-requested = changes requested
reactions-if-commented = commented
# A verdict this app has no words for, as GitHub names it.
reactions-if-verdict = verdict is { $state }
reactions-if-body = text contains “{ $body }”
reactions-if-success = checks passed
reactions-if-failure = checks failed
reactions-if-result = result is { $state }
reactions-if-comment-by = comment by { $author }
# Also in an event, with the next two: of whom the review was requested, and whose PR it is.
reactions-requested-of = requested from { $reviewer }
reactions-requested-of-me = requested from you
reactions-pr-of = PR by { $author }
# { $folder }: its path.
reactions-if-session-in = session in { $folder }
# Of the question the session asks, or of its last reply.
reactions-if-question = question contains “{ $body }”
reactions-if-last-reply = last reply contains “{ $body }”
reactions-if-question-or-reply = question or last reply contains “{ $body }”

## The event that ran it

reactions-event-review = Review
reactions-event-checks = CI finished
reactions-event-comment = Comment
reactions-event-review-request = Review request
reactions-event-question = Question from a session
reactions-event-turn-ended = Turn finished
reactions-event-stopped = Session stopped
reactions-event-schedule = Schedule: { $time }
# By ▷.
reactions-event-manual = Run manually
# { $kind }: one of the first four above. { $what }: the number and title of what it was on, such as #12 Fix it.
reactions-event = { $kind }: { $what }
# { $detail }: who, and the verdict or the result, with common-dot between them.
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = approved
reactions-verdict-changes-requested = changes requested
reactions-verdict-commented = commented
reactions-result-success = passed
reactions-result-failure = failed

## What came of a run

reactions-skipped-no-worktree = Skipped because there’s no worktree
reactions-skipped-daily-limit = Skipped because the daily limit was reached
reactions-not-started = Couldn’t start
reactions-running = Running
reactions-no-reply = No reply text
reactions-open-session = Open session
reactions-session-ended = Session ended

## The records of the runs

reactions-history = History
reactions-history-note = What Reactions did each time they ran
reactions-filter-automations = Filter automations by name or event
reactions-filter = Filter Reactions by name or event
reactions-runs = { $count ->
    [one] { $count } run
   *[other] { $count } runs
}
reactions-no-runs = No runs yet.
reactions-runs-shown = Showing { $shown } of { $total }
reactions-runs-more = Show { $count } more
# The headings of the columns; the name is under 自動処理, or Reaction as it is.
reactions-column-time = Time
reactions-column-automation = Automation
reactions-column-event = Event
reactions-column-result = Result
reactions-sort-none = Sort: Default order
reactions-sort-time = Sort: Time
reactions-sort-automation = Sort: Automation
reactions-sort-reaction = Sort: Reaction
reactions-name-deleted = { $name } (deleted)
reactions-history-not-loaded = Couldn’t load the history.
# { $server }: the working server whose records could not be read, and { $why } such as the text above.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

# Before the event, on its line.
reactions-post-event = Event:{ " " }
reactions-post-skipped = Skipped
reactions-post-done = Done
reactions-post-working = Working…
reactions-post-no-reply = There’s no reply text.
