# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = ডিফল্ট ({ $model })
composer-model-default-note = Claude Code-এর ডিফল্ট (প্রস্তাবিত) মডেল
composer-model-opus-note = জটিল কাজ ও রোজকার কাজের জন্য
composer-model-fable-note = সবচেয়ে কঠিন সমস্যার জন্য
composer-model-sonnet-note = সহজ কাজ দক্ষতার সঙ্গে করে
composer-model-haiku-note = ছোট প্রশ্নের সবচেয়ে দ্রুত উত্তর
composer-model-now = এখনকার মডেল
composer-model-api-note = API সংযোগের মডেল (বদলানো যায় না)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = অন্যান্য মডেল
composer-switches-on-send = পাঠানোর সময় বদলাবে
composer-switches-on-send-simplify = পাঠানোর সময় বদলাবে (জবাব সহজ করুন: চালু)
composer-switches-on-send-to = পাঠানোর সময় বদলে { $names } হবে
composer-effort-low = গতিকে অগ্রাধিকার দেয়
composer-effort-medium = সাধারণ
composer-effort-high = ভালোভাবে ভাবে
composer-effort-xhigh = আরও ভালোভাবে ভাবে
composer-effort-max = যতটা সম্ভব ভালোভাবে ভাবে
composer-effort-and-ultracode = Effort ও Ultracode
composer-tools-heading = টুল
composer-tools-both = Ultracode ও Fast
composer-tools-simplify = জবাব সহজ করুন
composer-tools-simplify-on = জবাব সহজ করুন (চালু)
composer-tools-goal = লক্ষ্য
composer-tools-goal-about = পরের মেসেজটি লক্ষ্য হবে

## The message box

composer-placeholder = এজেন্টের জন্য প্রম্পট লিখুন…
composer-chat-placeholder = মেসেজ লিখুন…
composer-read-only = Gasho থেকে এই সেশনে লেখা যায় না
composer-shell = শেল
composer-shell-tip = “!” দিয়ে শুরু হওয়া ইনপুট Claude Code-এর শেল মোডে সরাসরি শেল কমান্ড হিসেবে চলে
composer-send = পাঠান
composer-send-run = চালান
composer-send-schedule = শিডিউল করুন
composer-send-stop = থামান (Esc)
composer-session-starting = সেশন শুরু হওয়ার অপেক্ষা করা হচ্ছে…
composer-session-ended = এই সেশন শেষ হয়ে গেছে

## The line under the message box

composer-hint-send = { $keys } দিয়ে পাঠান
composer-hint-run = { $keys } দিয়ে শেল কমান্ড চালান
composer-hint-break = { $keys } দিয়ে নতুন লাইন
composer-hint-not-started-here = এই সেশন Gasho থেকে শুরু হয়নি, তাই এতে কিছু পাঠানো যায় না
composer-too-long = আপনার মেসেজটি খুব লম্বা। এটি 20,000 অক্ষরের মধ্যে রাখুন।
composer-waiting-to-send = { $count }টি মেসেজ অপেক্ষায় আছে। কাজ শেষ হলে পরপর পাঠানো হবে।
composer-waiting-elsewhere = এটির উত্তর Gasho থেকে দেওয়া যায় না। টার্মিনালে বা অফিশিয়াল অ্যাপে উত্তর দিন।
composer-unsent = সংযোগ বিচ্ছিন্ন হয়ে গেছে, তাই আপনার শেষ প্রম্পটটি হয়তো পৌঁছায়নি।
composer-unsent-put-back = মেসেজ বক্সে ফিরিয়ে আনুন
composer-unsent-put-back-of = মেসেজ বক্সে ফিরিয়ে আনুন (আরও { $count }টি বাকি)
composer-session-no-model = এই সেশনে মডেল বদলানো যায় না।
composer-session-no-effort = এই সেশনে Effort বদলানো যায় না।
composer-session-no-ultracode = এই সেশনে Ultracode ব্যবহার করা যায় না।
composer-session-no-fast = এই সেশনে Fast ব্যবহার করা যায় না।
composer-model-no-model = বর্তমান মডেলটি বদলানো যায় না।
composer-model-no-effort = বর্তমান মডেলে Effort বদলানো যায় না।
composer-model-no-ultracode = বর্তমান মডেলে Ultracode ব্যবহার করা যায় না।
composer-model-no-fast = বর্তমান মডেলে Fast ব্যবহার করা যায় না।

## Attachments (src/attachment.rs)

