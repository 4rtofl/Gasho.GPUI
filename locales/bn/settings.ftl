# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = সেটিংস
settings-none-found = কোনো সেটিংস মেলেনি।
settings-agents-heading = নতুন সেশনের ডিফল্ট
settings-agents = এজেন্ট

## 一般

settings-general = সাধারণ
settings-general-value-on = Ctrl+Enter দিয়ে পাঠানো: চালু
settings-general-value-off = Ctrl+Enter দিয়ে পাঠানো: বন্ধ
settings-general-words = Ctrl+Enter দিয়ে পাঠানো পাঠান নতুন লাইন লাইন ব্রেক Enter Return

settings-ctrl-enter-send = Ctrl+Enter দিয়ে পাঠানো
settings-ctrl-enter-send-description = চালু থাকলে মেসেজ বক্সে Enter চাপলে নতুন লাইন শুরু হয়, আর Ctrl+Enter (macOS-এ ⌘+Enter) চাপলে পাঠানো হয়। বন্ধ থাকলে Enter চাপলে পাঠানো হয়, আর Shift+Enter চাপলে নতুন লাইন শুরু হয়। এই সেটিংস শুধু এই ডিভাইসের জন্য।
settings-ctrl-enter-send-not-saved = মেসেজ কীভাবে পাঠানো হবে তা সেভ করা যায়নি। { $error }

## 表示

settings-display = ডিসপ্লে
settings-display-value = কথোপকথনের লেখা { $size }px
settings-display-words = কথোপকথনের লেখার আকার টেক্সট ফন্ট সাইজ নমুনা ডিফল্টে ফেরান

settings-theme = থিম
settings-theme-description = পুরো স্ক্রিনের রঙ। কোনো থিম বেছে না নেওয়া পর্যন্ত, আপনার সক্রিয় করা থিম প্লাগইনের রঙ ব্যবহার হয়। এই সেটিংস শুধু এই ডিভাইসের জন্য।
settings-theme-gasho = Gasho (ডিফল্ট)
settings-theme-light = হালকা
settings-theme-not-saved = থিম সেভ করা যায়নি। { $error }
settings-theme-plugin-note = সেটিংসের “ডিসপ্লে” থেকে থিম বেছে নিতে পারবেন।
settings-theme-words = থিম রঙ রং কালার স্কিম

settings-island-header = হেডারটি Dynamic Island হিসেবে দেখান
settings-island-header-description = সেশনের স্ক্রিনের হেডারটি Dynamic Island হিসেবে কথোপকথনের ওপরে ভাসে। সাধারণত এটি গুটানো থাকে, আর এর ওপর পয়েন্টার রাখলে খোলে। এই সেটিংস শুধু এই ডিভাইসের জন্য।
settings-island-header-not-saved = হেডারের সেটিংস সেভ করা যায়নি। { $error }

settings-text-size = কথোপকথনের লেখার আকার
settings-text-size-description = সেশনের স্ক্রিনে কথোপকথনের লেখা। মেসেজ বক্সের লেখা আগের মতোই থাকে। এই সেটিংস শুধু এই ডিভাইসের জন্য।
settings-text-size-description-plugins = সেশনের স্ক্রিনে কথোপকথনের লেখা এবং প্লাগইনের স্ক্রিনে পড়ার লেখা। মেসেজ বক্স ও বোতামের লেখা আগের মতোই থাকে। এই সেটিংস শুধু এই ডিভাইসের জন্য।
settings-text-size-standard = { " " }(ডিফল্ট)
settings-text-size-reset = ডিফল্টে ফেরান
settings-text-size-smaller = ছোট করুন
settings-text-size-larger = বড় করুন
settings-text-size-sample = নমুনা
settings-text-size-not-saved = লেখার আকার সেভ করা যায়নি। { $error }

