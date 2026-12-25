# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = প্লাগইন
plugins-search = নাম বা কাজ দিয়ে খুঁজুন
plugins-tab-installed = ইনস্টল করা
plugins-tab-find = খুঁজে দেখুন
plugins-tab-updates = আপডেট
plugins-none-match = কোনো প্লাগইন মেলেনি।
plugins-none-to-update = আপডেট করার মতো কোনো প্লাগইন নেই।
plugins-none-installed = এখনও কোনো প্লাগইন ইনস্টল করা হয়নি।
plugins-no-catalog = GashoPlugins-এর ক্যাটালগ নেই।
plugins-catalog-loading = ক্যাটালগ লোড হচ্ছে…
plugins-catalog-empty = GashoPlugins-এ কোনো প্লাগইন নেই।
plugins-catalog-not-loaded = ক্যাটালগ এখনও লোড হয়নি।
plugins-on-server = Gasho সার্ভারে ইনস্টল করা প্লাগইন।
plugins-catalog-failed = ক্যাটালগ লোড করা যায়নি: { $why }

## Updating them all

plugins-update-all = সব আপডেট করুন ({ $count })
plugins-updating-all = আপডেট হচ্ছে ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count }টি প্লাগইন আপডেট করবেন?
plugins-update-all-how = GashoPlugins থেকে নতুন ভার্সন ডাউনলোড করে একটি একটি করে বদলানো হয়। বদলানোর সঙ্গে সঙ্গেই খোলা স্ক্রিনে ও gasho-daemon-এ নতুন ভার্সন চলতে শুরু করে।
plugins-update-all-failed-one = কোনো প্লাগইন আপডেট করা না গেলে সেটি যেমন আছে তেমনই থাকে, আর বাকিগুলোর আপডেট চলতে থাকে।
plugins-update-all-leaving = এই স্ক্রিন ছেড়ে গেলে, যে প্লাগইন তখন আপডেট হচ্ছে সেটি শেষ হয়, কিন্তু তার পরেরগুলো আর আপডেট হয় না।
plugins-confirm-update = আপডেট করুন

## A card and its button

plugins-actions = { $count }টি অ্যাকশন
plugins-asks = Gasho-কে যা করতে বলে
plugins-runs = যেসব কমান্ড চালায়
plugins-install = ইনস্টল করুন
plugins-installing = ইনস্টল হচ্ছে…
plugins-installed = ইনস্টল হয়েছে
plugins-is-installed = ইনস্টল করা
plugins-update = আপডেট করুন
plugins-updating = আপডেট হচ্ছে…
plugins-updated = আপডেট হয়েছে

## What a plugin may do, one to a line

plugins-may-input = সেশনে মেসেজ পাঠানো
plugins-may-launch = সেশন শুরু করা
plugins-may-remove-session = সেশন মোছা
plugins-may-remove-worktree = worktree মোছা
plugins-may-notification = সেশনের বিজ্ঞপ্তি পাওয়া
plugins-may-terminal = টার্মিনাল খোলা
plugins-may-process = কমান্ড চালানো
plugins-may-github-read = GitHub থেকে পড়া
plugins-may-github-write = GitHub-এ লেখা
plugins-may-files-read = রিপোজিটরির ফাইল পড়া
plugins-may-session-read = সেশনের কথোপকথন পড়া
plugins-may-session-ask = সেশনের কপিতে প্রশ্ন করা
plugins-permissions = অনুমতি: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = এটি কোনো ওয়ার্কিং সার্ভারে চলছে না।
plugins-old-daemon = একটি ওয়ার্কিং সার্ভারের gasho-daemon পুরোনো।
plugins-not-in-catalog = এটি GashoPlugins-এর ক্যাটালগে নেই।
plugins-absorbed = এটি এখন Gasho-রই অংশ। প্লাগইনটি সরান।
plugins-two-themes = দুই বা তার বেশি থিম সক্রিয় আছে, আর এখন ব্যবহার হচ্ছে { $theme }। যেগুলো ব্যবহার করেন না সেগুলো নিষ্ক্রিয় করুন।
plugins-version-needs-api = { $version }-এর জন্য API { $api } দরকার।
plugins-needs-api = এই Gasho-তে চলে না (প্লাগইন API { $api } দরকার)।
plugins-disabled = এটি নিষ্ক্রিয় আছে।
plugins-in-development = ডেভেলপমেন্ট চলছে (ফোল্ডার থেকে লিংক করা)
plugins-web-part = স্ক্রিনে এটি যা যোগ করে, তা Gasho-র ডেস্কটপ অ্যাপে চলে না (এর জন্য ব্রাউজারে Gasho ব্যবহার করুন)।

## Its detail

plugins-asks-nothing = সেশন বা worktree-তে কিছু করে না
plugins-where = কোথায় চলে
plugins-where-everywhere = অ্যাপে ও সব ওয়ার্কিং সার্ভারে
plugins-where-app = শুধু অ্যাপে
plugins-where-hub = অ্যাপে ও Gasho সার্ভারে
plugins-where-hub-and-everywhere = অ্যাপে, Gasho সার্ভারে ও সব ওয়ার্কিং সার্ভারে
plugins-where-unknown = অ্যাপের বাইরেও চলতে পারে
plugins-open-settings = এই প্লাগইনের সেটিংস খুলুন
plugins-enabled-at-once = ইনস্টল হওয়ার সঙ্গে সঙ্গেই এটি সক্রিয় হয়।
plugins-detail-installing = ইনস্টল হচ্ছে…
plugins-detail-updating = আপডেট হচ্ছে…
plugins-detail-changing = বদলানো হচ্ছে…
plugins-update-to = v{ $version }-এ আপডেট করুন
plugins-enable = সক্রিয় করুন
plugins-disable = নিষ্ক্রিয় করুন
plugins-remove = সরান
plugins-remove-link = সরান (লিংক মুছুন)
plugins-disabled-everywhere = এটি নিষ্ক্রিয় আছে, তাই কোনো ওয়ার্কিং সার্ভারে চলছে না।
plugins-no-working-servers = এখনও কোনো ওয়ার্কিং সার্ভার নিবন্ধিত নেই।

