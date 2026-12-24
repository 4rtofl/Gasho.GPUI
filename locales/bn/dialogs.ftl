# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = এটি ব্যবহার করতে { $name }-এর gasho-daemon 0.9.0 বা তার পরের ভার্সনে আপডেট করুন।
dialogs-working-server = ওয়ার্কিং সার্ভার
dialogs-sessions = { $count }টি সেশন
dialogs-rename-run = নাম বদলান
dialogs-renaming = নাম বদলানো হচ্ছে…
dialogs-not-renamed = নাম বদলানো যায়নি
dialogs-not-deleted = মোছা যায়নি
dialogs-not-removed = “{ $name }”: { $error }
dialogs-session-gone = সেশনটি খুঁজে পাওয়া যায়নি

## Registering repositories

dialogs-repos-title = রিপোজিটরি যোগ করুন বা সরান
dialogs-repos-note = যোগ করা রিপোজিটরির worktree সাইডবারে দেখা যায়, Gasho-তে কোনো কথোপকথন না থাকলেও। প্রতিটি ওয়ার্কিং সার্ভারের রিপোজিটরি আলাদা।
dialogs-repos-no-server = কোনো ওয়ার্কিং সার্ভার নেই।
dialogs-repos-old = এই ওয়ার্কিং সার্ভারের gasho-daemon পুরোনো, তাই রিপোজিটরি যোগ করা যায় না। gasho-daemon আপডেট করুন।
dialogs-repos-offline = সংযুক্ত হলে আপনার যোগ করা রিপোজিটরি এখানে দেখা যাবে।
dialogs-repos-none = কোনো রিপোজিটরি যোগ করা হয়নি।
dialogs-repos-worktrees = { $count }টি worktree
dialogs-repos-unregister = সরান
dialogs-repos-unregistering = সরানো হচ্ছে…
dialogs-repos-not-unregistered = সরানো যায়নি।
dialogs-repos-offered = যেসব রিপোজিটরি যোগ করা যায়
dialogs-repos-search = রিপোজিটরির নাম বা পাথ দিয়ে ফিল্টার করুন
dialogs-repos-no-match = কোনো রিপোজিটরি মেলেনি।
dialogs-repos-offers-old = এই ওয়ার্কিং সার্ভারের gasho-daemon পুরোনো, তাই রিপোজিটরির পরামর্শ দেখানো যায় না। পরামর্শ দেখতে gasho-daemon আপডেট করুন।
dialogs-repos-none-trusted = Claude Code-এর বিশ্বস্ত ফোল্ডারগুলোতে কোনো Git রিপোজিটরি নেই।
dialogs-repos-all-registered = Claude Code-এর বিশ্বস্ত ফোল্ডারগুলোর সব রিপোজিটরি যোগ করা হয়েছে।
dialogs-repos-other-folder = তালিকায় নেই এমন ফোল্ডার যোগ করুন (worktree-র ফোল্ডার বা একাধিক worktree রাখা ফোল্ডার দিলে সেগুলোর রিপোজিটরি যোগ হয়)
dialogs-repos-register = যোগ করুন
dialogs-repos-not-absolute = ফোল্ডারের অ্যাবসোলিউট পাথ লিখুন।
dialogs-repos-registered = যোগ করা হয়েছে: { $path }
dialogs-repos-not-registered = যোগ করা যায়নি।

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = এই রিপোজিটরি সরাবেন?
dialogs-repo-unregister-does = { $server }-এ যোগ করা রিপোজিটরির তালিকা থেকে { $name } সরায়। এর ফোল্ডার ও ফাইল মোছা হয় না।
dialogs-repo-unregister-staying = সেশন আছে এমন { $count }টি worktree ({ $sessions }) এর পরেও তালিকায় থাকবে।
dialogs-repo-unregister-leaving = সেশন নেই এমন { $count }টি worktree তালিকা থেকে চলে যাবে।
dialogs-repo-unregister-run = সরান
dialogs-repo-unregister-running = সরানো হচ্ছে…
dialogs-repo-unregister-failed = রিপোজিটরিটি সরানো যায়নি।

## Naming a worktree, and several at once

