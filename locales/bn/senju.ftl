# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = দেখা
senju-level-operate = নিয়ন্ত্রণ
senju-level-use = ব্যবহার
senju-level-view-note = স্ক্রিনশট নেয় ও জুম করে দেখে
senju-level-operate-note = ক্লিক, টাইপ, স্ক্রল ইত্যাদি করে (দেখাও এর মধ্যে পড়ে)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = স্ক্রিনের অনুমতি
senju-ask-view = { $device }-এর স্ক্রিন দেখা
senju-ask-operate = { $device }-এর স্ক্রিন নিয়ন্ত্রণ করা
senju-ask-use = { $device }-এর স্ক্রিন ব্যবহার করা
senju-ask-operate-note = নিয়ন্ত্রণের মধ্যে দেখাও পড়ে।
senju-ask-held = এখন “{ $session }” নিয়ন্ত্রণ করছে। নিয়ন্ত্রণ এই সেশনে আনলে ওই সেশন আর নিয়ন্ত্রণ করতে পারবে না।
senju-answer-once = শুধু এবার
senju-answer-once-tip = শুধু এই একবারের জন্য অনুমতি দেয়
senju-answer-session = এই সেশনের জন্য
senju-answer-session-view-tip = এই সেশনের বাকি সময় স্ক্রিন দেখা
senju-answer-session-operate-tip = এই সেশনের বাকি সময় স্ক্রিন নিয়ন্ত্রণ করা
senju-answer-session-use-tip = এই সেশনের বাকি সময় স্ক্রিন ব্যবহার করা
senju-answer-move = এই সেশনে আনুন
senju-answer-move-tip = নিয়ন্ত্রণ এই সেশনে নিয়ে আসে
senju-ask-refuse = প্রত্যাখ্যান করুন
senju-ask-refuse-tip = প্রত্যাখ্যান করে, আর এই সেশনে আবার জিজ্ঞেস করে না। সঙ্গে যা লিখবেন তা { $agent }-কে জানানো হয়।

## What a session is allowed, on its card on the home

senju-revoke = অনুমতি তুলে নিন
senju-grant = স্ক্রিনের অনুমতি দিন
senju-not-revoked = অনুমতি তুলে নেওয়া যায়নি।
senju-connection-lost = সংযোগ বিচ্ছিন্ন হয়ে গেছে, তাই ফলাফল জানা যায়নি।

## The dialog that allows a session a screen

senju-grant-heading = স্ক্রিনের অনুমতি দিন
senju-grant-note = সেশন শেষ না হওয়া পর্যন্ত এই সেশনকে আপনার বেছে নেওয়া ডিভাইসের স্ক্রিন ব্যবহার করতে দেয়। সেশনের কার্ড থেকে যেকোনো সময় অনুমতি তুলে নিতে পারবেন।
senju-grant-device = ডিভাইস
senju-grant-no-device = Senju আছে এমন কোনো ডিভাইস নেই।
senju-grant-device-off = ডিভাইসের সেটিং “{ $policy }”
senju-grant-level = যা করতে পারবে
senju-grant-moves = এখন “{ $session }” নিয়ন্ত্রণ করছে। অনুমতি দিলে নিয়ন্ত্রণ এই সেশনে চলে আসবে।
senju-grant-confirm = অনুমতি দিন
senju-grant-move = { $session } থেকে আনুন
senju-not-granted = অনুমতি দেওয়া যায়নি।

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = থেমে আছে
senju-needs-human = ডিভাইসে আপনাকে দরকার
senju-stopped-note = থামানোর সুইচ চালু আছে। স্ক্রিনের টুলের সব কল প্রত্যাখ্যান করা হচ্ছে, আর আগে দেওয়া অনুমতিও আর নেই।
senju-operator = নিয়ন্ত্রণ করছে যে সেশন: { $session }
senju-policy-heading = সেশনকে যা করতে দেওয়া হবে
senju-policy-off = অনুমতি নেই
senju-policy-off-note = কোনো সেশন এটি ব্যবহার করতে পারে না, অনুমতিও চায় না
senju-policy-ask = সবসময় জিজ্ঞেস করুন
senju-policy-ask-note = দেখা ও নিয়ন্ত্রণ, দুটির জন্যই প্রতিটি সেশনে জিজ্ঞেস করে
senju-policy-view = দেখার অনুমতি
senju-policy-view-note = জিজ্ঞেস না করেই দেখতে দেয়, নিয়ন্ত্রণের জন্য জিজ্ঞেস করে
senju-policy-operate = নিয়ন্ত্রণের অনুমতি
senju-policy-operate-note = দেখা ও নিয়ন্ত্রণ, দুটিই জিজ্ঞেস না করে করতে দেয়