settings-sample-request = লগইন বাটনটি মাঝে মাঝে চাপা যায় না। কেন, খুঁজে বের করে ঠিক করে দাও
settings-sample-cause = যে শর্তে বাটনটি নিষ্ক্রিয় হয়, সমস্যা ছিল সেখানেই। ইমেল ঠিকানার আগে বা পরে **স্পেস** থাকলে ঠিকানাটি ভুল বলে ধরা হচ্ছিল।
settings-sample-trimmed = এখন যাচাইয়ের আগে ঠিকানার আগে-পরের স্পেস বাদ দেওয়া হয়
settings-sample-tested = `LoginForm`-এর একটি টেস্ট যোগ করা হয়েছে

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = “{ $title }” সম্পর্কে

## 通知

settings-notifications = বিজ্ঞপ্তি
settings-notifications-on = চালু · { $count }টি ধরন
settings-notifications-off = বন্ধ
settings-notifications-words = ঘণ্টা বেল ডেস্কটপ বিজ্ঞপ্তি নোটিফিকেশন এই ডিভাইসে জানান হোমের বিজ্ঞপ্তি সম্পন্ন আপনার অপেক্ষায় ইনপুটের জন্য তৈরি ত্রুটি

settings-notify = এই ডিভাইসে জানান
settings-notify-description = Gasho চলার সময় সিস্টেমের বিজ্ঞপ্তিতে শুধু সেশনের নাম ও বিজ্ঞপ্তির ধরন দেখা যায়, কথোপকথনের লেখা কখনও নয়। Gasho সামনে খোলা থাকলে এই ডিভাইসে বিজ্ঞপ্তি আসে না। এই সেটিংস শুধু এই ডিভাইসের জন্য।
settings-notify-choose = কোন কোন বিষয়ে জানানো হবে তা বেছে নিতে এটি চালু করুন।
settings-notify-not-saved = বিজ্ঞপ্তির সেটিংস সেভ করা যায়নি। { $error }
settings-notify-not-shown = এই ডিভাইসে বিজ্ঞপ্তি দেখানো যায়নি: { $why }

settings-home-notify = হোমের বিজ্ঞপ্তি
settings-home-notify-description = হোমের তালিকায়, “হোম”-এর পাশের সংখ্যায় এবং সাইডবার ও ট্যাবের ঘণ্টায় যে ধরনের বিজ্ঞপ্তি দেখা যায়। বন্ধ করা ধরনের বিজ্ঞপ্তিও জমা থাকে। এই ডিভাইসে কোনগুলো আসবে তা “এই ডিভাইসে জানান” দিয়ে ঠিক হয়। সব ডিভাইসে একই।

settings-notify-done = সম্পন্ন
settings-notify-done-note = এজেন্ট জবাব শেষ করলে
settings-notify-permission = আপনার অপেক্ষায়
settings-notify-permission-note = অনুমতির অনুরোধ, প্রশ্ন বা পরিকল্পনায় আপনার উত্তর দরকার হলে
settings-notify-idle = ইনপুটের জন্য তৈরি
settings-notify-idle-note = জবাবের পর কিছুক্ষণ কোনো ইনপুট না এলে
settings-notify-error = ত্রুটি
settings-notify-error-note = ত্রুটির কারণে সেশন থেমে গেলে

## The agents' defaults

settings-agent-default = { $agent }-এর ডিফল্ট
settings-no-effort = Effort নেই
settings-claude-words = ডিফল্ট এজেন্ট ডিফল্ট মডেল ডিফল্ট Effort Opus Fable Sonnet Haiku
settings-agent-words = ডিফল্ট এজেন্ট মডেল Effort
settings-qwen-words = ডিফল্ট এজেন্ট মডেল Effort ভাবনা ছাড়া
settings-defaults-words = ডিফল্ট এজেন্ট মডেল Effort দাম