composer-attach = ফাইল অ্যাটাচ করুন
composer-plus-tip = ফাইল অ্যাটাচ করা ও আরও অনেক কিছু
composer-drop = অ্যাটাচ করতে এখানে ছাড়ুন
composer-attach-not-to-shell = শেল কমান্ডে ফাইল অ্যাটাচ করা যায় না
composer-attach-shell = শেল কমান্ডে ফাইল অ্যাটাচ করা যায় না।
composer-attach-shell-remove = শেল কমান্ডে ফাইল অ্যাটাচ করা যায় না। অ্যাটাচমেন্টগুলো সরান।
composer-attach-too-many = সর্বোচ্চ { $count }টি ফাইল অ্যাটাচ করতে পারবেন
composer-attach-too-large = { $name } { $size } MB-এর চেয়ে বড়
composer-attach-too-large-together = সব অ্যাটাচমেন্ট মিলিয়ে সর্বোচ্চ { $size } MB হতে পারে
composer-attach-too-large-to-send = সব অ্যাটাচমেন্ট মিলিয়ে সর্বোচ্চ { $size } MB হতে পারে।
composer-attach-unreadable = { $name } পড়া যায়নি: { $error }
composer-attach-folder = { $name } একটি ফোল্ডার, তাই অ্যাটাচ করা যায় না
composer-attach-not-a-file = { $name } সাধারণ ফাইল নয়, তাই অ্যাটাচ করা যায় না
composer-attach-problems = { $first } (এবং আরও { $count }টি)

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count }টি প্রম্পট পাঠানো হয়েছে
composer-waiting-cancel = বাতিল করুন
composer-waiting-sending = পাঠানো হচ্ছে…
composer-waiting-until-done = কাজ শেষ হলে পাঠানো হবে
composer-waiting-until-done-turn = কাজ শেষ হলে পাঠানো হবে · টার্ন { $turn } হবে
composer-waiting-for-step = এই ধাপের পরে পৌঁছাবে · বাতিল করা যাবে না
composer-waiting-until-step = এই ধাপের পরে পৌঁছাবে
composer-waiting-for-answer = আপনি অনুরোধের উত্তর দিলে পৌঁছাবে
composer-waiting-to-join = আগের প্রম্পটের কাজের সঙ্গে যুক্ত হবে

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = মেসেজ শিডিউল করুন
composer-schedule-at = { $date }, { $hour }:{ $minute }
composer-schedule-sending = { $time }-এ পাঠানো হবে ({ $left })
composer-schedule-soon = একটু পরেই
composer-schedule-in-minutes = { $count } মিনিট পরে
composer-schedule-in-hours = { $count } ঘণ্টা পরে
composer-schedule-in-hours-minutes = { $hours } ঘণ্টা { $minutes } মিনিট পরে
composer-schedule-in-days = { $count } দিন পরে
composer-schedule-in-days-hours = { $days } দিন { $hours } ঘণ্টা পরে
composer-schedule-sends-note = { $sending }, এই স্ক্রিন বন্ধ থাকলেও।
composer-schedule-failed = { $time }-এর মেসেজটি পাঠানো যায়নি
composer-schedule-change = বদলান
composer-schedule-cancel = বাতিল করুন
composer-schedule-dismiss = সরিয়ে দিন
composer-schedule-no-files = অ্যাটাচমেন্টসহ মেসেজ শিডিউল করা যায় না। অ্যাটাচমেন্ট সরান, অথবা শিডিউল বাদ দিন।
composer-schedule-no-goal = লক্ষ্য শিডিউল করা যায় না। লক্ষ্য বন্ধ করুন, অথবা শিডিউল বাদ দিন।
composer-schedule-past = পাঠানোর সময় পেরিয়ে গেছে। অন্য সময় বেছে নিন।
composer-schedule-not-kept = শিডিউল করা যায়নি।
composer-schedule-not-canceled = বাতিল করা যায়নি।
composer-schedule-heading = মেসেজ শিডিউল করুন
composer-schedule-edit-heading = পাঠানোর সময় বদলান
composer-schedule-time = সময়
composer-schedule-pick-later = পেরিয়ে যাওয়া সময় বেছে নেওয়া যায় না।
composer-schedule-confirm = নিশ্চিত করুন
composer-schedule-not-changed = সময় বদলানো যায়নি।

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = টার্ন { $turn } · { $heading }
composer-next-if-stopped = উত্তর না দিয়ে থামালে, এরপর আপনার পাঠানো প্রথম প্রম্পটটি আসবে
composer-next-if-denied = প্রত্যাখ্যান করলে, এরপর আপনার পাঠানো প্রথম প্রম্পটটি আসবে

## A permission request

