# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = নতুন চ্যাট
chat-today = আজ
chat-yesterday = গতকাল
chat-earlier = আরও আগে
chat-none = এখনও কোনো চ্যাট নেই।
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Just Chat-এর বিল্ট-ইন স্ক্রিন ব্যবহার করা যাচ্ছে না।
chat-connecting = Gasho সার্ভারের সঙ্গে সংযোগের অপেক্ষা করা হচ্ছে…
chat-missing = চ্যাটটি খুঁজে পাওয়া যাচ্ছে না। এটি মুছে ফেলা হয়েছে, অথবা এর ওয়ার্কিং সার্ভার অফলাইনে আছে।

## The first screen of a new chat

chat-start-with = { $agent }-এর সঙ্গে চ্যাট করুন
chat-starting = শুরু হচ্ছে…
chat-runs-on = { $server }-এ চলে ·{ " " }
chat-change-server = সেটিংসে বদলান

## The chat open

chat-saving-name = সেভ হচ্ছে…
chat-rename-tip = নাম বদলান
chat-delete-ends = এতে সেশনটিও শেষ হয়ে যাবে।
chat-offline = { $server } অফলাইনে আছে। আবার সংযুক্ত হলে যেখানে থেমেছিলেন সেখান থেকেই চালিয়ে যেতে পারবেন।
chat-not-started = এই চ্যাটের সেশন এখনও শুরু হয়নি।
chat-start = শুরু করুন
chat-not-reopened = এই চ্যাটের কথোপকথন আবার খোলা যায়নি।
chat-open-again = আবার চেষ্টা করুন
chat-start-another = নতুন চ্যাট শুরু করুন
chat-waiting-session = সেশনের জন্য অপেক্ষা করা হচ্ছে…
chat-reopening = কথোপকথন আবার খোলা হচ্ছে…
chat-keep-session = সেশনটি তালিকায় সেভ করুন

## Why no chat can be started

chat-server-outdated = { $server }-এর gasho-daemon চ্যাট শুরু করতে পারে না। gasho-daemon আপডেট করুন।
chat-server-part-stopped = { $server }-এ Just Chat চলছে না।
chat-open-plugins = “প্লাগইন” খুলুন
chat-server-cannot = এই ওয়ার্কিং সার্ভারে চ্যাট শুরু করা যায় না।
chat-no-server = চ্যাট শুরু করার মতো কোনো ওয়ার্কিং সার্ভার নেই। চ্যাট সমর্থন করে এমন gasho-daemon-এ আপডেট করুন।
chat-daemon-cannot = এই gasho-daemon চ্যাট শুরু করতে পারে না।
chat-part-stopped = Just Chat-এর daemon অংশটি চলছে না।
chat-agent-outdated = এই ওয়ার্কিং সার্ভারের gasho-daemon এই এজেন্ট শুরু করতে পারে না।
chat-agent-not-installed = এই ওয়ার্কিং সার্ভারে এটি ইনস্টল করা নেই।
chat-agent-logged-out = লগ ইন করতে হবে।
chat-agent-cannot = এই ওয়ার্কিং সার্ভারে এটি শুরু করা যায় না।
chat-agent-no-chats = এই ওয়ার্কিং সার্ভারের gasho-daemon এই এজেন্টের সঙ্গে চ্যাট সমর্থন করে না।

## What went wrong

chat-unknown-reason = কারণ অজানা।
chat-no-session-id = কোনো সেশন ID ফেরত আসেনি।
chat-session-missing = আবার চালু করা সেশনটি খুঁজে পাওয়া যাচ্ছে না।
chat-session-ended = চ্যাটের সেশনটি শেষ হয়েছে।
chat-session-not-ended = সেশনটি শেষ করা যায়নি: { $error }
chat-session-not-kept = সেশনটি চ্যাটের তালিকায় সেভ করা যায়নি: { $error }
chat-launched-not-kept = সেশন শুরু হয়েছে, কিন্তু সেটি চ্যাটের তালিকায় সেভ করা যায়নি: { $error }
chat-resumed-not-kept = কথোপকথন আবার চালু হয়েছে, কিন্তু সেটি চ্যাটের তালিকায় সেভ করা যায়নি: { $error }
chat-setting-not-kept = সেভ করা যায়নি: { $why }
chat-value-not-saved = মানটি সেভ করা যায়নি।
chat-answer-unread = Just Chat-এর সাড়া পড়া যায়নি। { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = চ্যাট তৈরি করা
chat-log-attach = চ্যাটের সেশন সেভ করা
chat-log-rename = চ্যাটের নাম বদলানো
chat-log-delete = চ্যাট মোছা

## Just Chat's settings

chat-settings-server = ওয়ার্কিং সার্ভার
chat-settings-server-note = নতুন চ্যাট এই ওয়ার্কিং সার্ভারে শুরু হয়। আগের চ্যাটগুলো যে ওয়ার্কিং সার্ভারে তৈরি হয়েছিল, সেখানেই চলতে থাকে।
chat-settings-offline = { $server } (অফলাইন)
