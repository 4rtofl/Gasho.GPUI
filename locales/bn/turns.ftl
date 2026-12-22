# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = সম্পন্ন
turns-state-ask = প্রশ্ন
turns-state-wait = অপেক্ষায়
turns-state-working = কাজ চলছে
turns-state-progress = চলমান
turns-state-post = পোস্ট

## What the message box says while it is empty

turns-placeholder-reaction = কী করবে ও কখন করবে লিখুন
turns-placeholder-next = পরের প্রম্পট পাঠান
turns-placeholder-next-number = পাঠালে টার্ন { $turn } শুরু হবে ও সর্বশেষ টার্নে চলে যাবেন
turns-placeholder-interrupt = কাজের মাঝেই প্রম্পট পাঠান
turns-placeholder-interrupt-number = পাঠালে টার্ন { $turn }-এর কাজে যুক্ত হবে
turns-placeholder-after-work = এই কাজের পরে পাঠানোর প্রম্পট
turns-placeholder-after-work-number = পাঠালে এই কাজের পরে টার্ন { $turn } শুরু হবে

## The button to the latest turn, over the message box

turns-latest = সর্বশেষ টার্নে ফিরে যান (টার্ন { $turn })
turns-latest-working = টার্ন { $turn }-এ কাজ চলছে · দেখুন
turns-latest-waiting = টার্ন { $turn } আপনার অপেক্ষায় · দেখুন
turns-latest-ask = টার্ন { $turn }-এ আপনার জন্য প্রশ্ন আছে · দেখুন
turns-latest-done = টার্ন { $turn } সম্পন্ন · দেখুন

## The row of the turns, and what shows over one the pointer is on

turns-earlier = আগের { $count }টি
turns-preview = টার্ন { $turn } · { $from } → { $to }
turns-preview-state = টার্ন { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = আপনি: { $prompt }

## The list of the turns

turns-list = তালিকা
turns-list-all = { $count }টি টার্ন, নতুনগুলো আগে
turns-list-found = { $count }টি টার্ন
turns-list-none = কোনো টার্ন মেলেনি
turns-list-gap = — { $from } থেকে { $to } পর্যন্ত কিছু নেই

## A turn's page

turns-heading = টার্ন { $turn } · আপনি
turns-heading-at = টার্ন { $turn } · আপনি · { $time }
turns-heading-post = টার্ন { $turn } · { $name } চলেছে · { $time }
turns-post-event = ইভেন্ট: { $event }
turns-post-ran = { $name } চলেছে
turns-answers-ask = টার্ন { $turn }-এর প্রশ্নের উত্তর
turns-answered-by = আপনার উত্তর: “{ $prompt }” (টার্ন { $turn })
turns-took = { $time } · { $minutes } মিনিট
turns-added = যোগ করা হয়েছে
turns-added-at = যোগ করা হয়েছে · { $time }-এ পৌঁছেছে
turns-stop-hook = Stop hook-এর কারণে চালিয়ে গেছে
turns-steps-hidden = দেখানো হয়নি: মাঝের { $said }টি মেসেজ ও { $tools }টি টুল কল
turns-steps-show = দেখান
turns-steps-hide = লুকান

## A turn just sent, or under way

turns-sent-sending = পাঠানো হচ্ছে…
turns-sent-starting = কাজ শুরু হচ্ছে…
turns-working-tool = কাজ চলছে · টুল কল { $call }
turns-answer-comes = কাজ শেষ হলে উত্তর এখানে দেখা যাবে।
turns-waiting = আপনার অপেক্ষায়
turns-waiting-tip = মেসেজ বক্সে উত্তর দিন

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = { $what }-এর অনুমতি দেওয়া হয়েছে
turns-answer-always = এখন থেকে { $what }-এর অনুমতি দেওয়া হয়েছে
turns-answer-deny = { $what } প্রত্যাখ্যান করা হয়েছে
turns-answer-question = প্রশ্নের উত্তর দেওয়া হয়েছে: { $what }
turns-answer-approve = পরিকল্পনা অনুমোদন করা হয়েছে
turns-answer-revise = পরিকল্পনায় পরিবর্তন চাওয়া হয়েছে: { $what }

## Skills

turns-skill = স্কিল
turns-skill-started = { $skill } শুরু হয়েছে
turns-skills-used = ব্যবহৃত স্কিল
turns-skill-by-person = আপনি টাইপ করেছেন
turns-skill-by-claude = Claude ব্যবহার করেছে
turns-skill-args = আর্গুমেন্ট
turns-skill-tools = এটি চলার সময় { $count }টি টুল কল
turns-skill-using = { $skill } ব্যবহার হচ্ছে
turns-skill-using-since = { $skill } ব্যবহার হচ্ছে · { $time } থেকে

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = তৈরি হচ্ছে
turns-reply-complete = সম্পন্ন
turns-reply-error = ত্রুটি
turns-reply-cancelled = থামানো হয়েছে
turns-working-since = কাজ চলছে · { $time } থেকে
turns-reply-haiku = শিরোনামটি Haiku-র লেখা
turns-reply-regenerate = আবার তৈরি করুন
turns-reply-not-regenerated = জবাবটি আবার তৈরি করা যায়নি: { $error }
turns-reply-not-sent = প্রম্পট পাঠানো যায়নি।
turns-reply-maybe-sent = প্রম্পটটি হয়তো পাঠানো হয়নি। কথোপকথনে না থাকলে আবার চেষ্টা করুন।
turns-cvp = CVP ({ $tier })
turns-cvp-account = অ্যাকাউন্টের সেটিংসে CVP চালু আছে
turns-cvp-on = CVP চালু আছে

## What the agent does while it works

turns-now = এই মুহূর্তে
turns-awaiting-what = যার অপেক্ষায় আছে
turns-awaiting-then = তারপর
turns-told = যা লিখেছে
turns-activity-empty = এখনও কিছু করেনি
turns-activity-waiting = অপেক্ষা করছে
turns-activity-more = আরও { $count }টি ধাপ
turns-activity-less = কম দেখান

## Its steps, and the tool calls in them

turns-steps = ধাপ
turns-steps-done = { $count }টির মধ্যে { $done }টি সম্পন্ন
turns-waiting-steps = ধাপ
turns-waiting-steps-at = ধাপ { $step } / { $steps }
turns-step-tools = { $count }টি টুল কল
turns-step-errors = { $count }টি ত্রুটি
turns-step-running = চলছে
turns-step-success = সফল
turns-step-error = ত্রুটি
turns-step-stopped = থেমে গেছে
turns-step-no-result = কোনো ফলাফল নেই
turns-step-said = মাঝের মেসেজ
turns-step-args = আর্গুমেন্ট
turns-step-no-args = (নেই)

## What runs in the background

turns-background = ব্যাকগ্রাউন্ডে চলছে
turns-background-still = এখনও চলছে
turns-task-monitor = মনিটর
turns-task-agent = সাবএজেন্ট
turns-task-workflow = ওয়ার্কফ্লো
turns-task-shell = শেল
turns-task-since = { $time } ধরে
turns-task-stop = থামান
turns-task-stopping = থামানো হচ্ছে…
turns-task-stop-tip = Claude Code-এর টাস্কের তালিকায় এটি থামায় ও Claude-কে জানায়
