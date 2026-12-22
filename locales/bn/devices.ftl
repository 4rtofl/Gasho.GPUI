# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = ডিভাইস
devices-machines = ওয়ার্কিং সার্ভার
devices-browsers = ব্রাউজার
devices-add-machine = ওয়ার্কিং সার্ভার নিবন্ধন করুন
devices-add-browser = ব্রাউজার নিবন্ধন করুন
devices-shown-once-connected = Gasho সার্ভারের সঙ্গে সংযুক্ত হলে দেখা যাবে।
devices-no-machines = এখনও কোনো ওয়ার্কিং সার্ভার নেই
devices-no-senju = এখনও কোনো Senju নেই

## The sentence at the top, and what it offers

devices-see-changes = পরিবর্তন দেখুন
devices-update-all = সব আপডেট করুন ({ $count })
devices-updating-all = আপডেট হচ্ছে ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = { $version }-এ আপডেট হচ্ছে
devices-lost-machine = { $name }-এর সঙ্গে সংযোগ করা যাচ্ছে না
devices-lost-machine-latin = { $name }-এর সঙ্গে সংযোগ করা যাচ্ছে না
devices-lost-machine-since = রিস্টার্ট হওয়ার পর 2 মিনিটের বেশি পেরিয়ে গেছে
devices-lost-hub = Gasho সার্ভারের সঙ্গে সংযোগ করা যাচ্ছে না
devices-lost-hub-since = রিস্টার্ট হওয়ার পর 2 মিনিটের বেশি পেরিয়ে গেছে
devices-offline = Gasho সার্ভারের সঙ্গে সংযোগ নেই
devices-offline-note = আবার সংযুক্ত হলে এখনকার অবস্থা দেখা যাবে
devices-some-not-updated = কয়েকটি আপডেট করা যায়নি
devices-some-not-updated-to = কয়েকটি { $version }-এ আপডেট করা যায়নি
devices-still-previous = { $count }টি এখনও আগের ভার্সনে আছে
devices-not-logged-in = { $agent }-এ লগ ইন করা নেই
devices-not-logged-in-note = { $machine }-এ { $agent } ব্যবহার করা যাচ্ছে না
devices-db-failing = Gasho সার্ভার তার ডেটাবেসে লিখতে পারছে না
devices-db-failing-note = এই সময়ের ইভেন্ট, বিজ্ঞপ্তি ও অ্যাকশনের রেকর্ড থাকছে না
devices-checking = সর্বশেষ ভার্সন খোঁজা হচ্ছে
devices-update-out = { $version } পাওয়া যাচ্ছে
devices-can-update = আপডেট করা যাবে: { $names }
devices-update-by-command = সংশ্লিষ্ট মেশিনেই কমান্ড চালিয়ে আপডেট করুন: { $names }
devices-machine-count = { $count }টি ওয়ার্কিং সার্ভার
devices-updated-to = { $version }-এ আপডেট হয়েছে
devices-does-not-check = এই Gasho সার্ভার সর্বশেষ ভার্সন খোঁজে না
devices-check-failed = সর্বশেষ ভার্সন খোঁজা যায়নি
devices-latest-unknown = সর্বশেষ ভার্সন এখনও জানা যায়নি
devices-all-latest = সবকিছু আপ-টু-ডেট আছে
devices-checked = { $ago } যাচাই করা হয়েছে
devices-check-now = এখনই যাচাই করুন

## The steps of an update

