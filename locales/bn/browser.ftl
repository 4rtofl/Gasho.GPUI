# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = IntegratedBrowser খুলুন
browser-close = IntegratedBrowser বন্ধ করুন
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = IntegratedBrowser খুলুন ({ $agent } নিয়ন্ত্রণ করছে)

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = নতুন ট্যাব
browser-close-tab = ট্যাব বন্ধ করুন
browser-widen = কথোপকথনের ওপর বড় করুন
browser-put-beside = কথোপকথনের পাশে ফেরান
browser-go-forward = সামনে যান
browser-stop-loading = থামান
browser-more-actions = আরও
browser-address-hint = URL বা পোর্ট নম্বর

## The menu

browser-page-width = পেজের প্রস্থ
browser-width-of-panel = প্যানেলের প্রস্থ
browser-width-of-tablet = ট্যাবলেট
browser-width-of-phone = ফোন
browser-open-in-default = ডিফল্ট ব্রাউজারে খুলুন
browser-clear-site-data = কুকি ও সেভ করা ডেটা মুছুন

## The pages offered

browser-ports = ব্যবহৃত পোর্ট
browser-ports-of = { $server }-এ ব্যবহৃত পোর্ট
browser-recent-pages = সাম্প্রতিক পেজ

## Why there is no page

browser-starting = ব্রাউজার খোলা হচ্ছে…
browser-not-opened = ব্রাউজার খোলা যায়নি
browser-no-chromium = Chromium নেই
browser-needs-chromium = ব্রাউজার ব্যবহার করতে { $server }-এ Chromium ডাউনলোড করতে হবে।
browser-fetch-chromium = Chromium ডাউনলোড করুন
browser-fetching-chromium = Chromium ডাউনলোড হচ্ছে
browser-unreachable = { $place }-এ সংযোগ করা যাচ্ছে না
browser-port-unused = { $server }-এ কোনো প্রোগ্রাম এই পোর্টে সংযোগের অপেক্ষায় নেই।
browser-open-place = { $place } খুলুন
browser-reconnecting = Gasho সার্ভারের সঙ্গে আবার সংযোগ করা হচ্ছে…
browser-server-unknown = এই ওয়ার্কিং সার্ভার সম্পর্কে কোনো তথ্য নেই।
browser-old-daemon = এই ওয়ার্কিং সার্ভারের gasho-daemon পুরোনো, তাই ব্রাউজার খোলা যায় না। gasho-daemon আপডেট করুন।
browser-session-gone = এই সেশন ওয়ার্কিং সার্ভারে নেই।

## Errors

browser-only-web = শুধু http ও https ঠিকানা খোলা যায়।
browser-address-unreadable = ঠিকানাটি পড়া যাচ্ছে না।
browser-address-too-long = ঠিকানাটি খুব লম্বা।
browser-not-copied = কপি করা যায়নি। { $error }
browser-copied-in-part = বাছাই করা লেখা লম্বা, তাই শুধু প্রথম 100,000 অক্ষর কপি হয়েছে।
browser-paste-too-long = পেস্ট করার লেখা খুব লম্বা (সর্বোচ্চ 64 KB)।

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = শুধু প্রথম { $count }টি বিকল্প দেখানো হচ্ছে

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = মন্তব্য যোগ করুন
browser-comment-end = শেষ করুন (Esc)
browser-comment-hint = মন্তব্য লিখুন
browser-comment-post-now = সঙ্গে সঙ্গে পোস্ট
browser-comment-post = পোস্ট করুন
browser-comment-put = যোগ করুন
browser-comment-delete = মুছুন
browser-comment-maybe-sent = হয়তো পাঠানো হয়নি
browser-comments-show = মন্তব্যের তালিকা দেখান
browser-comments-hide = মন্তব্যের তালিকা বন্ধ করুন
browser-comments-post-all = সব মন্তব্য পোস্ট করুন
browser-comments-post-all-now = সব পোস্ট করুন
browser-comments-count = { $count }টি মন্তব্য
browser-comments-none = কোনো মন্তব্য নেই।
browser-comments-not-sent = মন্তব্য পাঠানো যায়নি
browser-comments-not-sent-why = মন্তব্য পাঠানো যায়নি। { $why }
browser-session-takes-none = এই সেশনে এখন কিছু পাঠানো যাচ্ছে না।
browser-comments-answer-first = আগে প্রশ্ন বা অনুমতির অনুরোধের উত্তর দিন, তারপর পোস্ট করুন।
browser-comments-too-long = একবারে সর্বোচ্চ { $max }টি অক্ষর পাঠানো যায়। মন্তব্য কমান বা ছোট করুন।
browser-comment-post-now-not-kept = “সঙ্গে সঙ্গে পোস্ট” সেটিংটি সেভ করা যায়নি। { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = স্ক্রিনশট নিয়ে কথোপকথনে অ্যাটাচ করুন
browser-console-attach = কথোপকথনে অ্যাটাচ করুন
browser-console-errors = কনসোল ({ $count }টি ত্রুটি)
browser-console-empty = এখনও কিছু নেই।

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = { $agent } নিয়ন্ত্রণ করছে
browser-agent-held = আপনি নিয়ন্ত্রণ করছেন। { $agent } অপেক্ষা করছে
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = নিয়ন্ত্রণ নিন
# The button beside browser-agent-held.
browser-agent-give = { $agent }-কে ফিরিয়ে দিন

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = “{ $name }” দেখানো
browser-cursor-click-of = “{ $name }”-এ ক্লিক করা
browser-cursor-click = ক্লিক করা
browser-cursor-type-of = “{ $name }”-এ টাইপ করা
browser-cursor-type = টাইপ করা
browser-cursor-key-of = “{ $name }”-এ কী চাপা
browser-cursor-key = কী চাপা
browser-cursor-scroll-of = “{ $name }” স্ক্রল করা
browser-cursor-scroll = স্ক্রল করা
browser-cursor-navigate-of = “{ $name }” খোলা
browser-cursor-navigate = পেজ খোলা
browser-cursor-read-of = “{ $name }” পড়া
browser-cursor-read = পেজ পড়া
browser-cursor-console-of = “{ $name }”-এর কনসোল পড়া
browser-cursor-console = কনসোল পড়া
browser-cursor-screenshot-of = “{ $name }”-এর স্ক্রিনশট নেওয়া
browser-cursor-screenshot = স্ক্রিনশট নেওয়া

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = ব্রাউজারের অনুমতি
browser-ask = { $site } নিয়ন্ত্রণ করা
# What senju-answer-session says under the pointer.
browser-ask-session-tip = এই সেশনের বাকি সময় ব্রাউজারে { $site } খোলা ও নিয়ন্ত্রণ করা

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = কুকি ও সেভ করা ডেটা মুছবেন?
browser-data-note = “{ $session }”-এর ব্রাউজারে খোলা সাইটগুলো থেকে লগ আউট হয়ে যাবে।
browser-data-clear-now = মুছুন
browser-data-clearing = মোছা হচ্ছে…
browser-data-not-open = ব্রাউজার খোলা নেই।