composer-permission-heading = অনুমতির অনুরোধ
composer-permission-input = ইনপুট
composer-permission-allow = অনুমতি দিন
composer-permission-always = সবসময় অনুমতি দিন ({ $what })
composer-permission-always-tip = এখন থেকে জিজ্ঞেস না করেই অনুমতি দেয়: { $what }
composer-permission-deny = প্রত্যাখ্যান করুন
composer-permission-deny-claude = Claude কাজ থামিয়ে আপনার পরের প্রম্পটের অপেক্ষা করবে
composer-permission-deny-agent = { $agent }-কে জানানো হয় যে আপনি প্রত্যাখ্যান করেছেন, আর { $agent } সেই অনুযায়ী জবাব দেয়
composer-permission-old-daemon = এই ওয়ার্কিং সার্ভারের gasho-daemon খুব পুরোনো, তাই Gasho থেকে উত্তর দেওয়া যায় না। টার্মিনালে বা অফিশিয়াল অ্যাপে উত্তর দিন।

## A question

composer-question-from = { $agent }-এর প্রশ্ন
composer-question-many = যতগুলো ইচ্ছা বেছে নিন
composer-question-as-message = Gasho থেকে সরাসরি এই প্রশ্নের উত্তর দেওয়া যায় না। উত্তর দিলে টার্মিনালের প্রশ্নটি বন্ধ হয়ে যায়, আর আপনার উত্তর পরের মেসেজ হিসেবে Claude-কে পাঠানো হয়।
composer-question-answered = { $total }টির মধ্যে { $answered }টির উত্তর দেওয়া হয়েছে
composer-question-sent = পাঠানো হয়েছে
composer-question-answer = উত্তর দিন
composer-question-answer-all = সব প্রশ্নের উত্তর দিন
composer-question-stop = উত্তর না দিয়ে থামান
composer-question-stop-claude = উত্তর না দিয়ে Claude-এর কাজ থামায়। Claude আপনার পরের প্রম্পটের অপেক্ষা করে।
composer-question-stop-agent = উত্তর ছাড়াই { $agent }-এর কাছে ফেরত যায়
composer-question-bubble = ✋ প্রশ্ন

## A question to answer in the terminal

composer-terminal-badge = টার্মিনালে উত্তর দিন
composer-terminal-expired = প্রশ্নটির সময় পেরিয়ে গেছে, তাই Gasho থেকে আর উত্তর দেওয়া যাবে না। টার্মিনালে উত্তর দিন।
composer-terminal-undelivered = এই প্রশ্নটি Gasho-তে পৌঁছায়নি, তাই এখান থেকে উত্তর দেওয়া যাবে না। টার্মিনালে উত্তর দিন।
composer-terminal-unanswerable = Gasho থেকে এই প্রশ্নের উত্তর আর দেওয়া যাবে না। টার্মিনালে উত্তর দিন।
composer-terminal-attach = এই সেশনের টার্মিনাল খুলতে ওয়ার্কিং সার্ভারে এই কমান্ডটি চালান (বেরোতে Ctrl+])।
composer-terminal-list = সেশনগুলোর টার্মিনালের তালিকা দেখতে ওয়ার্কিং সার্ভারে এই কমান্ডটি চালান।
composer-terminal-pick = তালিকায় এই সেশনের ফোল্ডারের ({ $folder }) নামটি খুঁজে { $command } দিয়ে খুলুন (বেরোতে Ctrl+])।
composer-terminal-pick-command = gasho-daemon attach <নাম>
composer-open-official-app = অফিশিয়াল অ্যাপে খুলুন

## A plan to approve

composer-plan-heading = পরিকল্পনার অনুমোদন
composer-plan-question = { $agent } একটি পরিকল্পনা তৈরি করেছে। সেই অনুযায়ী এগোবে?
composer-plan-auto = হ্যাঁ, auto মোডে
composer-plan-edits = হ্যাঁ, তবে প্রতিটি এডিট আমি অনুমোদন করব
composer-plan-edits-tip = প্রতিবার ফাইল এডিট করার সময় অনুমতি চায়
composer-plan-revise = কী বদলাতে হবে বলুন
composer-plan-send = পাঠান
composer-plan-stop = থামান
composer-plan-stop-tip = পরিকল্পনা অনুমোদন না করে Claude-এর কাজ থামায়। Claude আপনার পরের প্রম্পটের অপেক্ষা করে।

## The work running in the background

composer-background-heading = ব্যাকগ্রাউন্ডে চলছে
composer-background-show = ব্যাকগ্রাউন্ডে যা চলছে তা দেখান
composer-background-hide = ব্যাকগ্রাউন্ডে যা চলছে তা লুকান
composer-background-stop = থামান
composer-background-stop-tip = Claude Code-এর টাস্কের তালিকায় এটি থামায়। থামানোর কথা Claude-কে জানানো হয়।
composer-background-stop-all = সব থামান
composer-background-stop-all-tip = ব্যাকগ্রাউন্ডে যা যা চলছে, সব থামায়
composer-background-stopping = থামানো হচ্ছে…

## A paused session coming back

composer-resuming = { $agent } আবার চালু হচ্ছে।
composer-not-resumed = আবার চালু করা যায়নি: { $error }
composer-resume-again = আবার চেষ্টা করুন
