# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 ঘণ্টা
usage-week = সাপ্তাহিক
usage-model-week = { $model } সাপ্তাহিক
usage-limit = সীমা
usage-span-minutes = { $count } মিনিটের
usage-span-hours = { $count } ঘণ্টার
usage-span-days = { $count } দিনের

## The limits' names where there is room

usage-five-hour-limit = 5 ঘণ্টার সীমা
usage-week-limit = সাপ্তাহিক সীমা
usage-week-limit-all = সাপ্তাহিক সীমা (সব মডেল)
usage-week-limit-of = সাপ্তাহিক সীমা ({ $name })
usage-five-hour-limit-of = 5 ঘণ্টার সীমা ({ $name })
usage-plan-limit = ব্যবহারের সীমা
usage-span-limit = { $span } সীমা
usage-span-limit-of = { $span } সীমা ({ $name })

## When a limit starts again

usage-reset-done = রিসেট হয়েছে
usage-reset-at = { $time }-এ রিসেট হবে
usage-reset-on = { $weekday }, { $date }, { $time }-এ রিসেট হবে
usage-reset-in = { $time } পরে
usage-reset-until = { $time } পর্যন্ত
usage-week-day = এখন: 7 দিনের মধ্যে { $day } নম্বর দিন

## The footer

usage-reconnecting = আবার সংযোগ করা হচ্ছে…
usage-connected-tip = Gasho সার্ভারের সঙ্গে সংযুক্ত
usage-reconnecting-tip = Gasho সার্ভারের সঙ্গে আবার সংযোগ করা হচ্ছে
usage-context = কনটেক্সট
usage-machine-memory = { $machine } মেমোরি
usage-memory-unsupported = সমর্থিত নয়

## The details the footer opens on

usage-memory-of = { $machine }-এর মেমোরি
usage-context-tokens = { $used } / { $size } টোকেন
usage-from-reply = শেষ জবাবের সময়ের মান ({ $when })
usage-from-claude = Claude.ai থেকে পড়া ({ $when })
usage-from-agy = agy usage থেকে পড়া ({ $when })
usage-from-codex = Codex থেকে পাওয়া ({ $when })
usage-from-codex-plan = Codex থেকে পাওয়া, { $plan } প্ল্যান ({ $when })
usage-offline = ওয়ার্কিং সার্ভারটি অফলাইনে আছে। শেষ পাওয়া মান দেখানো হচ্ছে।
usage-reading = ব্যবহারের সীমা পড়া হচ্ছে…
usage-reading-models = প্রতিটি মডেলের সাপ্তাহিক সীমা পড়া হচ্ছে…
usage-none-yet = Claude.ai প্ল্যানে ব্যবহার করলে প্রথম জবাবের পর ব্যবহারের সীমা দেখা যায়।
usage-no-plan = এই ওয়ার্কিং সার্ভারের Claude Code কোনো Claude.ai প্ল্যানে চলছে না, তাই ব্যবহারের সীমা নেই।
usage-models-by-login = এই ওয়ার্কিং সার্ভারের Claude Code লগইন দিয়ে প্রতিটি মডেলের সাপ্তাহিক সীমা পড়া যায় না।
usage-models-outdated = এই ওয়ার্কিং সার্ভারের gasho-daemon পুরোনো, তাই প্রতিটি মডেলের সাপ্তাহিক সীমা পড়া যায় না।
usage-models-not-shown = { $problem } প্রতিটি মডেলের সাপ্তাহিক সীমা দেখানো যাচ্ছে না।
usage-read-again = আবার পড়ুন

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = { $since } ধরে ডেটাবেসে (hub.db) লেখা যাচ্ছে না (শেষ ব্যর্থ চেষ্টা: { $last })। স্ক্রিন আপডেট হতে থাকবে ও আপনি কাজ চালিয়ে যেতে পারবেন, কিন্তু এই সময়ের ইভেন্ট, বিজ্ঞপ্তি ও অ্যাকশনের রেকর্ড থাকবে না। Gasho সার্ভারের মেশিনে ডিস্কের খালি জায়গা এবং hub.db-তে লেখা যায় কি না দেখুন। { $error }
