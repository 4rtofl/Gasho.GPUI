# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = অটোমেশন
reactions-automations-list = সব অটোমেশন
reactions-automations-none = কোনো অটোমেশন নেই। তৈরি করতে কোনো সেশনে বলুন, যেমন “PR-এ রিভিউ এলে /auto-review-triage চালাও।”
reactions-with-chrome = Chrome-সহ
reactions-with-chrome-tip = এর শুরু করা সেশনে Claude in Chrome থাকে
reactions-draft = খসড়া (কী করবে ও কখন করবে, এখনও ঠিক হয়নি)
reactions-conditions = শর্ত: { $conditions }
reactions-folder-undecided = এখনও ঠিক হয়নি
reactions-prompt = প্রম্পট
reactions-working-server = ওয়ার্কিং সার্ভার
reactions-last-run = শেষ চলেছে
reactions-never-ran = কখনও নয়

## The list of the Reactions

reactions-new = নতুন Reaction
reactions-group-draft = খসড়া
reactions-group-enabled = সক্রিয়
reactions-group-paused = পজ করা
reactions-enabled = সক্রিয়
reactions-paused = পজ করা
reactions-none-yet = এখনও কোনো Reaction নেই
reactions-none-yet-how = একটি ইমোজি ও নাম বেছে নিয়ে তৈরি করুন। তারপর এর কথোপকথনে ঠিক করুন কী করবে ও কখন করবে।
reactions-older-daemon = { $names }-এর gasho-daemon পুরোনো, তাই সেখানকার অটোমেশন এখানে দেখা যাচ্ছে না। এগুলো Reaction হিসেবে দেখতে gasho-daemon আপডেট করুন।

## A Reaction and its conversation

reactions-not-found = এই Reaction খুঁজে পাওয়া যাচ্ছে না। এটি মুছে ফেলা হয়েছে, অথবা এর ওয়ার্কিং সার্ভার অফলাইনে আছে।
reactions-chat-preparing = কথোপকথন তৈরি করা হচ্ছে…
reactions-chat-failed = কথোপকথন তৈরি করা যায়নি।
reactions-offline = { $server } অফলাইনে আছে। আবার সংযুক্ত হলে যেখানে থেমেছিলেন সেখান থেকেই চালিয়ে যেতে পারবেন।
reactions-intro-draft = এটি কী করবে ও কখন করবে, তা এই কথোপকথনে ঠিক করুন। যেমন লিখুন, “4rtofl/Gasho.Epic-এর কোনো PR-এর রিভিউতে পরিবর্তন চাওয়া হলে, তার worktree-তে /auto-review-triage চালাও।”
reactions-intro = এই কথোপকথনে এর ইভেন্ট, শর্ত ও প্রম্পট বদলাতে পারবেন, বা এটি পজ করতে পারবেন। প্রতিবার চলার পর কী করেছে, তা এখানে পোস্ট হয়।
reactions-pause = পজ করুন
reactions-resume = আবার চালু করুন
reactions-resume-undecided = কী করবে ও কখন করবে তা ঠিক হলে চালু করতে পারবেন
reactions-run-now = এখনই চালান
reactions-run-undecided = কী করবে ও কখন করবে তা ঠিক হলে চালাতে পারবেন
reactions-run-needs-pr = এই Reaction কোনো PR-এর ব্রাঞ্চের worktree-তে চলে, তাই PR ছাড়া এখন চালানো যাবে না
reactions-run-needs-session = এই Reaction থেমে যাওয়া সেশনের ফোল্ডারে চলে, তাই থেমে যাওয়া সেশন ছাড়া এখন চালানো যাবে না
reactions-edit = নাম ও ইমোজি বদলান
reactions-delete-note = এর কথোপকথনও মুছে যাবে।

## Its dialog

reactions-new-note = সাইডবার ও তালিকায় যে ইমোজি ও নাম দেখা যাবে, তা বেছে নিন। তৈরি হয়ে গেলে, কী করবে ও কখন করবে তা এর কথোপকথনে ঠিক করবেন।
reactions-edit-note = সাইডবার ও তালিকায় দেখানো ইমোজি ও নাম বদলান।
reactions-emoji = আইকনের ইমোজি
reactions-no-emoji = ইমোজি নেই (নামের আদ্যক্ষর)
reactions-create = তৈরি করুন
reactions-creating = তৈরি হচ্ছে…
reactions-name-empty = একটি নাম লিখুন।
reactions-name-long = নাম সর্বোচ্চ { $max } অক্ষরের হতে পারে।
reactions-name-taken = এই ওয়ার্কিং সার্ভারে এই নামের একটি Reaction আগে থেকেই আছে।
reactions-not-created = তৈরি করা যায়নি।
reactions-not-run = চালানো যায়নি।

## What starts it (src/automation.rs)

