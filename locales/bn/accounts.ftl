# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = অ্যাকাউন্ট
accounts-note = প্রতিটি ওয়ার্কিং সার্ভারের অ্যাকাউন্ট: Claude Code, Codex, Antigravity ও API সংযোগ।
accounts-note-two-agents = প্রতিটি ওয়ার্কিং সার্ভারের Claude Code ও Codex অ্যাকাউন্ট।
accounts-no-machines = এখনও কোনো ওয়ার্কিং সার্ভার নেই।
accounts-awaiting-machines = ওয়ার্কিং সার্ভারের তালিকার জন্য অপেক্ষা করা হচ্ছে…
accounts-no-agents = Claude Code বা Codex খুঁজে পাওয়া যায়নি।
accounts-agents-untold = এই gasho-daemon এজেন্টগুলোর অবস্থা জানায় না।
accounts-daemon-too-old = এই gasho-daemon-এ এই স্ক্রিন থেকে লগ ইন করা বা অ্যাকাউন্ট বদলানো যায় না। এগুলো ব্যবহার করতে gasho-daemon আপডেট করুন।
accounts-log-in-by-command = লগ ইন করতে ওয়ার্কিং সার্ভারে এই কমান্ডটি চালান।
accounts-none = কোনো অ্যাকাউন্ট নেই।
accounts-none-add = কোনো অ্যাকাউন্ট নেই। + দিয়ে যোগ করুন।

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API সংযোগ
accounts-how-claude = ব্রাউজারে লগ ইন করে একটি কোড পেস্ট করুন
accounts-how-codex = ব্রাউজারে একটি ডিভাইস কোড লিখুন
accounts-how-antigravity = Google দিয়ে লগ ইন করে একটি কোড পেস্ট করুন
accounts-how-api = URL, মডেল ও API কী নিবন্ধন করুন

## An account

accounts-home = এই মেশিনে আগে থেকে থাকা লগইন
accounts-no-address = অজানা ঠিকানার অ্যাকাউন্ট
accounts-this-one = এই অ্যাকাউন্ট
accounts-state-ready = ব্যবহারের জন্য তৈরি
accounts-state-logged-out = লগ ইন করা নেই
accounts-state-unchecked = অবস্থা যাচাই করা যায়নি
accounts-state-unknown = অবস্থা অজানা
accounts-no-limits = Claude.ai প্ল্যান নয়, তাই ব্যবহারের সীমা নেই
accounts-reading-usage = ব্যবহারের তথ্য লোড হচ্ছে…

## The buttons of the list

accounts-add = অ্যাকাউন্ট যোগ করুন
accounts-log-in = লগ ইন করুন
accounts-log-out = লগ আউট করুন
accounts-make-default = ডিফল্ট করুন

## What is asked before it is done

accounts-ask-switch = এখন Codex-এর { $count }টি টার্ন চলছে। অ্যাকাউন্ট বদলালে Codex রিস্টার্ট হবে, আর চলমান টার্ন থেমে যাবে। তবু বদলাবেন?
accounts-ask-log-out = { $name } থেকে লগ আউট করবেন?
accounts-ask-log-out-default = { $name } থেকে লগ আউট করবেন? এটি ডিফল্ট অ্যাকাউন্ট, তাই ডিফল্ট আবার এই মেশিনে আগে থেকে থাকা লগইনে ফিরে যাবে।
accounts-ask-log-out-of = { $name } ({ $provider }) থেকে লগ আউট করবেন?
accounts-ask-log-out-in-use = নিচের সেশনগুলো { $name } ব্যবহার করছে। লগ আউট করলে এগুলো আর এই অ্যাকাউন্টে চলতে পারবে না। তবু লগ আউট করবেন?
accounts-ask-remove-api = API সংযোগ “{ $name }” সরাবেন? এর কী-ও এই মেশিন থেকে মুছে যাবে।
accounts-ask-remove-api-in-use = নিচের সেশনগুলো API সংযোগ “{ $name }” ব্যবহার করছে। এটি সরালে সেশনগুলো আর এই সংযোগে চলতে পারবে না। তবু সরাবেন?
accounts-switch-now = থামিয়ে বদলান
accounts-log-out-now = লগ আউট করুন
accounts-remove-now = সরান

## What was done, under the accounts

accounts-logged-in = লগ ইন করা হয়েছে।
accounts-logged-out = { $name } থেকে লগ আউট করা হয়েছে।
accounts-removed = { $name } সরানো হয়েছে।
accounts-added = { $name } যোগ করা হয়েছে।
accounts-cvp-on = { $name }: CVP চালু করা হয়েছে। এই অ্যাকাউন্টের Opus, Sonnet ও Mythos সেশনে মডেলের নামের পাশে “CVP” দেখা যায়।
accounts-cvp-off = { $name }: CVP বন্ধ করা হয়েছে।
accounts-switched = অ্যাকাউন্ট বদলে { $name } করা হয়েছে। নতুন সেশনে এটিই ব্যবহার হবে।
accounts-switched-stopped = অ্যাকাউন্ট বদলে { $name } করা হয়েছে। Codex-এর { $count }টি টার্ন থেমে গেছে।
accounts-default-set = { $provider }-এর ডিফল্ট এখন { $name }। নতুন সেশনে এটিই ব্যবহার হবে।
accounts-default-set-stopped = { $provider }-এর ডিফল্ট এখন { $name }। Codex-এর { $count }টি টার্ন থেমে গেছে।
accounts-failed = কাজটি করা যায়নি।

## A login under way

