# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = হোম
home-server-count = { $count }টি ওয়ার্কিং সার্ভার
home-session-count = { $count }টি সেশন
home-new-session = নতুন সেশন
home-reset-order = বিন্যাস রিসেট করুন
home-reset-order-tip = টাইলগুলোকে শুরুর ক্রমে ফিরিয়ে দেয়
home-order-not-saved = টাইলের ক্রম সেভ করা যায়নি। { $error }
home-tile-move = সরাতে টেনে আনুন (অ্যারো কী দিয়েও সরানো যায়)

## The numbers at the top

home-busy = কাজ চলছে
home-waiting = আপনার অপেক্ষায়
home-idle = কাজ নেই
home-sent = পাঠানো প্রম্পট
home-tokens = টোকেন
home-names-more = { $names } ও আরও { $count }টি
home-names-none = নেই
home-last-day = গত 24 ঘণ্টা
home-last-day-both = গত 24 ঘণ্টা (Claude Code ও Codex)
home-last-day-subagents = গত 24 ঘণ্টা (সাবএজেন্টসহ)
home-day-before = তার আগের 24 ঘণ্টার তুলনায়
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = সেশন
home-sessions-none = Gasho থেকে এখনও কোনো সেশন শুরু হয়নি।
home-sessions-loading = তালিকার জন্য অপেক্ষা করা হচ্ছে…
home-start-session = সেশন শুরু করুন
home-show-less = কম দেখান
home-show-all = সব দেখান ({ $count })
home-queued = পাঠানোর অপেক্ষায় { $count }
home-session-tokens = { $total } টোকেন
home-session-tokens-with = এই সেশনে এখন পর্যন্ত ব্যবহৃত টোকেন (সাবএজেন্টসহ)
home-session-tokens-without = এই সেশনে এখন পর্যন্ত ব্যবহৃত টোকেন (সাবএজেন্ট বাদে)
home-cost = ${ $cost }
home-needs-permission = অনুমতির অনুরোধ
home-needs-answer = উত্তরের অপেক্ষায়
home-waits-for-answer = একটি প্রশ্নে আপনার উত্তরের অপেক্ষায়
home-waits-for-plan = পরিকল্পনায় আপনার অনুমোদনের অপেক্ষায়
home-waits = আপনার অপেক্ষায়

## The notifications

home-notifications = বিজ্ঞপ্তি
home-notifications-count = { " " }({ $count })
home-notifications-spread = সব দেখান
home-notifications-stack = গুছিয়ে রাখুন
home-notifications-read = সব পঠিত করুন
home-notifications-none = কোনো নতুন বিজ্ঞপ্তি নেই

## The tokens

