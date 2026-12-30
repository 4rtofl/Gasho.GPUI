# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = IntegratedBrowser খুলুন
browser-close = IntegratedBrowser বন্ধ করুন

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

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = কুকি ও সেভ করা ডেটা মুছবেন?
browser-data-note = “{ $session }”-এর ব্রাউজারে খোলা সাইটগুলো থেকে লগ আউট হয়ে যাবে।
browser-data-clear-now = মুছুন
browser-data-clearing = মোছা হচ্ছে…
browser-data-not-open = ব্রাউজার খোলা নেই।
