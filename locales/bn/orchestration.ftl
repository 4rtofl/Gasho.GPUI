# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = অর্কেস্ট্রেশন

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = এই সেশনটি অর্কেস্ট্রেটর হয়: এটি অন্য এজেন্ট ও মডেলের সেশনকে কাজ দেয় এবং তাদের ফলাফল একসঙ্গে গুছিয়ে আনে।
orchestration-commander-model = অর্কেস্ট্রেটরের মডেল
orchestration-launch = অর্কেস্ট্রেশনসহ শুরু করুন…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $agent }-এর { $limit }
orchestration-limit-of-account = { $agent } ({ $account })-এর { $limit }
orchestration-limit-of-model = { $model } মডেলের সীমা
orchestration-reached = { $limit } শেষ হয়ে গেছে।
orchestration-used = { $limit } { $percent }% ব্যবহার হয়ে গেছে।
orchestration-near = { $limit } শেষ হতে চলেছে।
orchestration-as-reached = { $limit } শেষ হয়ে গিয়েছিল
orchestration-as-used = { $limit } { $percent }% ব্যবহার হয়ে গিয়েছিল
orchestration-as-near = { $limit } শেষ হতে চলেছিল
orchestration-resets = { " " }{ $reset }।
orchestration-reset-done = { " " }এটি এরই মধ্যে রিসেট হয়েছে।
orchestration-stays-once-usable = আবার ব্যবহার করা গেলে এই কথোপকথনেই কাজ চালিয়ে যেতে পারবেন
orchestration-stays-after-reset = রিসেটের পরে এই কথোপকথনেই কাজ চালিয়ে যেতে পারবেন
orchestration-stays = এই কথোপকথনেই আগের মতো কাজ চালিয়ে যেতে পারবেন
orchestration-not-switched = “বদলাবেন না”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = অর্কেস্ট্রেটরের দায়িত্ব হস্তান্তর
orchestration-handoff-about = “হস্তান্তর করুন” চাপলে আপনার বেছে নেওয়া মডেলটি নতুন অর্কেস্ট্রেটর হয়। ধাপগুলোর অগ্রগতি ও চলমান কাজ বুঝে নিয়ে সেটি কাজ চালিয়ে যায়। এই কথোপকথনটি থেকে যাবে।
orchestration-handoff-none = এখন দায়িত্ব নেওয়ার মতো কোনো মডেল নেই। প্রতিটি মডেল হয় ব্যবহার করা যাচ্ছে না, নয়তো তার ব্যবহারের সীমা শেষ হতে চলেছে। এই কথোপকথনটি থেকে যাবে।
orchestration-handoff-best = প্রস্তাবিত
orchestration-handoff-keep = বদলাবেন না
orchestration-handoff-go = হস্তান্তর করুন
orchestration-handoff-going = হস্তান্তর হচ্ছে…
orchestration-handoff-failed = কাজটি করা যায়নি। আবার চেষ্টা করুন।
orchestration-handoff-notice = “{ $session }” হস্তান্তর: { $says }
orchestration-rerouted = { $from } থেকে { $to }-এ বদলানো হয়েছে
orchestration-trust = ফোল্ডারে বিশ্বাস
orchestration-trust-asks = এই ফোল্ডারটি বিশ্বাস করে “{ $name }” শুরু করবেন?
orchestration-trust-about = বিশ্বাস করলে Claude Code এই ফোল্ডারের ফাইল পড়তে ও লিখতে পারবে এবং কমান্ড চালাতে পারবে। ফোল্ডারের ভেতরের সেটিংস ও hooks আপনাকে জিজ্ঞেস না করেই চলতে পারে। Claude Code আপনার সিদ্ধান্ত মনে রাখবে, আর জিজ্ঞেস করবে না।
orchestration-trust-changed = Claude Code-এর সতর্কতা বদলে গেছে, তাই ফোল্ডারটি এখনও বিশ্বাস করা হয়নি। নতুন সতর্কতা দেখে আবার উত্তর দিন।
orchestration-trust-refusing = “বিশ্বাস করবেন না”: কাজটি শুরু হবে না, আর অর্কেস্ট্রেটরকে তা জানানো হবে
orchestration-trust-refuse = বিশ্বাস করবেন না
orchestration-trust-go = বিশ্বাস করে শুরু করুন
orchestration-trust-going = শুরু হচ্ছে…
orchestration-trust-notice = “{ $name }”-এর ফোল্ডারে বিশ্বাস: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } ইনস্টল করা নেই
orchestration-logged-out = { $agent }-এ লগ ইন করা নেই
orchestration-untold = { $agent }-এর অবস্থা জানা যায়নি
orchestration-no-account = এই API সংযোগটি নেই

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count }টি ভূমিকা · { $changed }
orchestration-value-built-in = বিল্ট-ইন
orchestration-value-changed = বদলানো হয়েছে
orchestration-needs-update = আপডেট দরকার
orchestration-old-hub = এর জন্য এমন Gasho সার্ভার (gasho-hub) দরকার, যা এই সেটিংস সেভ করতে পারে। এখানে বদলাতে gasho-hub আপডেট করুন।
orchestration-old-daemon = এই সেটিংস সমর্থন করে এমন gasho-daemon কোনো ওয়ার্কিং সার্ভারেই নেই। এখানে বদলাতে gasho-daemon আপডেট করুন।
orchestration-not-saved-yet = এখানে যা দেখা যাচ্ছে, তা এখনও সেভ হয়নি। আপনার অন্য ডিভাইস ও gasho-daemon এখনও আগের সেটিংসেই চলছে।
orchestration-not-kept = সেভ করা যায়নি: { $why }
orchestration-discard = পরিবর্তন বাতিল করুন
orchestration-save-again = আবার সেভ করুন
orchestration-reset = ডিফল্টে ফেরান
orchestration-reset-ask = অর্কেস্ট্রেশনের সব সেটিংস মুছে বিল্ট-ইন ডিফল্টে ফিরবেন? আপনার যোগ করা ভূমিকা ও বদলানো দক্ষতাও মুছে যাবে।
orchestration-reset-confirm = বিল্ট-ইন ডিফল্টে ফেরান