## How its part on a working server stands

plugins-state-running = চলছে
plugins-state-stopped = চালু হচ্ছে
plugins-state-off = বন্ধ
plugins-state-old = gasho-daemon পুরোনো
plugins-state-failed = ব্যর্থ

## Before it is installed

plugins-install-ask = { $name } ইনস্টল করবেন?
plugins-version-description = { $version } · { $description }
plugins-install-note = ইনস্টল হওয়ার সঙ্গে সঙ্গেই এটি সক্রিয় হয়। প্লাগইন Gasho-র নিজের স্ক্রিনের মতো একই অনুমতি নিয়ে চলে।
plugins-install-servers = যে অংশ ওয়ার্কিং সার্ভারে চলে, তা সব ওয়ার্কিং সার্ভারে চলে, পরে নিবন্ধন করা সার্ভারেও।

## Removing it, with 元に戻す

plugins-removed = { $name } সরানো হয়েছে
plugins-restored = { $name } ফিরিয়ে আনা হয়েছে

## Its settings

plugins-setting-shared = সব ডিভাইসে একই
plugins-not-a-number = একটি সংখ্যা লিখুন।

## Errors

plugins-not-installed-now = ইনস্টল করা যায়নি।
plugins-not-updated = আপডেট করা যায়নি।
plugins-not-updated-to = { $version }-এ আপডেট করা যায়নি।
plugins-not-removed = সরানো যায়নি।
plugins-failed-why = { $failed } { $why }
plugins-is-missing = প্লাগইনটি ইনস্টল করা নেই।
plugins-is-disabled = প্লাগইনটি নিষ্ক্রিয় আছে।
plugins-api-unsupported = প্লাগইন API-র এই ভার্সন সমর্থিত নয়।

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = এই প্লাগইনে অ্যাপে চলার মতো কোনো কম্পোনেন্ট (app) নেই।
plugins-part-newer-api = এই Gasho প্লাগইন API { $api } পর্যন্ত app অংশ চালাতে পারে (এই প্লাগইনের জন্য { $wanted } দরকার)।
plugins-part-disabled = { $name } নিষ্ক্রিয় আছে।
plugins-part-unavailable = এই মেশিনে app অংশ চালানো যায় না।
plugins-part-not-here = এই স্ক্রিনে প্লাগইনের app অংশ চালানো যায় না।
plugins-part-no-wasmtime = wasmtime প্রস্তুত করা যায়নি: { $error }
plugins-part-no-thread = প্লাগইনের থ্রেড শুরু করা যাচ্ছে না: { $error }
plugins-part-no-runtime = প্লাগইন চালানোর ব্যবস্থা করা যাচ্ছে না: { $error }
plugins-part-stopped = প্লাগইনটি থেমে গেছে।
plugins-part-panicked = প্লাগইনটি চালাতে গিয়ে Gasho-তে সমস্যা হয়েছে, তাই প্লাগইনটি থামানো হয়েছে।
plugins-part-failed = কোনো একটি সমস্যা হয়েছে। বিস্তারিত জানতে Gasho-র লগ দেখুন।
plugins-component-not-started = কম্পোনেন্টটি শুরু করা যায়নি: { $error }
plugins-component-wrong-shape = কম্পোনেন্টটির গঠন ঠিক নয়: { $error }
plugins-component-too-large = কম্পোনেন্টটি খুব বড় ({ $size } বাইট)।
plugins-component-unread = কম্পোনেন্টটি পড়া যায়নি: { $error }
plugins-call-no-answer = Gasho সার্ভার থেকে সাড়া পাওয়া যায়নি।
plugins-call-not-sent = Gasho সার্ভারে পাঠানো যায়নি।
plugins-call-bad-json = মানটি JSON নয়।
plugins-log-call = { $name }: { $method }
plugins-view-missing = এই ভিউটি আর নেই। আবার খুলুন।
plugins-view-unknown-part = Gasho-র এই ভার্সন এই অংশটি দেখাতে পারে না
plugins-view-bad-tree = ভিউটির ট্রির গঠন ঠিক নয়।
plugins-view-no-part = প্লাগইনের যে অংশ এই স্ক্রিন দেখায়, সেটি এখন চলছে না।
plugins-view-server-missing = এই স্ক্রিনের ওয়ার্কিং সার্ভার পাওয়া যাচ্ছে না।
plugins-view-server-offline = { $server }-এর সঙ্গে সংযোগ নেই, তাই এই স্ক্রিন দেখানো যাচ্ছে না।
plugins-view-unusable = { $server }-এ { $plugin } ব্যবহার করা যাচ্ছে না ({ $why }), তাই এই স্ক্রিন দেখানো যাচ্ছে না।
plugins-view-why-old = সেখানে যে ভার্সন চলছে, তা এই স্ক্রিন দেখাতে পারে না
plugins-view-why-not-there = সেখানে ইনস্টল করা নেই
plugins-view-too-many = প্লাগইনের অনেক বেশি স্ক্রিন খোলা আছে। অন্যগুলো বন্ধ করুন।
plugins-view-timed-out = খুব বেশি সময় লাগছিল, তাই থামানো হয়েছে।
plugins-view-session = সেশন { $id }