home-breakdown = কোন খাতে কত টোকেন (গত 24 ঘণ্টা)
home-breakdown-none = গত 24 ঘণ্টায় কোনো টোকেন ব্যবহার হয়নি।
home-tokens-input = ইনপুট
home-tokens-output = আউটপুট
home-tokens-cache-write = ক্যাশে লেখা
home-tokens-cache-read = ক্যাশ থেকে পড়া
home-tokens-cache-read-note = ক্যাশ থেকে পড়া মানে তখন পর্যন্ত হওয়া কথোপকথন, যা প্রতিবার আবার পড়া হয়।
home-heatmap = টোকেনের হিটম্যাপ
home-heatmap-loading = লোড হচ্ছে…
home-heatmap-none = এখনও কোনো টোকেন ব্যবহার হয়নি। Gasho থেকে শুরু করা কোনো সেশনে ব্যবহার হলে প্রতিদিনের পরিমাণ এখানে দেখা যাবে।
home-heatmap-outdated = কোনো gasho-daemon দিনভিত্তিক টোকেনের হিসাব পাঠাচ্ছে না। এখানে দেখতে gasho-daemon আপডেট করুন।
home-heatmap-note = দিনের হিসাব জাপানের সময় অনুযায়ী। সাবএজেন্টও এতে ধরা আছে।
home-heatmap-note-both = দিনের হিসাব জাপানের সময় অনুযায়ী। Claude Code-এ সাবএজেন্ট ধরা আছে, Codex-এ নেই।

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = টোকেন
home-heatmap-less = কম
home-heatmap-more = বেশি
home-heatmap-best = সর্বোচ্চ: { $date } ·{ " " }
home-heatmap-year = গত 1 বছরে { $total } { $unit }
home-heatmap-months = গত { $count } মাসে { $total } { $unit }
home-heatmap-weeks = গত { $count } সপ্তাহে { $total } { $unit }

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count }টি ফাইল পাঠানো হয়েছে
home-did-send-prompt = প্রম্পট পাঠানো হয়েছে
home-did-what = { $did }: { $what }
home-did-allow = অনুমতি দেওয়া হয়েছে
home-did-allow-always = সবসময়ের জন্য অনুমতি দেওয়া হয়েছে
home-did-deny = প্রত্যাখ্যান করা হয়েছে
home-did-answer = প্রশ্নের উত্তর দেওয়া হয়েছে
home-did-approve = পরিকল্পনা অনুমোদন করা হয়েছে
home-did-revise = পরিকল্পনায় পরিবর্তন চাওয়া হয়েছে
home-did-answer-permission = অনুমতির অনুরোধের উত্তর দেওয়া হয়েছে
home-did-stop-at-question = প্রশ্নের উত্তর না দিয়ে থামানো হয়েছে
home-did-stop-at-plan = পরিকল্পনা অনুমোদন না করে থামানো হয়েছে
home-did-screen = স্ক্রিনের অ্যাকশন
home-did-screen-times = স্ক্রিনের { $count }টি অ্যাকশন
home-did-screen-times-on = স্ক্রিনের { $count }টি অ্যাকশন · { $device }
home-did-screen-times-on-others = স্ক্রিনের { $count }টি অ্যাকশন · { $device } ও অন্যান্য
home-did-enable-plugin = প্লাগইন সক্রিয় করা হয়েছে
home-did-disable-plugin = প্লাগইন নিষ্ক্রিয় করা হয়েছে
home-did-move-plugin = প্লাগইনের ওয়ার্কিং সার্ভার বদলানো হয়েছে
home-did-set-plugin = প্লাগইনের সেটিং বদলানো হয়েছে
home-did-add-plugin = প্লাগইন যোগ করা হয়েছে
home-did-update-plugin = প্লাগইন আপডেট করা হয়েছে
home-did-remove-plugin = প্লাগইন সরানো হয়েছে
home-did-update-daemon = gasho-daemon আপডেট করা হয়েছে
home-did-open-terminal = টার্মিনাল খোলা হয়েছে
home-did-close-terminal = টার্মিনাল বন্ধ করা হয়েছে
home-did-end-terminal = টার্মিনাল শেষ করা হয়েছে
home-did-create-folder = ফোল্ডার তৈরি করা হয়েছে
home-did-start = শুরু করা হয়েছে
home-did-trust-and-start = বিশ্বাস করে শুরু করা হয়েছে
home-did-clone = ক্লোন করা হয়েছে
home-did-add-repo = রিপোজিটরি যোগ করা হয়েছে
home-did-remove-repo = রিপোজিটরি সরানো হয়েছে
home-did-create-file = ফাইল তৈরি করা হয়েছে
home-did-save-file = ফাইল সেভ করা হয়েছে
home-did-interrupt = কাজ থামানো হয়েছে
home-did-stop-task = ব্যাকগ্রাউন্ডের একটি টাস্ক থামানো হয়েছে
home-did-stop-tasks = ব্যাকগ্রাউন্ডের সব টাস্ক থামানো হয়েছে
home-did-rename = নাম বদলানো হয়েছে
home-did-rename-unnamed = সেশনের নাম বদলানো হয়েছে
home-did-fork = ফর্ক করা হয়েছে
home-did-fork-unnamed = সেশন ফর্ক করা হয়েছে
home-did-delete = মোছা হয়েছে
home-did-delete-unnamed = সেশন মোছা হয়েছে
home-did-pin = ট্যাব পিন করা হয়েছে
home-did-unpin = ট্যাব আনপিন করা হয়েছে
home-did-end-outside = Gasho-র বাইরের কথোপকথন শেষ করা হয়েছে
home-did-delete-worktree = worktree মোছা হয়েছে
home-did-delete-worktree-force = worktree মোছা হয়েছে (পরিবর্তন বাতিল করে)
home-operations = সাম্প্রতিক অ্যাকশন
home-operations-none = এখনও কোনো অ্যাকশন নেই।
home-operation-of-plugin = প্লাগইন
home-operation-of-ended = শেষ হওয়া সেশন

## The working servers

home-machines = ওয়ার্কিং সার্ভার
home-machines-none = কোনো ওয়ার্কিং সার্ভার নিবন্ধিত নেই।
home-machine-sessions = { $count }টি সেশন
home-machine-can-update = { $facts } (আপডেট আছে)
home-machine-offline = অফলাইন · শেষ সংযোগ { $when }

## The memory

home-memory = মেমোরি
home-memory-caution = খেয়াল করুন
home-memory-warning = সতর্কতা
home-memory-unsupported = সমর্থিত নয়
