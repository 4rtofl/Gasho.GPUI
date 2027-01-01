# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = হোম
sidebar-devices = ডিভাইস
sidebar-devices-update = আপডেট
sidebar-plugins = প্লাগইন
sidebar-automations = অটোমেশন
sidebar-more = আরও টুল
sidebar-more-plugin = { $name } প্লাগইন
sidebar-more-settings = সাইডবার কাস্টমাইজ করুন
sidebar-settings = সেটিংস
sidebar-accounts = অ্যাকাউন্ট
sidebar-accounts-login = লগ ইন করুন
sidebar-mark-updates = { $count }টি আপডেট আছে
sidebar-mark-notices = { $count }টি বিজ্ঞপ্তি আছে
sidebar-mark-update = আপডেট আছে
sidebar-reconnecting = আবার সংযোগ করা হচ্ছে…

## The Reactions

sidebar-reactions-none = এখনও কোনো Reaction নেই
sidebar-reactions-unfold = খুলুন
sidebar-reactions-fold = গুটিয়ে রাখুন
sidebar-reactions-by-run = সম্প্রতি চলাগুলো আগে
sidebar-reactions-not-run = এখনও চলেনি

## The list of worktrees

sidebar-worktrees = worktree
sidebar-worktrees-of = worktree · { $repos }
sidebar-clone = রিপোজিটরি ক্লোন করুন
sidebar-order-reset = শেষ ব্যবহারের ক্রমে ফেরান
sidebar-list-not-started = এখনও শুরু হয়নি
sidebar-list-not-shown = { $plugin }-এর তালিকা দেখানো যাচ্ছে না, তাই worktree দেখানো হচ্ছে (কারণটি প্লাগইনের স্ক্রিনে আছে)।
sidebar-list-trouble = সাইডবারে সেশনের তালিকা: { $why }
sidebar-worktree-deleting = মোছা হচ্ছে
sidebar-worktree-waiting = অপেক্ষায়
sidebar-worktree-unfold = খুলুন
sidebar-worktree-fold = গুটিয়ে রাখুন
sidebar-worktree-branch = ব্রাঞ্চ { $branch }
sidebar-worktree-folder = ফোল্ডার { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = রিপোজিটরি দিয়ে ফিল্টার করুন
sidebar-filter-grouping = গ্রুপ করার ধরন
sidebar-filter-flat = গ্রুপ ছাড়া
sidebar-filter-by-repo = রিপোজিটরি অনুযায়ী
sidebar-filter-by-status = কাজ চলছে কি না
sidebar-filter-by-hand = নিজের স্ট্যাটাস
sidebar-filter-view = ভিউ
sidebar-filter-nest = worktree নেস্ট করে দেখান
sidebar-filter-manage = রিপোজিটরি যোগ করুন বা সরান…
sidebar-filter-button = ফিল্টার ও গ্রুপ করুন
sidebar-filter-button-on = ফিল্টার ও গ্রুপ করুন ({ $states })
sidebar-filter-on-repos = ফিল্টার: { $repos }
sidebar-filter-on-grouping = গ্রুপ করার ধরন: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = আপনার অপেক্ষায়
sidebar-group-waiting-tip = যেসব worktree-র কোনো সেশন অনুমতির অনুরোধ বা প্রশ্নে আপনার উত্তরের, অথবা পরিকল্পনায় আপনার অনুমোদনের অপেক্ষায় আছে
sidebar-group-busy = কাজ চলছে
sidebar-group-busy-tip = যেসব worktree-র কোনো সেশনে Claude কাজ করছে
sidebar-group-idle = কাজ নেই
sidebar-group-idle-tip = যেসব worktree-তে Claude আপনার পরের প্রম্পটের জন্য তৈরি
sidebar-group-offline-tip = যেসব worktree-র সেশন এমন ওয়ার্কিং সার্ভারে আছে যা সংযুক্ত নেই
sidebar-group-none = সেশন নেই
sidebar-group-none-tip = সেশন নেই এমন worktree (যেগুলোর সেশন শেষ হয়ে গেছে এবং যেগুলো যোগ করা রিপোজিটরির; সংযুক্ত নেই এমন ওয়ার্কিং সার্ভারের worktree-ও এর মধ্যে পড়ে)
sidebar-group-other = অন্যান্য
sidebar-group-outside = রিপোজিটরির বাইরে
sidebar-group-outside-tip = { $machine } · রিপোজিটরির বাইরের ফোল্ডার
sidebar-group-folder-unknown = অজানা ফোল্ডার
sidebar-group-waiting-count = { $count }টি অপেক্ষায়

## Starting a session from a heading

sidebar-launch-in = { $group }-এ নতুন সেশন শুরু করুন
sidebar-launch-with-agent = এজেন্ট বেছে শুরু করুন
sidebar-launch-with-account = এজেন্ট ও অ্যাকাউন্ট বেছে শুরু করুন
sidebar-launch-failed = সেশন শুরু করা যায়নি।

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = আবার চালু হচ্ছে
sidebar-state-waiting = অপেক্ষায়
sidebar-state-failed = ত্রুটি
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = আরও { $count }টি

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = একটি নাম লিখুন।
sidebar-name-too-long = নাম সর্বোচ্চ { $count } অক্ষরের হতে পারে।
sidebar-name-control = নামে লাইন ব্রেক বা কন্ট্রোল ক্যারেক্টার থাকা যাবে না।
sidebar-delete-outside = Git রিপোজিটরির বাইরের ফোল্ডার Gasho থেকে মোছা যায় না।
sidebar-delete-main = রিপোজিটরির মূল worktree (রিপোজিটরির ফোল্ডারটিই) মোছা যায় না।
sidebar-delete-outdated = { $machine }-এর gasho-daemon পুরোনো, তাই worktree মোছা যায় না। gasho-daemon আপডেট করুন।
sidebar-remove-outdated = { $machine }-এর gasho-daemon পুরোনো, তাই রিপোজিটরি সরানো যায় না। gasho-daemon আপডেট করুন।
sidebar-remove-not-added = এই রিপোজিটরি { $machine }-এ যোগ করা নেই।