dialogs-worktree-name-note = সব ডিভাইসে সাইডবারে ব্রাঞ্চের বদলে এই নাম দেখা যায়। ব্রাঞ্চের নামে ফিরতে এই নাম মুছে দিন।
dialogs-worktree-name-clear = নাম মুছুন
dialogs-worktree-names-title = { $count }টি worktree-র নাম বদলান
dialogs-worktree-names-note = এখনকার নামে (নাম না থাকলে ব্রাঞ্চের নামে) যেখানে যেখানে খোঁজা লেখাটি আছে, সব জায়গায় তা বদলে দেয়।
dialogs-worktree-names-search = যা খুঁজবেন
dialogs-worktree-names-replace = যা বসাবেন
dialogs-worktree-names-cleared = { $branch } (নাম মোছা)
dialogs-worktree-names-unchanged = বদলাবে না
dialogs-worktree-names-run = { $count }টির নাম বদলান

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = এই worktree মুছবেন?
dialogs-worktree-remove-does = ডিস্ক থেকে ফাইলগুলো মুছে দেয় (git worktree remove)।
dialogs-worktree-remove-ends = ভেতরের { $count }টি সেশন শেষ করে ডিস্ক থেকে ফাইলগুলো মুছে দেয় (git worktree remove)।
dialogs-worktree-remove-ends-claude = ভেতরের { $count }টি সেশনের Claude Code বন্ধ করে ডিস্ক থেকে ফাইলগুলো মুছে দেয় (git worktree remove)।
dialogs-worktree-remove-stops = { " " }কাজ চলছে এমন সেশন মাঝপথে থেমে যাবে।
dialogs-worktree-remove-kept = কথোপকথনগুলো { $server }-এ থেকে যাবে।
dialogs-worktree-remove-branch = লোকাল ব্রাঞ্চ { $branch }-ও মুছুন
dialogs-worktree-remove-forced = পরিবর্তন বাতিল করে মুছুন
dialogs-worktree-no-branch = (নেই)
dialogs-changes-uncommitted = { $count }টি কমিট না করা পরিবর্তন
dialogs-changes-unpushed = { $count }টি পুশ না করা কমিট
dialogs-worktree-kept = এটি মোছা হয়নি, কারণ এতে { $changes } আছে। মুছলে এগুলো হারিয়ে যাবে।
dialogs-worktree-removing = এটি মোছা হচ্ছে।
dialogs-worktree-server-gone = এর ওয়ার্কিং সার্ভার আর তালিকায় নেই।
dialogs-bulk-remove-title = { $count }টি worktree মুছবেন?
dialogs-bulk-remove-kept = কথোপকথনগুলো নিজ নিজ ওয়ার্কিং সার্ভারে থেকে যাবে।
dialogs-bulk-remove-left-out = যেসব worktree মোছা হবে না
dialogs-bulk-remove-branches = এগুলোর লোকাল ব্রাঞ্চও মুছুন
dialogs-bulk-remove-has = এতে { $changes } আছে
dialogs-bulk-remove-with-changes = { $count }টি worktree মোছা হয়নি, কারণ এতে কমিট না করা পরিবর্তন বা পুশ না করা কমিট আছে। মুছলে এগুলো হারিয়ে যাবে।
dialogs-bulk-remove-done = মোছা হয়েছে
dialogs-bulk-remove-run = { $count }টি worktree মুছুন
dialogs-bulk-remove-running = মোছা হচ্ছে… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = এই worktree-র কথোপকথন Gasho-তে আনবেন?
dialogs-end-outside-note = Gasho-র বাইরে (Orca বা টার্মিনালে) খোলা এই কথোপকথনগুলোর Claude Code বন্ধ করে।
dialogs-end-outside-working = Gasho-র বাইরে (Orca বা টার্মিনালে) খোলা এই কথোপকথনগুলোর Claude Code বন্ধ করে। কাজ চলছে এমন কথোপকথন মাঝপথে থেমে যাবে।
dialogs-end-outside-kept = কথোপকথনগুলো { $server }-এ থেকে যাবে। যেগুলো চালিয়ে যেতে চান, ট্যাবের বাঁদিকের “আগের কথোপকথন” থেকে Gasho-তে আবার খুলতে পারবেন।
dialogs-end-outside-run = Claude Code বন্ধ করুন
dialogs-end-outside-running = বন্ধ করা হচ্ছে…
dialogs-end-outside-failed = Claude Code বন্ধ করা যায়নি
dialogs-end-outside-changed = কথোপকথনগুলো, বা সেগুলোতে কাজ চলছে কি না, তা বদলে গেছে। তালিকাটি দেখে আবার “Claude Code বন্ধ করুন” চাপুন।
dialogs-end-outside-none-left = Gasho-র বাইরে শেষ করার মতো আর কোনো সেশন নেই।
dialogs-end-outside-no-server = ওয়ার্কিং সার্ভারটি খুঁজে পাওয়া যায়নি।
dialogs-end-outside-offline = ওয়ার্কিং সার্ভারটি অফলাইনে আছে।
dialogs-end-outside-old = এই ওয়ার্কিং সার্ভার Gasho-র বাইরের সেশন শেষ করতে পারে না।

## Forking a session