settings-default-agent = এটিকে ডিফল্ট এজেন্ট করুন
settings-default-agent-claude = “+” চাপলে Claude Code শুরু হয়। অন্য এজেন্টকে ডিফল্ট করলে এটি বন্ধ হয়ে যায়। সব ডিভাইসে একই।
settings-default-agent-other = “+” চাপলে { $agent } শুরু হয়। যে ওয়ার্কিং সার্ভারে { $agent } ব্যবহার করা যায় না, সেখানে Claude Code শুরু হয়। এটি বন্ধ করলে আবার Claude Code ডিফল্ট হয়। সব ডিভাইসে একই।
settings-defaults-agent = ডিফল্ট এজেন্ট
settings-defaults-agent-description = “+” চাপলে যে এজেন্ট শুরু হয়। যে ওয়ার্কিং সার্ভারে আপনার বেছে নেওয়া এজেন্ট ব্যবহার করা যায় না, সেখানে Claude Code শুরু হয়। সব ডিভাইসে একই।
settings-defaults-claude-description = নতুন Claude Code সেশনের মডেল ও Effort। সেশন স্ক্রিন, প্লাগইন বা gasho-daemon session launch, যেখান থেকেই শুরু হোক, এটিই ব্যবহার হয়। মডেলে এই Effort না থাকলে তার সবচেয়ে কাছের Effort দিয়ে সেশন শুরু হয়। শুরু হওয়ার পর মেসেজ বক্সে শুধু সেই সেশনের জন্য দুটিই বদলাতে পারবেন। সেশন আবার খোলা বা ফর্ক করার সময় এটি ব্যবহার হয় না। সব ডিভাইসে একই।
settings-defaults-pick-model = মডেল বেছে নিন
settings-defaults-models = { $agent }-এর মডেল
settings-defaults-price = ইনপুট ${ $input } · আউটপুট ${ $output }
settings-defaults-model-missing = { $model }: { $why }।

settings-claude-model-description = নতুন Claude Code সেশনের মডেল। সেশন স্ক্রিন, প্লাগইন বা gasho-daemon session launch, যেখান থেকেই শুরু হোক, এটিই ব্যবহার হয়। শুরু হওয়ার পর মেসেজ বক্সে শুধু সেই সেশনের মডেল বদলাতে পারবেন। সেশন আবার খোলা বা ফর্ক করার সময় এটি ব্যবহার হয় না। সব ডিভাইসে একই।
settings-claude-effort-description = নতুন Claude Code সেশনের Effort। মডেলে এই Effort না থাকলে তার সবচেয়ে কাছের Effort দিয়ে সেশন শুরু হয়। সেশন আবার খোলা বা ফর্ক করার সময় এটি ব্যবহার হয় না। সব ডিভাইসে একই।
settings-agent-model-description = নতুন { $agent } সেশনের মডেল ও Effort। সেশন স্ক্রিন, প্লাগইন বা gasho-daemon session launch, যেখান থেকেই শুরু হোক, এটিই ব্যবহার হয়। ওয়ার্কিং সার্ভারের { $agent }-এ এর কোনোটি না থাকলে সেটি ছাড়াই সেশন শুরু হয় এবং স্ক্রিনে তা জানানো হয়। সেশন আবার খোলা বা ফর্ক করার সময় এটি ব্যবহার হয় না। সব ডিভাইসে একই।
settings-agent-model-description-near = নতুন { $agent } সেশনের মডেল ও Effort। সেশন স্ক্রিন, প্লাগইন বা gasho-daemon session launch, যেখান থেকেই শুরু হোক, এটিই ব্যবহার হয়। ওয়ার্কিং সার্ভারের { $agent }-এ মডেলটি না থাকলে সেটি ছাড়াই সেশন শুরু হয়। মডেলে Effort-টি না থাকলে সবচেয়ে কাছেরটি ব্যবহার হয়। দুই ক্ষেত্রেই স্ক্রিনে তা জানানো হয়। সেশন আবার খোলা বা ফর্ক করার সময় এটি ব্যবহার হয় না। সব ডিভাইসে একই।