## Its orchestrator

orchestration-commander = অর্কেস্ট্রেটর
orchestration-commander-about = সেশন শুরুর স্ক্রিনে “অর্কেস্ট্রেশন” চালু করলে শুরুতে যে মডেলটি বেছে নেওয়া থাকে
orchestration-commander-none = ঠিক করা নেই (সেশন শুরুর স্ক্রিনে বেছে নিন)
orchestration-own-model = ডিফল্ট মডেল
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (API সংযোগ)
orchestration-api-of = { $agent }-এর API সংযোগ

## Its roles

orchestration-roles = প্রতিটি ভূমিকার মডেল
orchestration-roles-about = অর্কেস্ট্রেটর যে কাজ দেয়, এগুলো তার ভূমিকা। বিকল্পগুলোর মধ্যে উপর থেকে প্রথম যে মডেলটি ব্যবহার করা যায়, সেটিই ভূমিকাটি নেয়। সব ডিভাইসে একই।
orchestration-role = ভূমিকা
orchestration-role-model = মডেল
orchestration-role-and-model = ভূমিকা ও মডেল
orchestration-role-own = কাস্টম
orchestration-role-changed = বদলানো
orchestration-role-no-model = এখন ব্যবহার করার মতো কোনো মডেল নেই
orchestration-role-others = আরও { $count }টি
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon প্রথমবার কাজ দেওয়ার সময় { $agent }-এর মডেলের তালিকা পড়ে
orchestration-unread-short = ব্যবহার করা যাবে কি না, এখনও জানা নেই
orchestration-role-reset = এই ভূমিকা বিল্ট-ইনে ফেরান
orchestration-role-delete = এই ভূমিকা মুছুন
orchestration-candidate-add = মডেল যোগ করুন…
orchestration-candidate-remove = বিকল্প থেকে সরান
orchestration-role-new = ভূমিকা যোগ করুন
orchestration-role-new-name = ভূমিকার নাম (যেমন: অনুবাদ)
orchestration-role-new-model = মডেল…
orchestration-role-new-add = যোগ করুন
orchestration-role-no-name = ভূমিকার নাম লিখুন।
orchestration-role-there = “{ $name }” আগে থেকেই আছে।
orchestration-role-pick-model = ভূমিকার জন্য একটি মডেল বেছে নিন।
orchestration-role-too-many = বদলানো ও যোগ করা ভূমিকা মিলিয়ে সর্বোচ্চ { $max }টি হতে পারে।

