# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count }টি টুল কল
conversation-tool-input = ইনপুট
conversation-tool-result = ফলাফল ({ $count }টি অক্ষর)
conversation-tool-error = ত্রুটি ({ $count }টি অক্ষর)
conversation-tool-result-label = ফলাফল
conversation-tool-no-result = (এখনও নেই)
conversation-tool-no-output = (কোনো আউটপুট নেই)
conversation-tool-failed = ত্রুটি
conversation-tools-failed = { $count }টি ত্রুটি
conversation-subagent = সাবএজেন্ট
conversation-copy = কপি করুন
conversation-copied = কপি হয়েছে

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = ওয়ার্কিং সার্ভার “{ $server }” অফলাইনে আছে। সংযুক্ত হলে বাকিটা লোড হবে।
conversation-not-loaded = কথোপকথন লোড করা যায়নি: { $error }
conversation-empty = এখনও কোনো মেসেজ নেই
conversation-loading-older = আগের মেসেজ লোড হচ্ছে…

## Lines of the conversation

conversation-unreadable = এই লাইনটি দেখানো যাচ্ছে না
conversation-interrupted = থামানো হয়েছে
conversation-summarized = কথোপকথনের সারসংক্ষেপ তৈরি করা হয়েছে
conversation-link-disabled = নিরাপত্তার জন্য লিংক বন্ধ রাখা হয়েছে

## What the person sent

conversation-sent = আপনার পাঠানো মেসেজ
conversation-image = ছবি
conversation-pending-command = চালানোর অপেক্ষায় (কাজ শেষ হলে)
conversation-pending-running = চলছে…
conversation-pending-message = পাঠানোর অপেক্ষায় (কাজ শেষ হলে)
conversation-pending-step = পাঠানোর অপেক্ষায় (এই ধাপের পরে)

## Files and images

conversation-press-to-show = { $name } (দেখতে ক্লিক করুন)
conversation-press-to-save = { $name } (সেভ করতে ক্লিক করুন)
conversation-press-to-enlarge = { $name } (বড় করতে ক্লিক করুন)
conversation-files-offline = ওয়ার্কিং সার্ভারটি অফলাইনে আছে, তাই ফাইল সেভ করা যাচ্ছে না।
conversation-media-offline = ওয়ার্কিং সার্ভারটি অফলাইনে আছে, তাই ছবি ও ভিডিও দেখানো যাচ্ছে না।
conversation-media-files-offline = ওয়ার্কিং সার্ভারটি অফলাইনে আছে, তাই ছবি ও ভিডিও দেখানো এবং ফাইল সেভ করা যাচ্ছে না।
conversation-files-not-sent = পাঠানো যায়নি: { $error }
conversation-no-reason = (কোনো কারণ রেকর্ড করা হয়নি)
conversation-image-named = ছবি: { $name }
conversation-image-unsupported = { $name }: এই ফরম্যাট দেখানো যায় না ({ $type })
conversation-image-missing = { $name }: দেখানো যাচ্ছে না (ফাইলটি হয়তো মুছে ফেলা বা সরিয়ে নেওয়া হয়েছে)
conversation-type-unknown = অজানা ধরন

## An image over the whole window

conversation-viewer-previous = আগেরটি (←)
conversation-viewer-next = পরেরটি (→)
conversation-viewer-unsupported = এই ফরম্যাট দেখানো যায় না ({ $type })
conversation-viewer-missing = দেখানো যাচ্ছে না (ফাইলটি হয়তো মুছে ফেলা বা সরিয়ে নেওয়া হয়েছে)
conversation-viewer-unreadable = ছবিটি পড়া যায়নি। ফাইলটি হয়তো আর নেই, অথবা ওয়ার্কিং সার্ভার সংযুক্ত নেই।
conversation-viewer-scale = জুম
conversation-viewer-fit = পুরোটা দেখান
conversation-viewer-fit-tip = পুরো ছবিটি জায়গার মধ্যে আঁটিয়ে দেখান
conversation-subtasks = দেওয়া কাজ
conversation-subtask-open = খুলুন
conversation-subtask-stop = থামান
conversation-subtask-stopping = থামানো হচ্ছে…
conversation-subtask-stop-tip = এই কাজটি থামায়। কথোপকথন থেকে যায়, পরে খোলা যাবে
conversation-subtask-not-stopped = থামানো যায়নি
conversation-subtask-full = পুরো স্ক্রিনে খুলুন
conversation-subtasks-given = অর্পণ করা কাজ: { $count }
conversation-subtask-working = কাজ চলছে
conversation-subtask-done = সম্পন্ন
conversation-subtask-stopped = থামানো হয়েছে
conversation-subtask-unfinished = সম্পূর্ণ হয়নি
conversation-subtask-not-started = শুরু করা যায়নি: { $error }
conversation-subtasks-used = যেসব এজেন্টকে কাজ দেওয়া হয়েছে
conversation-subtasks-more = আরও { $count }টি