settings-model-own = ওয়ার্কিং সার্ভারের { $agent }-এ যা সেট করা আছে
settings-model-not-listed = তালিকায় নেই
settings-model-not-anywhere = কোনো ওয়ার্কিং সার্ভারের তালিকাতেই নেই
settings-model-not-on-pro = Pro প্ল্যানে পাওয়া যায় না
settings-more-models = অন্যান্য মডেল
settings-no-fable-on-pro = Pro প্ল্যানের ওয়ার্কিং সার্ভারে Fable ব্যবহার করা যায় না। Fable ডিফল্ট মডেল হলেও সেখানে Claude Code-এর ডিফল্ট মডেল দিয়ে সেশন শুরু হয়।
settings-no-models-yet = কোনো { $agent } সেশন খুললে { $agent }-এর মডেলের তালিকা থেকে এখানে বেছে নিতে পারবেন।

settings-claude-effort-own = ওয়ার্কিং সার্ভারের Claude Code-এ যা সেট করা আছে (effortLevel), তা দিয়েই শুরু হয়।
settings-agent-effort-own = { $agent }-এ যা সেট করা আছে, তা দিয়েই শুরু হয়।
settings-model-without-effort = { $model }-এর কোনো Effort নেই।
settings-effort-none = ভাবনা ছাড়া
settings-effort-none-note = না ভেবেই উত্তর দেয়
settings-effort-minimal-note = প্রায় না ভেবেই উত্তর দেয়
settings-effort-ultra-note = সবচেয়ে বেশি সময় ভাবে ও নিজেই কাজ ভাগ করে নেয়

settings-default-model-gone = ডিফল্ট মডেল “{ $model }” কোনো ওয়ার্কিং সার্ভারেই { $agent }-এর তালিকায় নেই। এর বদলে { $agent }-এর নিজের ডিফল্ট মডেল দিয়ে সেশন শুরু হয়।
settings-default-effort-without = { $model }-এর কোনো Effort নেই। ডিফল্ট Effort “{ $effort }” ছাড়াই সেশন শুরু হয়।
settings-default-effort-near = { $model }-এ ডিফল্ট Effort “{ $effort }” নেই। এর সবচেয়ে কাছের Effort দিয়ে সেশন শুরু হয়।
settings-default-effort-not-on-model = ডিফল্ট Effort “{ $effort }” { $model }-এর সঙ্গে ব্যবহার করা যায় না। এর বদলে { $agent }-এর নিজের ডিফল্ট Effort দিয়ে সেশন শুরু হয়।
settings-default-effort-not-on-any = ডিফল্ট Effort “{ $effort }” { $agent }-এর কোনো মডেলের সঙ্গেই ব্যবহার করা যায় না। এর বদলে { $agent }-এর নিজের ডিফল্ট Effort দিয়ে সেশন শুরু হয়।

## サイドバー

settings-sidebar = সাইডবার
settings-sidebar-value-no-headings = worktree-র শিরোনাম নেই
settings-sidebar-value-headings = worktree-র { $count }টি শিরোনাম
settings-sidebar-value-items = { $count }টি আইটেম · { $hidden }টি লুকানো
settings-sidebar-words = worktree-র শিরোনাম নিজের স্ট্যাটাস সাইডবারের আইটেম ক্রম বদলান আরও টুল শুরুর ক্রমে ফেরান

settings-item-look = সাইডবারের আইটেম কীভাবে দেখাবে
settings-item-look-description = সাইডবারের উপরের দিকে “হোম” থেকে “সেটিংস” পর্যন্ত আইটেমগুলো যেভাবে দেখায়। এই সেটিংস শুধু এই ডিভাইসের জন্য।
settings-item-look-names = নামসহ
settings-item-look-standard = (ডিফল্ট)
settings-item-look-tiles = শুধু আইকন
settings-item-look-not-saved = সাইডবারের আইটেম কীভাবে দেখাবে তা সেভ করা যায়নি। { $error }
settings-item-look-words = সাইডবারের আইটেম কীভাবে দেখাবে নামসহ শুধু আইকন টাইল