## The Effort of a role

orchestration-effort-recommended = প্রস্তাবিত
orchestration-effort-recommended-of = প্রস্তাবিত ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = নির্দিষ্ট
orchestration-effort-as-role = ভূমিকার মতোই
orchestration-effort-fixed-about = অর্কেস্ট্রেটর যা-ই ঠিক করুক, কাজ এই Effort দিয়েই চলে। মডেলে এটি না থাকলে সবচেয়ে কাছেরটি ব্যবহার হয়।
orchestration-effort-about = কাজ কতটা কঠিন, তা দেখে অর্কেস্ট্রেটর ঠিক করে।
orchestration-effort-usual-about = সাধারণত { $usual }। কাজ অনুযায়ী অর্কেস্ট্রেটর এটি বদলাতে পারে।
orchestration-effort-range-about = সাধারণত { $usual }, আর কঠিন কাজে { $hard }। অর্কেস্ট্রেটর এটি বদলাতে পারে।

## What the models are good at

orchestration-models = মডেলের দক্ষতা
orchestration-models-about = কাজ দেওয়ার জন্য মডেল বেছে নেওয়ার সময় অর্কেস্ট্রেটর এটি পড়ে। সব ডিভাইসে একই।
orchestration-models-others = অন্যান্য মডেল ({ $count })
orchestration-models-none = এখনও কিছু লেখা হয়নি
orchestration-tags = দক্ষতা (কমা দিয়ে আলাদা করুন)
orchestration-tags-example = যেমন: দ্রুত, গবেষণা
orchestration-tags-too-many = সর্বোচ্চ { $max }টি দক্ষতা লিখতে পারবেন।
orchestration-tag-too-long = প্রতিটি দক্ষতা সর্বোচ্চ { $max } অক্ষরের হতে পারে।
orchestration-note = নোট
orchestration-note-example = যেমন: Rust কোড রিভিউয়ে ভালো
orchestration-model-reset = বিল্ট-ইনে ফেরান
orchestration-model-clear = লেখা মুছুন

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = ব্যবহারের সীমা শেষ হতে চললে
orchestration-limits-about = সীমার কতটা ব্যবহার হলে অন্য মডেলে বদলানো হবে, যাতে সীমা শেষ হয়ে কাজ থেমে না যায়। দেওয়া কাজ স্বয়ংক্রিয়ভাবে বদলায়, আর অর্কেস্ট্রেটর বদলানোর আগে আপনাকে জিজ্ঞেস করা হয়। সব ডিভাইসে একই।
orchestration-limits-worker = দেওয়া কাজ
orchestration-limits-worker-about = এতটা ব্যবহার হলে কাজটি স্বয়ংক্রিয়ভাবে ভূমিকার পরের বিকল্পে চলে যায়
orchestration-limits-commander-about = এতটা ব্যবহার হলে অন্য মডেলে হস্তান্তর করবেন কি না, তা কথোপকথনে জিজ্ঞেস করা হয়
orchestration-limits-default = { $share }% (ডিফল্ট)
