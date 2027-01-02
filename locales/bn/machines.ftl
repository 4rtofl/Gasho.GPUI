# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App আপডেট করা যায়
machines-can-update-both = Gasho App ও { $count }টি মেশিন আপডেট করা যায়
machines-can-update = { $count }টি মেশিন আপডেট করা যায়
machines-update-all = সব আপডেট করুন
machines-checking = সর্বশেষ ভার্সন খোঁজা হচ্ছে
machines-all-latest = সবকিছু আপ-টু-ডেট আছে
machines-updating = আপডেট হচ্ছে
machines-restarting = রিস্টার্ট হচ্ছে
machines-coming = Daemon ইনস্টল হচ্ছে

## The page of a machine

machines-not-reached = বিদ্যুৎ ও নেটওয়ার্ক ঠিক থাকলে Daemon রিস্টার্ট করুন।
machines-restart = Daemon রিস্টার্ট করুন
machines-software = সফটওয়্যার
machines-screen = স্ক্রিন নিয়ন্ত্রণ
machines-connection = সংযোগ ও ভার্সন
machines-edit = সম্পাদনা করুন
machines-unregister-title = “{ $name }”-এর নিবন্ধন বাতিল করবেন?

## The devices that are no machine

machines-devices = অন্যান্য ডিভাইস
machines-device-add = ডিভাইস যোগ করুন
machines-devices-none = কোনো নিবন্ধিত ডিভাইস নেই।
machines-device-add-title = ডিভাইস যোগ করুন
machines-device-add-note = নতুন ডিভাইসে Gasho খুলে রিলে সার্ভারের ঠিকানা ও এই কোডটি লিখুন।
machines-device-address = ঠিকানা
machines-device-code = নিবন্ধন কোড

## Updating (src/ui/trial/update_together.rs)

machines-update-to = { $version }-এ আপডেট করবেন?
machines-update-one = { $name } { $version }-এ আপডেট করবেন?
machines-update-one-close = { $name } { $version }-এ আপডেট করবেন?
machines-update-lock = শেষ না হওয়া পর্যন্ত (1–2 মিনিট) Gasho ব্যবহার করা যায় না।
machines-update-goes-on = সেশনগুলো চলতে থাকে।
machines-update-app-last = সবশেষে Gasho App আবার খোলা হয়।

## The category of the settings (src/ui/settings/nav.rs)

machines-words = মেশিন আপডেট Gasho App Daemon Senju এজেন্ট লগ ইন নিবন্ধন কোড
machines-shown-once-connected = রিলে সার্ভারের সঙ্গে সংযুক্ত হলে দেখা যাবে।
machines-none = এখনও কোনো মেশিন নেই
machines-count = { $count }টি মেশিন
machines-lost-relay = রিলে সার্ভারের সঙ্গে সংযোগ করা যাচ্ছে না
machines-offline = রিলে সার্ভারের সঙ্গে সংযোগ নেই
machines-db-failing = রিলে সার্ভার তার ডেটাবেসে লিখতে পারছে না
machines-does-not-check = এই রিলে সার্ভার সর্বশেষ ভার্সন খোঁজে না
machines-lost-note = 2 মিনিটের বেশি আগে রিস্টার্ট হয়েছে, কিন্তু এখনও সংযোগ করা যাচ্ছে না। মেশিনের লগ দেখুন।
machines-lost-relay-note = 2 মিনিটের বেশি আগে রিস্টার্ট হয়েছে, কিন্তু এখনও সংযোগ করা যাচ্ছে না। রিলে সার্ভারের মেশিনে লগ দেখুন।
machines-db-failed = { $elapsed } ধরে ডেটাবেসে (hub.db) লেখা যাচ্ছে না (শেষ ব্যর্থ চেষ্টা: { $ago })। স্ক্রিন আপডেট হতে থাকবে ও কাজ করবে, কিন্তু এই সময়ের ইভেন্ট, বিজ্ঞপ্তি ও অ্যাকশনের রেকর্ড থাকবে না। রিলে সার্ভারের মেশিনে ডিস্কের খালি জায়গা এবং hub.db-তে লেখা যায় কি না দেখুন।
machines-agy-needs-relay = এটি ব্যবহার করতে রিলে সার্ভার { $version } বা তার পরের ভার্সনে আপডেট করুন
machines-update-relay-title = রিলে সার্ভার { $version }-এ আপডেট করবেন?
machines-revert-relay-title = রিলে সার্ভার { $version }-এ ফেরাবেন?
machines-restart-note = সেশনগুলো চলতে থাকে। রিস্টার্টের সময় (প্রায় 10 সেকেন্ড) Gasho এই মেশিন থেকে কোনো খবর পায় না।

machines-gassho-on = Gassho মোড চালু
machines-gassho-turn-off = বন্ধ করুন
machines-gassho-switched-on = Gassho মোড চালু হয়েছে। জবাবে ইমোজি হিসেবে শুধু 🙏 থাকবে।
machines-gassho-switched-off = Gassho মোড বন্ধ হয়েছে।
machines-gassho-not-saved = Gassho মোডের সেটিংস সেভ করা যায়নি। { $error }