settings-items = সাইডবারের আইটেম
settings-items-description = ক্রম বদলাতে টেনে আনুন বা ↑↓ ব্যবহার করুন। প্লাগইনের যোগ করা আইটেম বন্ধ করলে সেটি সাইডবার থেকে লুকানো হয়; তারপরও “সেটিংস”-এর উপরের “আরও টুল” থেকে খুলতে পারবেন। সব ডিভাইসে একই।
settings-items-reset = শুরুর ক্রমে ফেরান
settings-items-drag = ক্রম বদলাতে টেনে আনুন
settings-items-show = সাইডবারে { $item } দেখান
settings-items-of-gasho = Gasho-র অংশ
settings-items-of-plugin = { $plugin } প্লাগইন
settings-items-of-plugin-hidden = { $plugin } প্লাগইন · “আরও টুল”-এ আছে
settings-items-more = আরও টুল
settings-items-more-holds = { $count }টি লুকানো আইটেম আছে। সবসময় “সেটিংস”-এর উপরে থাকে
settings-items-more-empty = শুধু কোনো আইটেম লুকানো থাকলে দেখা যায়
settings-items-last = সবসময় শেষে থাকে

settings-headings = worktree-র শিরোনাম
settings-headings-description = সাইডবারে worktree “নিজের স্ট্যাটাস” অনুযায়ী গ্রুপ করলে এই শিরোনামগুলো ব্যবহার হয়। এগুলো এই ক্রমে দেখতে সাইডবারে worktree-র তালিকার ▤ মেনু খুলে “নিজের স্ট্যাটাস” অনুযায়ী গ্রুপ করুন। কোনো worktree টেনে শিরোনামের উপর ছাড়লে সেটি ওই শিরোনামের নিচে চলে যায়। যেসব worktree কোনো শিরোনামে রাখা হয়নি বা যেগুলোর শিরোনাম মুছে ফেলা হয়েছে, সেগুলো শেষে “অন্যান্য”-এর নিচে থাকে। শিরোনাম ও তার নিচের worktree সব ডিভাইসে একই।
settings-headings-count = { $count }টি শিরোনাম
settings-headings-none = এখনও কোনো শিরোনাম নেই। সব worktree “অন্যান্য”-এর নিচে থাকে।
settings-headings-add = শিরোনাম যোগ করুন
settings-headings-delete = মুছুন
settings-headings-too-long = শিরোনামের নাম সর্বোচ্চ { $max } অক্ষরের হতে পারে।
settings-move-up = উপরে সরান
settings-move-down = নিচে সরান

## プラグイン

settings-plugins = প্লাগইন
settings-plugins-words = প্লাগইনের সেটিংস
settings-orchestration-words = অর্কেস্ট্রেটর প্রতিটি ভূমিকার মডেল বিকল্প Effort ভূমিকা যোগ করুন ব্যবহারের সীমা শেষ হতে চললে মডেলের দক্ষতা ডিফল্টে ফেরান

## バージョン