reactions-when-review = { $repo }-এর কোনো PR-এ রিভিউ এলে
reactions-when-checks = { $repo }-এর কোনো PR-এর CI শেষ হলে
reactions-when-comment-issue = { $repo }-এর কোনো ইস্যুতে মন্তব্য এলে
reactions-when-comment-pr = { $repo }-এর কোনো PR-এ মন্তব্য এলে
reactions-when-comment = { $repo }-এর কোনো ইস্যু বা PR-এ মন্তব্য এলে
reactions-when-review-request = { $repo }-এর কোনো PR-এ রিভিউয়ের অনুরোধ এলে
reactions-when-days = প্রতি সপ্তাহে { $days }, { $time }-এ
reactions-when-every-day = প্রতিদিন { $time }-এ
reactions-when-stopped-question = কোনো সেশন প্রশ্ন করে থামলে
reactions-when-stopped-ended = কোনো সেশনের টার্ন শেষ হলে
reactions-when-stopped-either = কোনো সেশন প্রশ্ন করে থামলে বা তার টার্ন শেষ হলে
reactions-when-stopped = কোনো সেশন থামলে
reactions-when-unknown = এমন ট্রিগার যা Gasho-র এই ভার্সন পড়তে পারে না
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = PR-এর ব্রাঞ্চের worktree
reactions-folder-of-stopped = থেমে যাওয়া সেশনের ফোল্ডার

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = { $author }-এর রিভিউ
reactions-if-approved = অনুমোদিত
reactions-if-changes-requested = পরিবর্তন চাওয়া হয়েছে
reactions-if-commented = মন্তব্য করা হয়েছে
reactions-if-verdict = সিদ্ধান্ত { $state }
reactions-if-body = লেখায় “{ $body }” আছে
reactions-if-success = চেক সফল
reactions-if-failure = চেক ব্যর্থ
reactions-if-result = ফলাফল { $state }
reactions-if-comment-by = { $author }-এর মন্তব্য
reactions-requested-of = { $reviewer }-এর কাছে অনুরোধ
reactions-requested-of-me = আপনার কাছে অনুরোধ
reactions-pr-of = { $author }-এর PR
reactions-if-session-in = { $folder }-এর ভেতরের সেশন
reactions-if-question = প্রশ্নে “{ $body }” আছে
reactions-if-last-reply = শেষ জবাবে “{ $body }” আছে
reactions-if-question-or-reply = প্রশ্নে বা শেষ জবাবে “{ $body }” আছে

## The event that ran it

reactions-event-review = রিভিউ
reactions-event-checks = CI শেষ
reactions-event-comment = মন্তব্য
reactions-event-review-request = রিভিউয়ের অনুরোধ
reactions-event-question = সেশনের প্রশ্ন
reactions-event-turn-ended = টার্ন শেষ
reactions-event-stopped = সেশন থেমেছে
reactions-event-schedule = শিডিউল: { $time }
reactions-event-manual = ম্যানুয়ালি চালানো হয়েছে
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = অনুমোদিত
reactions-verdict-changes-requested = পরিবর্তন চাওয়া হয়েছে
reactions-verdict-commented = মন্তব্য করা হয়েছে
reactions-result-success = সফল
reactions-result-failure = ব্যর্থ

## What came of a run

reactions-skipped-no-worktree = worktree না থাকায় বাদ দেওয়া হয়েছে
reactions-skipped-daily-limit = দৈনিক সীমা পূর্ণ হওয়ায় বাদ দেওয়া হয়েছে
reactions-not-started = শুরু করা যায়নি
reactions-running = চলছে
reactions-no-reply = জবাবে কোনো লেখা নেই
reactions-open-session = সেশন খুলুন
reactions-session-ended = সেশন শেষ হয়েছে

## The records of the runs

reactions-history = ইতিহাস
reactions-history-note = প্রতিবার চলার সময় Reactions কী করেছে
reactions-filter-automations = নাম বা ইভেন্ট দিয়ে অটোমেশন ফিল্টার করুন
reactions-filter = নাম বা ইভেন্ট দিয়ে Reactions ফিল্টার করুন
reactions-runs = { $count } বার চলেছে
reactions-no-runs = এখনও একবারও চলেনি।
reactions-runs-shown = { $total }টির মধ্যে { $shown }টি দেখানো হচ্ছে
reactions-runs-more = আরও { $count }টি দেখান
reactions-column-time = সময়
reactions-column-automation = অটোমেশন
reactions-column-event = ইভেন্ট
reactions-column-result = ফলাফল
reactions-sort-none = সাজান: ডিফল্ট ক্রম
reactions-sort-time = সাজান: সময়
reactions-sort-automation = সাজান: অটোমেশন
reactions-sort-reaction = সাজান: Reaction
reactions-name-deleted = { $name } (মুছে ফেলা হয়েছে)
reactions-history-not-loaded = ইতিহাস লোড করা যায়নি।
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = ইভেন্ট:{ " " }
reactions-post-skipped = বাদ দেওয়া হয়েছে
reactions-post-done = সম্পন্ন
reactions-post-working = কাজ চলছে…
reactions-post-no-reply = জবাবে কোনো লেখা নেই।