devices-step-install = নতুন ভার্সন ইনস্টল হচ্ছে
devices-step-check = চালু হতে পারে কি না দেখা হচ্ছে
devices-step-wait = অপেক্ষায় থাকা প্রম্পট পাঠানো শেষ হওয়ার অপেক্ষা করা হচ্ছে
devices-step-restart = ভার্সন বদলে রিস্টার্ট হচ্ছে
devices-step-trial = নতুন ভার্সন পরীক্ষা করা হচ্ছে
devices-step-unknown = কাজ চলছে
devices-hub-step-check = চালু হতে ও ডেটাবেস খুলতে পারে কি না দেখা হচ্ছে
devices-hub-step-drain = চলমান কমান্ড শেষ হওয়ার অপেক্ষা করা হচ্ছে
devices-hub-step-restart = ভার্সন বদলে রিস্টার্ট হচ্ছে
devices-hub-step-trial = নতুন ভার্সন পরীক্ষা করা হচ্ছে (প্রায় 1 মিনিট; চালু হতে না পারলে আগের ভার্সন স্বয়ংক্রিয়ভাবে ফিরে আসবে)
devices-trial = নতুন ভার্সন পরীক্ষা করা হচ্ছে (চালু হতে না পারলে আগের ভার্সন স্বয়ংক্রিয়ভাবে ফিরে আসবে)
devices-trial-for = নতুন ভার্সন পরীক্ষা করা হচ্ছে (প্রায় { $length }; চালু হতে না পারলে আগের ভার্সন স্বয়ংক্রিয়ভাবে ফিরে আসবে)
devices-minutes = { $count } মিনিট
devices-seconds = { $count } সেকেন্ড

## The cards

devices-hub-version-unknown = gasho-hub · ভার্সন অজানা
devices-version-unknown = ভার্সন অজানা
devices-not-connected-yet = এখনও সংযুক্ত হয়নি
devices-this-device = এই ডিভাইস
devices-last-seen = শেষ সংযোগ
devices-queued = সারিতে আছে

## What a card says when something is to be done about it

devices-lost-machine-note = 2 মিনিটের বেশি আগে রিস্টার্ট হয়েছে, কিন্তু এখনও সংযোগ করা যাচ্ছে না। ওয়ার্কিং সার্ভারের লগ দেখুন।
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = 2 মিনিটের বেশি আগে রিস্টার্ট হয়েছে, কিন্তু এখনও সংযোগ করা যাচ্ছে না। Gasho সার্ভারের মেশিনে লগ দেখুন।
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = এই ভার্সন Gasho থেকে আপডেট করা যায় না। একবার এই কমান্ড দিয়ে আপডেট করলে এরপর থেকে Gasho-তেই আপডেট করা যাবে।
devices-machine-install-to = এই ভার্সন Gasho থেকে { $version }-এ আপডেট করা যায় না। একবার এই কমান্ড দিয়ে আপডেট করলে এরপর থেকে Gasho-তেই আপডেট করা যাবে।
devices-hub-install = এই ভার্সন Gasho থেকে আপডেট করা যায় না। একবার এই কমান্ডটি চালালে এরপর থেকে Gasho-তেই আপডেট করা যাবে।
devices-cannot-update = এটি Gasho থেকে আপডেট করা যায় না।
devices-update-failed = { $version }-এ আপডেট করা যায়নি ({ $ago })। কিছুই বদলানো হয়নি।
devices-rolled-back = { $from } চালু হয়নি, তাই স্বয়ংক্রিয়ভাবে { $to }-এ ফেরানো হয়েছে ({ $ago })।
devices-db-failed = { $elapsed } ধরে ডেটাবেসে (hub.db) লেখা যাচ্ছে না (শেষ ব্যর্থ চেষ্টা: { $ago })। স্ক্রিন আপডেট হতে থাকবে ও কাজ করবে, কিন্তু এই সময়ের ইভেন্ট, বিজ্ঞপ্তি ও অ্যাকশনের রেকর্ড থাকবে না। Gasho সার্ভারের মেশিনে ডিস্কের খালি জায়গা এবং hub.db-তে লেখা যায় কি না দেখুন।
devices-codex-old = Gasho-র সঙ্গে পরীক্ষিত ভার্সন { $version }-এর চেয়ে পুরোনো
devices-agy-missing = agy খুঁজে পাওয়া যাচ্ছে না (এটি PATH-এ রাখুন, অথবা GASHO_AGY_BIN-এ এর পাথ দিন)
devices-agy-needs-hub = এটি ব্যবহার করতে Gasho সার্ভার { $version } বা তার পরের ভার্সনে আপডেট করুন

