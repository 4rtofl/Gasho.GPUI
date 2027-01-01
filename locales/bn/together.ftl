# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Gasho সার্ভার
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count }টি ওয়ার্কিং সার্ভার
together-names-senju = { $count }টি Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } পাওয়া যাচ্ছে
# { $names }: the list above, which ends in Latin letters…
together-summary-can = আপডেট করা যাবে: { $names }
# …or does not.
together-summary-can-close = আপডেট করা যাবে: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count }টি { $version }-এ আপডেট করবেন?
# Where they do not all go to one version.
together-ask-all = { $count }টি আপডেট করবেন?
together-ask-together = সবগুলো একসঙ্গে আপডেট হয়। শেষ না হওয়া পর্যন্ত (1–2 মিনিট) Gasho ব্যবহার করা যায় না। সেশনগুলো চলতে থাকে।
together-ask-back = যেটি ঠিকমতো চালু হয় না, সেটি স্বয়ংক্রিয়ভাবে আগের ভার্সনে ফেরানো হয়।
# Only when this app is one of them.
together-ask-app-last = সবশেষে এই অ্যাপটি আবার খোলা হয়। না-পাঠানো লেখা থাকলে তার আগে জিজ্ঞাসা করা হয়।
# The last line of the dialog of one card's update.
together-ask-lock = শেষ না হওয়া পর্যন্ত Gasho ব্যবহার করা যায় না।
together-ask-senju = “{ $name }”-এর gasho-senju { $version }-এ আপডেট করবেন?
together-ask-senju-does = { $version } ইনস্টল করে, তারপর ভার্সন বদলে gasho-senju রিস্টার্ট করে। এতে সমস্যা হলে কিছুই বদলানো হয় না।
together-ask-senju-meanwhile = রিস্টার্টের সময় (কয়েক সেকেন্ড) সেশনগুলো এই Senju নিয়ন্ত্রণ করতে পারে না।
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count }টি প্রম্পট পাঠানোর অপেক্ষায় আছে। পাঠানো শেষ হলে ভার্সন বদলানো হবে। 5 মিনিট পরেও কিছু বাকি থাকলে এই ওয়ার্কিং সার্ভারের আপডেট বাতিল হবে।
together-ask-requests = { $count }টি অনুমতির অনুরোধ অপেক্ষায় আছে। রিস্টার্টের পর Gasho থেকে উত্তর দেওয়া যাবে না, তাই টার্মিনালে বা অফিশিয়াল অ্যাপে উত্তর দিন।
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = GitHub-এ পরিবর্তন দেখুন
together-ask-run = আপডেট করুন

## The panel over the whole window while the updates run

together-lock-title = { $count }টি আপডেট হচ্ছে
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = { $name } আপডেট হচ্ছে
# …or does not.
together-lock-title-one-close = { $name } আপডেট হচ্ছে
together-lock-sub = শেষ না হওয়া পর্যন্ত Gasho ব্যবহার করা যায় না। সেশনগুলো চলতে থাকে।
together-lock-leaving = { $version } দিয়ে আবার খোলা হচ্ছে…
together-lock-failed = কয়েকটি { $version }-এ আপডেট করা যায়নি
together-lock-failed-sub = { $count }টি এখনও আগের ভার্সনে আছে
together-lock-ready = { $version } তৈরি
together-lock-ready-sub = অ্যাপটি আবার খুললে, যে লেখা এখনও পাঠাননি তা হারিয়ে যাবে।
together-lock-ready-sub-files = অ্যাপটি আবার খুললে, যে লেখা এখনও পাঠাননি ও ফাইলের যেসব পরিবর্তন সেভ করেননি, সেগুলো হারিয়ে যাবে।
together-lock-done = { $version }-এ আপডেট হয়েছে
together-lock-later = পরে
together-lock-reopen = আবার খুলুন
together-lock-close = বন্ধ করুন

## A line of the panel: the step one update is at

together-step-starting = আপডেট শুরু হচ্ছে
together-step-install = নতুন ভার্সন ইনস্টল হচ্ছে
together-step-check = চালু হতে পারে কি না দেখা হচ্ছে
together-step-check-hub = চালু হতে ও ডেটাবেস খুলতে পারে কি না দেখা হচ্ছে
together-step-wait = অপেক্ষায় থাকা প্রম্পট পাঠানো শেষ হওয়ার অপেক্ষা করা হচ্ছে
together-step-drain = চলমান কমান্ড শেষ হওয়ার অপেক্ষা করা হচ্ছে
together-step-restart = ভার্সন বদলে রিস্টার্ট হচ্ছে
together-step-restart-hub = ভার্সন বদলে রিস্টার্ট হচ্ছে
together-step-trial = নতুন ভার্সন পরীক্ষা করা হচ্ছে
# A step this version of the app does not know.
together-step-other = কাজ চলছে
together-step-download = { $version } ডাউনলোড হচ্ছে ({ $percent }%)
together-step-checking = { $version } যাচাই করা হচ্ছে…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = অন্য আপডেটগুলো শেষ হওয়ার অপেক্ষা করা হচ্ছে
together-step-ready = { $version } তৈরি
together-step-leaving = { $version } দিয়ে আবার খোলা হচ্ছে…
together-step-done = আপডেট হয়েছে

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = { $version }-এ আপডেট করা যায়নি ({ $error })। কিছুই বদলানো হয়নি।
together-failed-plain = { $version }-এ আপডেট করা যায়নি। কিছুই বদলানো হয়নি।
together-rolled-back = { $from } চালু হয়নি, তাই স্বয়ংক্রিয়ভাবে { $to }-এ ফেরানো হয়েছে।
together-timed-out = { $version }-এ আপডেট 10 মিনিট পরেও শেষ হয়নি, তাই আর অপেক্ষা করা হয়নি।
# { $error }: why, a sentence of its own, or nothing.
together-not-started = { $version }-এ আপডেট শুরু করা যায়নি। { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = এখন { $version } পাওয়া যাচ্ছে। আবার আপডেট করুন।
together-not-answered = কোনো সাড়া পাওয়া যায়নি।
together-gone = নিবন্ধন বাতিল হওয়ায় আপডেট করা যায়নি।

## A Senju's card

# In its 「…」.
together-senju-update = { $version }-এ আপডেট করুন
together-senju-cannot = এটি Gasho থেকে আপডেট করা যায় না।
