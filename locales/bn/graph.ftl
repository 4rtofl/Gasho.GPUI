# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = ব্রাঞ্চ গ্রাফ
graph-branches-not-kept = ব্রাঞ্চের তালিকা খোলা না বন্ধ, তা সেভ করা যায়নি। { $error }

## The folder as it is now, under the title

graph-detached = কোনো ব্রাঞ্চে নেই (detached HEAD)
graph-read-at = { $time }-এ লোড হয়েছে
graph-changes = কমিট না করা পরিবর্তন: { $changes }
graph-staged = { $count }টি স্টেজ করা
graph-unstaged = { $count }টি স্টেজ না করা
graph-untracked = { $count }টি ট্র্যাক না করা
graph-no-changes = কমিট না করা কোনো পরিবর্তন নেই

## Branches

graph-branches = ব্রাঞ্চ ({ $count })
graph-checked-out = চেক আউট করা
graph-open-on-github = GitHub-এ খুলুন
graph-no-upstream = আপস্ট্রিম নেই
graph-upstream-gone = আপস্ট্রিম মোছা হয়েছে
graph-upstream-gone-tip = { $upstream } মুছে ফেলা হয়েছে
graph-in-sync = সিঙ্ক করা
graph-in-sync-tip = { $upstream }-এর মতোই
graph-ahead = { $count }টি কমিট এখনও { $upstream }-এ পুশ করা হয়নি
graph-behind = { $upstream }-এর { $count }টি কমিট এখনও পুল করা হয়নি

## Commits

graph-commits = কমিট
graph-no-commits = এখনও কোনো কমিট নেই।
graph-truncated = সর্বশেষ { $count }টি দেখানো হচ্ছে।
graph-open-commit = কমিটটি GitHub-এ খুলুন
graph-head-detached = HEAD (কোনো ব্রাঞ্চে নেই)
graph-ref-checked-out = { $name } (চেক আউট করা)
graph-ref-synced = { $name }। { $upstream }-এর সঙ্গে একই কমিট
graph-ref-checked-out-synced = { $name } (চেক আউট করা)। { $upstream }-এর সঙ্গে একই কমিট
graph-ref-remote = { $name } (রিমোট)
graph-ref-tag = ট্যাগ { $name }