settings-versions = ভার্সন
settings-versions-words = ভার্সন সংস্করণ gasho-hub gasho-daemon gasho-gpui প্লাগইন API কপি আপডেট
settings-versions-hub = Gasho সার্ভার (gasho-hub)
settings-versions-build = অ্যাপের বিল্ড
settings-versions-plugin-api = প্লাগইন API
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = প্লাগইন API { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = ভার্সন কপি করুন
settings-versions-copied = কপি হয়েছে
settings-versions-update = { $version }-এ আপডেট করুন
settings-versions-newer = { $version } প্রকাশিত হয়েছে
settings-versions-open-updates = “ডিভাইস” স্ক্রিনে আপডেটগুলো খুলুন

## ログ

settings-logs = লগ
settings-logs-words = রান লগ রেকর্ড ত্রুটি সতর্কতা এক্সপোর্ট
settings-logs-source = যার লগ দেখা হবে
settings-logs-level = লেভেল
settings-logs-level-all = সব লেভেল
settings-logs-level-info = তথ্য ও তার উপরে
settings-logs-level-warn = সতর্কতা ও তার উপরে
settings-logs-level-error = শুধু ত্রুটি
settings-logs-since = প্রথম দিন
settings-logs-since-all = শুরু থেকে
settings-logs-since-day = শুরু: { $day }
settings-logs-until = শেষ দিন
settings-logs-until-all = সর্বশেষ পর্যন্ত
settings-logs-until-day = শেষ: { $day }
settings-logs-search = শব্দ দিয়ে ফিল্টার করুন
settings-logs-refresh = রিফ্রেশ করুন
settings-logs-export = এক্সপোর্ট করুন
settings-logs-offline = সংযোগ নেই বলে লগ পড়া যাচ্ছে না।
settings-logs-outdated = লগ পড়তে আপডেট করুন: { $programs }
settings-logs-off = লগ না রাখার সেটিং চালু আছে।
settings-logs-unreadable = লগ পড়া যায়নি।
settings-logs-no-answer = কোনো উত্তর আসেনি।
settings-logs-none = মিলে যাওয়া কোনো লাইন নেই।
settings-logs-empty = এখনও কোনো লগ নেই।
settings-logs-end = এর চেয়ে পুরোনো লগ নেই।
settings-logs-searched = এ পর্যন্ত মিলে যাওয়া কোনো লাইন নেই।
settings-logs-search-on = আরও খুঁজুন
settings-logs-skipped = যত লাইন পড়া যায়নি: { $count }
settings-logs-saved = সেভ হয়েছে: { $file }
settings-logs-not-saved = সেভ করা যায়নি: { $error }

## モニタ

settings-monitor = মনিটর
settings-monitor-words = হার্ডওয়্যার মনিটর CPU GPU মেমোরি ডিস্ক নেটওয়ার্ক লোড ব্যবহার
settings-monitor-every = প্রতি 2 সেকেন্ডে আপডেট হয়
settings-monitor-outdated = এটি দেখতে gasho-daemon ও Gasho সার্ভার আপডেট করুন।
settings-monitor-outdated-direct = এটি দেখতে gasho-daemon আপডেট করুন।
settings-monitor-behind = উইন্ডোটি পেছনে থাকা অবস্থায় আপডেট থামানো থাকে।
settings-monitor-stopped = আপডেট থেমে গেছে।
settings-monitor-cores = { $count }টি কোর
settings-monitor-load = লোড { $load }
settings-monitor-disk = ডিস্ক
settings-monitor-network = নেটওয়ার্ক
settings-monitor-read = পড়া { $speed }
settings-monitor-written = লেখা { $speed }
settings-monitor-received = গ্রহণ { $speed }
settings-monitor-sent = প্রেরণ { $speed }
settings-monitor-speed = { $amount }/সে.
settings-monitor-highest = সর্বোচ্চ { $speed }
settings-monitor-graph = গত 5 মিনিট: { $values }
settings-monitor-range = { $low } থেকে { $high }
settings-monitor-gpus-unreadable = GPU-এর মান পড়া যাচ্ছে না
settings-monitor-no-gpu = কোনো GPU নেই
settings-monitor-gpu-driver = nvidia-smi ব্যবহার করা যাচ্ছে না, তাই ব্যবহারের হার পড়া যাচ্ছে না
settings-monitor-gpu-permission = অনুমতি নেই, তাই ব্যবহারের হার পড়া যাচ্ছে না
settings-monitor-gpu-unsupported = এই GPU-এর ব্যবহারের হার পড়া যায় না
settings-monitor-unreadable = পড়া যাচ্ছে না
settings-monitor-disk-space-unreadable = ব্যবহৃত জায়গা পড়া যাচ্ছে না
settings-monitor-disk-speed-unreadable = পড়া ও লেখার গতি পড়া যাচ্ছে না

## Errors

settings-file-missing = সেটিংস ফাইলটি পাওয়া যায়নি।
settings-not-saved = সেভ করা যায়নি: { $error }
settings-refused = Gasho সার্ভার প্রত্যাখ্যান করেছে।
settings-no-answer = কোনো উত্তর আসেনি।