accounts-open-login-page = লগইন পেজ খুলুন
accounts-copy-url = URL কপি করুন
accounts-login-page = 1. লগইন পেজ খুলে লগ ইন করুন।
accounts-login-enter-code = 2. পেজে এই কোডটি লিখুন।
accounts-login-paste-code = 2. লগ ইন করার পর পেজে যে কোড দেখা যাবে, সেটি পেস্ট করুন।
accounts-code = কোড
accounts-send-code = পাঠান
accounts-login-waiting = লগইন শেষ হওয়ার অপেক্ষা করা হচ্ছে…
accounts-cancel-login = বাতিল করুন

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = { $provider } অ্যাকাউন্ট যোগ করুন
accounts-add-api-title = API সংযোগ নিবন্ধন করুন
accounts-add-saved-on = এটি { $machine }-এ সেভ হবে
accounts-add-done = { $detail } যোগ করা হয়েছে
accounts-step-page = লগইন পেজ খুলে লগ ইন করুন
accounts-step-google = আপনার Google অ্যাকাউন্ট দিয়ে লগ ইন করুন
accounts-step-enter-code = পেজে এই কোডটি লিখুন
accounts-step-paste-code = লগ ইন করার পর পেজে যে কোড দেখা যাবে, সেটি পেস্ট করুন
accounts-step-paste-code-google = পেজে দেখানো অনুমোদন কোডটি পেস্ট করুন
accounts-step-wait = লগইন শেষ হওয়া পর্যন্ত অপেক্ষা করুন
accounts-login-starting = লগইন শুরু হচ্ছে…
accounts-login-again = আবার শুরু করুন
accounts-login-not-started = লগইন শুরু করা যায়নি।
accounts-code-refused = কোডটি কাজ করেনি।

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = Anthropic-এর সঙ্গে সামঞ্জস্যপূর্ণ API-র URL
accounts-api-model = মডেলের নাম
accounts-api-context = কনটেক্সট (ঐচ্ছিক)
accounts-api-key = API কী
accounts-api-key-note = শুধু এই ওয়ার্কিং সার্ভারে সেভ হয়। Gasho সার্ভার এটি রাখে না।
accounts-api-key-show = কী দেখান
accounts-api-key-hide = কী লুকান
accounts-api-name-wrong = নামটি 1–{ $max } অক্ষরের হতে হবে, আর এতে কন্ট্রোল ক্যারেক্টার থাকা যাবে না।
accounts-api-model-wrong = মডেলের নামটি 1–{ $max } অক্ষরের হতে হবে, আর এতে কন্ট্রোল ক্যারেক্টার থাকা যাবে না।
accounts-api-context-wrong = কনটেক্সট 1–{ $max } টোকেনের মধ্যে হতে হবে।
accounts-api-key-wrong = API কী এক লাইনে 1–{ $max } বাইটের হতে হবে, আর এতে স্পেস বা কন্ট্রোল ক্যারেক্টার থাকা যাবে না।
accounts-api-url-wrong = URL-টি সঠিক নয়।
accounts-api-url-scheme = URL-এর শুরুতে https:// বা http:// থাকতে হবে।
accounts-api-url-login = URL-এ ব্যবহারকারীর নাম বা পাসওয়ার্ড থাকা যাবে না।
accounts-api-url-far = http URL শুধু এই মেশিন, প্রাইভেট ঠিকানা বা Tailscale ঠিকানার জন্য কাজ করে। অন্য সব ক্ষেত্রে https ব্যবহার করুন।

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = অ্যাকাউন্ট বদলান
accounts-switch-about = এই সেশনটি পজ করে আপনার বেছে নেওয়া অ্যাকাউন্টে একই কথোপকথন আবার চালু করে। প্রম্পট ক্যাশ আর থাকে না, তাই পরের জবাবে বেশি সময় লাগে এবং ব্যবহারের সীমাও বেশি খরচ হয়।
accounts-switch-about-paused = এই সেশনটি পজ করা আছে। পরের বার আবার চালু হলে এটি আপনার বেছে নেওয়া অ্যাকাউন্টে চলবে।
accounts-switch-current = এখনকার অ্যাকাউন্ট: { $name }
accounts-switch-run = বদলান
accounts-switch-running = বদলানো হচ্ছে…
accounts-switch-failed = অ্যাকাউন্ট বদলানো যায়নি।
accounts-switch-not-claude = শুধু Claude Code সেশনের অ্যাকাউন্ট বদলানো যায়।
accounts-switch-api-stays = API সংযোগে চলা কথোপকথন অন্য অ্যাকাউন্টে নেওয়া যায় না (যাতে কথোপকথনের বিষয়বস্তু অন্য কোনো পরিষেবায় না যায়)।
accounts-switch-in-turn = টার্ন চলার সময় অ্যাকাউন্ট বদলানো যায় না। সেশনটি ইনপুটের জন্য তৈরি হলে বদলান।
accounts-switch-input-waits = একটি প্রম্পট পাঠানোর অপেক্ষায় আছে। সেটি পাঠানো হয়ে গেলে এবং সেশনটি ইনপুটের জন্য তৈরি হলে অ্যাকাউন্ট বদলান।
accounts-switch-background = ব্যাকগ্রাউন্ডে কাজ চলছে। সেটি শেষ হলে বা আপনি থামালে অ্যাকাউন্ট বদলান।
accounts-switch-no-target = বদলানোর মতো আর কোনো অ্যাকাউন্ট নেই। “অ্যাকাউন্ট” স্ক্রিনে লগ ইন করুন।
