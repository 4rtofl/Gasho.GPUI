# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = ফাইল
files-new = নতুন ফাইল
files-new-tip = এই ফোল্ডারে নতুন ফাইল তৈরি করুন
files-edit = এডিট করুন
files-edit-tip = এই ফাইল এডিট করুন
files-edit-read-only = এই ফাইলে লেখা যায় না (শুধু পড়া যায়)
files-stop-editing = বাতিল করুন
files-save-tip = সেভ করুন (Ctrl+S, ⌘S)

## A new file

files-new-name = নতুন ফাইলের নাম (এই ফোল্ডারেই তৈরি হবে)
files-create = তৈরি করুন
files-creating = তৈরি হচ্ছে…
files-not-created = ফাইল তৈরি করা যায়নি।
files-name-missing = ফাইলের নাম লিখুন।
files-name-spaces = ফাইলের নামের শুরুতে বা শেষে স্পেস থাকা যাবে না।
files-name-not-allowed = এই নাম ব্যবহার করা যাবে না।
files-name-slash = নামে / থাকা যাবে না। অন্য ফোল্ডারে ফাইল তৈরি করতে আগে সেই ফোল্ডারটি খুলুন।
files-name-control = ফাইলের নামে লাইন ব্রেক বা কন্ট্রোল ক্যারেক্টার থাকা যাবে না।
files-name-long = ফাইলের নামটি খুব লম্বা।

## The files of a folder

files-empty-folder = এই ফোল্ডারটি খালি।
files-truncated = নামের ক্রমে প্রথম { $count }টি দেখানো হচ্ছে।
files-read-at = { $time }-এ লোড হয়েছে
files-outside = ফোল্ডারের বাইরে
files-outside-tip = সেশনের ফোল্ডারের বাইরের লিংক খোলা যায় না।
files-broken-link = লিংক কাজ করে না
files-cannot-open = খোলা যায় না
files-unsaved = সেভ হয়নি

## A file

files-changed = { $time } আপডেট হয়েছে
files-lines = { $count }টি লাইন
files-crlf = এই ফাইলের লাইন ব্রেক CRLF। সেভ করলেও CRLF-ই থাকে।
files-read-only = শুধু পড়া যায়
files-unsaved-changes = সেভ না করা পরিবর্তন আছে
files-saved = সেভ হয়েছে ({ $time })
files-view = প্রিভিউ
files-source = টেক্সট
files-wrap = লাইন ভাঙুন
files-wrap-tip = লম্বা লাইন ভেঙে দেখান
files-too-large = ফাইলটি খুব বড়, তাই দেখানো যাচ্ছে না ({ $size })। টেক্সট সর্বোচ্চ 1 MB ও ছবি সর্বোচ্চ 5 MB হতে পারে।
files-not-text = এটি টেক্সট ফাইল নয় (বাইনারি, অথবা এর এনকোডিং UTF-8 নয়), তাই দেখানো হচ্ছে না।
files-empty-file = এই ফাইলটি খালি।
files-encoding-auto = স্বয়ংক্রিয়
files-view-only = শুধু দেখা
files-view-only-tip = শুধু UTF-8 হিসেবে ঠিকভাবে পড়া যায় এমন ফাইল সম্পাদনা ও সেভ করা যায়
files-crlf-view-only = এই ফাইলে CRLF লাইন ব্রেক আছে।
files-loading = লোড হচ্ছে…
files-line-too-long = একটি লাইন খুব লম্বা, তাই দেখানো হচ্ছে না। এনকোডিং ভুল হলে ওপরের ঘরে অন্যটি বেছে নিন।
files-not-text-in-encoding = টেক্সট হিসেবে পড়া যাচ্ছে না, তাই দেখানো হচ্ছে না। ওপরের ঘরে অন্য এনকোডিং বেছে নিলে পড়া যেতে পারে।

## Saving a file