dialogs-fork-title = ফর্ক করুন
dialogs-fork-note = এখন পর্যন্ত কথোপকথনসহ একই ফোল্ডারে একটি নতুন সেশন শুরু করে। মূল সেশনটিও আগের মতো ব্যবহার করতে পারবেন।
dialogs-fork-name = নতুন সেশনের নাম (অফিশিয়াল অ্যাপেও দেখা যায়)
dialogs-fork-name-codex = নতুন সেশনের নাম (Codex-এও দেখা যায়)
dialogs-fork-name-of = { $name } (ফর্ক)
dialogs-fork-name-empty = একটি নাম লিখুন।
dialogs-fork-name-long = নাম সর্বোচ্চ 60 অক্ষরের হতে পারে।
dialogs-fork-name-control = নামে লাইন ব্রেক বা কন্ট্রোল ক্যারেক্টার ব্যবহার করা যাবে না।
dialogs-fork-account-own = { $name } (মূল সেশনের মতোই)
dialogs-fork-run = ফর্ক করুন
dialogs-fork-running = শুরু হচ্ছে…
dialogs-fork-failed = সেশনটি ফর্ক করা যায়নি।
dialogs-fork-opened = ফর্ক করা সেশনটি খোলা হয়েছে।

## Renaming a session

dialogs-session-rename-claude = Gasho ও অফিশিয়াল অ্যাপে নাম বদলায়। Claude Code-কে /rename দিয়ে জানানো হয় (কাজ চললে, কাজ শেষ হওয়ার পর)।
dialogs-session-rename-codex = Gasho ও Codex-এ নাম বদলায়।
dialogs-session-rename-antigravity = Gasho-তে নাম বদলায়। Antigravity-তে কথোপকথনের শিরোনাম আগের মতোই থাকে।
dialogs-session-rename-qwen = Gasho-তে নাম বদলায়। Qwen Code-এ কথোপকথনের শিরোনাম আগের মতোই থাকে।
dialogs-session-renamed = নাম বদলানো হয়েছে।
dialogs-session-not-renamed = নাম বদলানো যায়নি।

## Deleting a session

dialogs-session-remove-title = এই সেশন মুছবেন?
dialogs-session-remove-does = Gasho-র তালিকা থেকে “{ $name }” সরায়।
dialogs-session-remove-does-claude = “{ $name }”-এর Claude Code বন্ধ করে সেশনটি Gasho-র তালিকা থেকে সরায়।
dialogs-session-remove-stops = { " " }এর কাজ মাঝপথে থেমে যাবে।
dialogs-session-remove-unsent = { " " }পাঠানোর অপেক্ষায় থাকা { $count }টি মেসেজ পাঠানো হবে না।
dialogs-session-remove-kept = কথোপকথনটি { $server }-এ থেকে যাবে। ট্যাবের বাঁদিকের “আগের কথোপকথন” থেকে আবার খুলতে পারবেন।
dialogs-session-remove-kept-terminal = কথোপকথনটি { $server }-এ থেকে যাবে। টার্মিনালে { $command } দিয়ে আবার খুলতে পারবেন।
dialogs-session-remove-kept-codex = কথোপকথনটি Codex-এ থেকে যাবে। { $server }-এ codex resume দিয়ে খুলতে পারবেন।
dialogs-session-remove-kept-agent = কথোপকথনটি { $server }-এর { $agent }-এ থেকে যাবে। ট্যাবের বাঁদিকের “আগের কথোপকথন” থেকে আবার খুলতে পারবেন (আপনার পাঠানো ছবি ছাড়া)।

## The menus a right click opens

dialogs-menu-rename = নাম বদলান…
dialogs-menu-delete = মুছুন…
dialogs-menu-unregister = সরান…
dialogs-menu-unregister-named = { $name } সরান…
dialogs-menu-worktrees = { $count }টি worktree বাছা হয়েছে
dialogs-menu-worktrees-kept = বাছাই করা কোনো worktree মোছা যাবে না।
dialogs-menu-fork = ফর্ক করুন…
dialogs-menu-pin = ট্যাব পিন করুন
dialogs-menu-unpin = ট্যাব আনপিন করুন
dialogs-menu-account-add = { $server }-এ যোগ করুন
dialogs-menu-account-add-old = ব্যবহার করতে gasho-daemon আপডেট করুন
dialogs-menu-account-default = { $provider }-এর ডিফল্ট করুন
dialogs-menu-account-cvp = CVP চালু
dialogs-menu-account-cvp-note = Opus, Sonnet ও Mythos সেশনে মডেলের নামের পাশে “CVP” দেখান
dialogs-menu-account-remove = সরান…
dialogs-menu-account-logout = লগ আউট করুন…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = নিশ্চিত করুন
dialogs-plugin-button-yes = চালিয়ে যান