## The menu of a card

devices-menu-update = { $version }-এ আপডেট করুন
devices-menu-revert = { $version }-এ ফেরান
devices-unregister = নিবন্ধন বাতিল করুন

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = “{ $name }”-এর gasho-daemon { $version }-এ আপডেট করবেন?
devices-revert-machine-title = “{ $name }”-এর gasho-daemon { $version }-এ ফেরাবেন?
devices-update-hub-title = Gasho সার্ভার { $version }-এ আপডেট করবেন?
devices-revert-hub-title = Gasho সার্ভার { $version }-এ ফেরাবেন?
devices-update-all-title = { $count }টি আপডেট করবেন?
devices-update-all-title-to = { $count }টি { $version }-এ আপডেট করবেন?
devices-update-run = আপডেট করুন
devices-revert-run = ফেরান
devices-update-starting = শুরু হচ্ছে…
devices-changes-since = { $version }-এর পর থেকে কী বদলেছে GitHub-এ দেখুন
devices-changes-tip = GitHub-এ পরিবর্তন দেখুন
devices-machine-switches = ভার্সন বদলে { $version } করে (এটি আগে থেকেই ইনস্টল করা আছে) এবং gasho-daemon রিস্টার্ট করে।
devices-machine-installs = { $version } ইনস্টল করে এবং চালু হতে পারে কি না দেখে। তারপর ভার্সন বদলে gasho-daemon রিস্টার্ট করে। এতে সমস্যা হলে কিছুই বদলানো হয় না।
devices-machine-restart = সেশনগুলো চলতে থাকে। রিস্টার্টের সময় (প্রায় 10 সেকেন্ড) Gasho এই ওয়ার্কিং সার্ভার থেকে কোনো খবর পায় না।
devices-machine-goes-back = নতুন ভার্সন ঠিকমতো চালু না হলে ({ $length }-এর মধ্যে থেমে গেলে) আগের ভার্সন স্বয়ংক্রিয়ভাবে ফিরে আসে।
devices-inputs-wait = { $count }টি প্রম্পট পাঠানোর অপেক্ষায় আছে। পাঠানো শেষ হলে ভার্সন বদলানো হবে। 5 মিনিট পরেও কিছু বাকি থাকলে আপডেট বাতিল হবে।
devices-inputs-wait-one = { $count }টি প্রম্পট পাঠানোর অপেক্ষায় আছে। পাঠানো শেষ হলে ভার্সন বদলানো হবে। 5 মিনিট পরেও কিছু বাকি থাকলে এই ওয়ার্কিং সার্ভারের আপডেট বাতিল হবে।
devices-requests-wait = { $count }টি অনুমতির অনুরোধ অপেক্ষায় আছে। রিস্টার্টের পর Gasho থেকে উত্তর দেওয়া যাবে না, তাই টার্মিনালে বা অফিশিয়াল অ্যাপে উত্তর দিন।
devices-hub-switches = ভার্সন বদলে { $version } করে (এটি আগে থেকেই ইনস্টল করা আছে) এবং Gasho সার্ভার রিস্টার্ট করে।
devices-hub-installs = { $version } ইনস্টল করে এবং চালু হতে ও ডেটাবেস (একটি কপি) খুলতে পারে কি না দেখে। তারপর ভার্সন বদলে Gasho সার্ভার রিস্টার্ট করে। এতে সমস্যা হলে কিছুই বদলানো হয় না।
devices-hub-drains = রিস্টার্টের আগে চলমান কমান্ড (সেশনে পাঠানো, সেশন শুরু করা, প্লাগইন যোগ করা ইত্যাদি) শেষ হওয়ার অপেক্ষা করে। এই সময় নতুন কমান্ড নেয় না, আর 2 মিনিট পরেও শেষ না হলে আপডেট বাতিল করে।
devices-hub-restart = রিস্টার্টের সময় (কয়েক সেকেন্ড) Gasho-র সঙ্গে সংযোগ করা যায় না। ওয়ার্কিং সার্ভারে সেশনগুলো চলতে থাকে।
devices-hub-goes-back = নতুন ভার্সন ঠিকমতো চালু না হলে (1 মিনিটের মধ্যে থেমে গেলে) আগের ভার্সন স্বয়ংক্রিয়ভাবে ফিরে আসে।
devices-hub-reloads = খোলা পেজগুলো আবার সংযুক্ত হলে রিলোড হয়ে নতুন স্ক্রিন দেখায়। মেসেজ বক্সে না পাঠানো খসড়া থাকলে পেজটি রিলোডের আগে জিজ্ঞেস করে।
devices-update-all-note = উপর থেকে নিচে একে একে আপডেট হয়। সেশনগুলো বন্ধ হয় না। এই স্ক্রিন ছেড়ে গেলে বাকিগুলো আর আপডেট হয় না।