files-not-saved = ফাইলটি সেভ করা যায়নি।
files-conflict = আপনি এডিট শুরু করার পর এই ফাইলটি বদলেছে (হয়তো Claude বদলেছে)। ওভাররাইট করলে সেই পরিবর্তনগুলো হারিয়ে যাবে।
files-conflict-refused = ফাইলটি সেভ করা হয়নি। আপনি এডিট শুরু করার পর এটি বদলেছে (হয়তো Claude বদলেছে)। ওভাররাইট করলে সেই পরিবর্তনগুলো হারিয়ে যাবে।
files-overwrite = ওভাররাইট করুন
files-discard-and-reload = এডিট বাতিল করে রিলোড করুন
files-discard-and-reload-question = আপনার এডিট বাতিল করে ফাইলটি এখন যেমন আছে তেমন লোড করবেন?
files-discard-question = সেভ না করা পরিবর্তন বাতিল করে এডিট করা বন্ধ করবেন?
files-leave-title = সাইট ছেড়ে যাবেন?
files-leave-detail = আপনার করা পরিবর্তন হয়তো সেভ হবে না।
files-leave = ছেড়ে যান
files-view-not-kept = ফাইল কীভাবে দেখানো হবে তা সেভ করা যায়নি। { $error }

## A picture

files-image-loading = ছবি লোড হচ্ছে…
files-image-format = এই ফরম্যাটের ছবি দেখানো যায় না ({ $type })।
files-image-unreadable = ছবির ডেটা পড়া যায়নি।
files-image-not-decoded = ছবিটি ডিকোড করা যায়নি। { $error }
files-image-not-read = ছবি হিসেবে পড়া যায়নি, তাই দেখানো হচ্ছে না।
files-image-too-large = ছবিটি খুব বড়, তাই দেখানো যাচ্ছে না ({ $size })। ছবি সর্বোচ্চ 5 MB হতে পারে।
files-image-previous = আগের ছবি (←)
files-image-next = পরের ছবি (→)
files-image-scale = জুম
files-image-fit = পুরোটা দেখান
files-image-fit-tip = যে মাপে পুরো ছবি আঁটে, সেই মাপে ফেরান

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = সেশনে ফিরে যান
files-panel-width-not-kept = প্যানেলের প্রস্থ সেভ করা যায়নি। { $error }
files-session-not-found = সেশনটি খুঁজে পাওয়া যাচ্ছে না। এটি শেষ হয়ে গেছে, অথবা { $name }-এর gasho-daemon সংযুক্ত নেই।
files-session-not-found-unnamed = সেশনটি খুঁজে পাওয়া যাচ্ছে না। এটি শেষ হয়ে গেছে, অথবা এই ওয়ার্কিং সার্ভারের gasho-daemon সংযুক্ত নেই।

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = টার্মিনাল
files-terminal-end = শেল শেষ করুন
files-terminal-opening = খোলা হচ্ছে…
files-terminal-reopen = আবার খুলুন
files-terminal-reconnecting = Gasho সার্ভারের সঙ্গে আবার সংযোগ করা হচ্ছে…
files-terminal-exited = শেল শেষ হয়েছে।
files-terminal-exited-code = শেল শেষ হয়েছে (এক্সিট কোড { $code })।
files-terminal-exited-error = টার্মিনাল শেষ হয়েছে: { $error }
files-terminal-not-opened = টার্মিনাল খোলা যায়নি।
files-terminal-hub-old = এই gasho-hub টার্মিনাল সমর্থন করে না। gasho-hub আপডেট করুন।
files-terminal-not-permitted = { $plugin }-এর টার্মিনাল খোলার অনুমতি নেই (gasho-plugin.json-এর permissions)।
files-terminal-server-unknown = এই ওয়ার্কিং সার্ভারটি অজানা।
files-terminal-daemon-old = এই ওয়ার্কিং সার্ভারের gasho-daemon পুরোনো, তাই টার্মিনাল খোলা যায় না। gasho-daemon আপডেট করুন।
files-terminal-no-session = এই সেশনটি ওয়ার্কিং সার্ভারে নেই।