## Why an update did not go

devices-already-starting = আপডেট ইতিমধ্যেই শুরু হচ্ছে
devices-start-unconfirmed = আপডেট শুরু হয়েছে কি না নিশ্চিত করা যায়নি।
devices-start-failed = আপডেট শুরু করা যায়নি।
devices-start-failed-why = আপডেট শুরু করা যায়নি
devices-not-started = { $version }-এ আপডেট শুরু করা যায়নি। { $why }
devices-gave-up = { $version }-এ আপডেট 10 মিনিট পরেও শেষ হয়নি, তাই এর অপেক্ষা না করে বাকিগুলোর আপডেট চালিয়ে যাওয়া হয়েছে।

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = ডিভাইসের তালিকা ও সাইডবারে দেখানো নাম বদলায়। সব ডিভাইসে একই নাম দেখা যায়।
devices-rename-note = ডিভাইসের তালিকায় দেখানো নাম বদলায়। সব ডিভাইসে একই নাম দেখা যায়।
devices-unregistering = বাতিল করা হচ্ছে…
devices-unregister-this-title = এই ডিভাইসের নিবন্ধন বাতিল করবেন?
devices-unregister-this-note = এই ডিভাইসটিই (“{ $name }”) আপনি এখন ব্যবহার করছেন। নিবন্ধন বাতিল করলে নিবন্ধনের স্ক্রিনে ফিরে যাবেন, আর আবার নিবন্ধন না করা পর্যন্ত এখানে Gasho ব্যবহার করতে পারবেন না।
devices-unregister-title = { $device }-এর নিবন্ধন বাতিল করবেন?
devices-unregister-note = আবার নিবন্ধন না করা পর্যন্ত এটি ব্যবহার করা যাবে না।
devices-named = { $kind } “{ $name }”
devices-kind-machine = ওয়ার্কিং সার্ভার
devices-kind-browser = ব্রাউজার

## Registering a device (src/ui/devices/register.rs)

devices-register-title = ডিভাইস নিবন্ধন করুন
devices-tab-browser = ব্রাউজার
devices-tab-machine = ওয়ার্কিং সার্ভার
devices-code-new = কোড নিন
devices-code-issuing = কোড নেওয়া হচ্ছে…
devices-code-failed = কোড নেওয়া যায়নি।
devices-code-left = আর { $time } বাকি
devices-code-expired = মেয়াদ শেষ
devices-code-again = নতুন কোড নিন
devices-register-browser = নতুন ডিভাইসে Gasho খুলে এই কোডটি লিখুন।
devices-register-machine = যে মেশিন নিবন্ধন করতে চান, সেখানে এই কমান্ডটি চালান।
devices-register-copy = নিবন্ধন কোড কপি করুন

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count }টি কথোপকথনের Claude Code বন্ধ করা হয়েছে। ট্যাবের বাঁদিকের “আগের কথোপকথন” থেকে Gasho-তে আবার খুলতে পারবেন।
