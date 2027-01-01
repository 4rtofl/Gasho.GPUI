# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session }-এর কাজ শেষ হয়েছে
app-notification-error = { $session } ত্রুটির কারণে থেমে গেছে
app-notification-question = { $session } আপনাকে একটি প্রশ্ন করেছে
app-notification-plan = { $session } পরিকল্পনায় আপনার অনুমোদনের অপেক্ষায় আছে
app-notification-permission = { $session } আপনার অনুমতির অপেক্ষায় আছে
app-notification-idle = { $session } ইনপুটের জন্য তৈরি
app-notice-done = জবাব শেষ হয়েছে
app-notice-permission = আপনার অপেক্ষায় আছে
app-notice-idle = ইনপুটের জন্য তৈরি
app-notice-error = ত্রুটির কারণে থেমে গেছে
app-notification-open = খুলুন

## Before the connection (src/ui/auth.rs)

app-connecting = Gasho সার্ভারের সঙ্গে সংযোগ করা হচ্ছে…
app-connect-failed = Gasho সার্ভারের সঙ্গে সংযোগ করা যাচ্ছে না
app-connect-failed-note = নিজে থেকেই আবার চেষ্টা করা হচ্ছে। URL বদলে থাকলে “আবার সংযোগ করুন” চাপুন।
app-server-url = সার্ভারের URL
app-reconnect = আবার সংযোগ করুন
app-register-again = আবার নিবন্ধন করুন
app-register-title = এই ডিভাইস নিবন্ধন করুন
app-register-note = Gasho ব্যবহার করতে নিবন্ধন কোড দিয়ে এই ডিভাইস নিবন্ধন করুন।
app-registration-code = নিবন্ধন কোড
app-device-name = এই ডিভাইসের নাম
app-code-how = নিচের যেকোনো একটি উপায়ে নিবন্ধন কোড নিন। কোডটি 10 মিনিটের মধ্যে একবার ব্যবহার করা যায়।
app-code-by-command = Gasho সার্ভারে { $command } চালান
app-code-by-device = নিবন্ধিত কোনো ডিভাইসে Gasho-র “ডিভাইস” স্ক্রিন খুলুন
app-connects-to = সার্ভার: { $url }
app-change-server = বদলান

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Gasho সার্ভার (gasho-hub) এই অ্যাপের চেয়ে পুরোনো, তাই কিছু জিনিস ঠিকমতো কাজ করবে না। “ডিভাইস” স্ক্রিন থেকে Gasho সার্ভার আপডেট করুন।
app-outdated = GPUI অ্যাপটি (gasho-gpui) Gasho সার্ভারের চেয়ে পুরোনো, তাই কিছু জিনিস ঠিকমতো কাজ করবে না। GPUI অ্যাপটি আপডেট করুন।
app-open-devices = “ডিভাইস” খুলুন
app-open-releases = GPUI অ্যাপের রিলিজ খুলুন
app-list-unread-newer = Gasho সার্ভার (gasho-hub) থেকে আসা নতুন তালিকা পড়া যায়নি। এখানে আগের তালিকাটি দেখানো হচ্ছে, তাই এর কিছু তথ্য পুরোনো।
app-list-unread-first = Gasho সার্ভার (gasho-hub) থেকে আসা তালিকা পড়া যায়নি, তাই ওয়ার্কিং সার্ভার ও সেশন দেখানো যাচ্ছে না।
app-list-unread-update = { $told } GPUI অ্যাপ ও Gasho সার্ভার সবচেয়ে নতুন ভার্সনে আপডেট করুন।
app-list-unread = তালিকা পড়া যায়নি।

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = { $version } পাওয়া যাচ্ছে। যেভাবে ইনস্টল করেছিলেন সেভাবেই আপডেট করুন।
app-update-by-package = { $version } পাওয়া যাচ্ছে। এই কমান্ড চালিয়ে আপডেট করুন।
app-update-move-app = { $version } পাওয়া যাচ্ছে। এখান থেকে আপডেট করতে { $app }.app ফাইলটি Applications ফোল্ডারে সরিয়ে আবার খুলুন।
app-update-downloading = { $version } ডাউনলোড হচ্ছে ({ $percent }%)
app-update-checking = { $version } যাচাই করা হচ্ছে…
app-update-ready = { $version } তৈরি। অ্যাপটি আবার খুললে, যে লেখা এখনও পাঠাননি তা হারিয়ে যাবে।
app-update-ready-unsaved = { $version } তৈরি। অ্যাপটি আবার খুললে, যে লেখা এখনও পাঠাননি ও ফাইলের যেসব পরিবর্তন সেভ করেননি, সেগুলো হারিয়ে যাবে।
app-update-leave = আবার খুলুন
app-update-leaving = { $version } দিয়ে আবার খোলা হচ্ছে…
app-update-failed = { $version }-এ আপডেট করা যায়নি। { $why }।
app-update-again = আবার চেষ্টা করুন
app-update-open-release = রিলিজ খুলুন
app-update-did-not-start = { $version } চালু হয়নি, তাই অ্যাপটি { $this }-এ ফিরে গেছে।
app-update-not-put = অ্যাপটি { $version } দিয়ে বদলানো যায়নি, তাই { $this } দিয়েই আবার খোলা হয়েছে।

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = হোম
app-worktree-not-listed = এই worktree সাইডবারে নেই।
app-worktree-empty = এই worktree-তে কোনো সেশন নেই। ট্যাবের ডানদিকের + দিয়ে নতুন সেশন শুরু করুন, অথবা বাঁদিকের ইতিহাস থেকে আগের কোনো কথোপকথন আবার খুলুন।
app-worktree-empty-without-tabs = এই worktree-তে কোনো সেশন নেই। নতুন সেশন শুরু করুন, অথবা উপরের সারির বাঁদিকের ইতিহাস থেকে আগের কোনো কথোপকথন আবার খুলুন।
app-worktree-of-registered = এটি আপনার যোগ করা একটি রিপোজিটরির worktree, তাই Git-এর তালিকায় যতদিন থাকবে, সাইডবারেও থাকবে।
app-worktree-of-registered-named = এটি আপনার যোগ করা একটি রিপোজিটরির ({ $repo }) worktree, তাই Git-এর তালিকায় যতদিন থাকবে, সাইডবারেও থাকবে।
app-worktree-forget = সাইডবার থেকে সরান
app-session-starting = সেশন শুরু হচ্ছে। একটু পরেই এটি দেখা যাবে।
app-session-not-gasho = এই সেশনটি Gasho থেকে শুরু করা হয়নি, তাই দেখানো হচ্ছে না।
app-session-missing = সেশনটি খুঁজে পাওয়া যাচ্ছে না। এটি শেষ হয়ে গেছে, অথবা এই ওয়ার্কিং সার্ভারের gasho-daemon সংযুক্ত নেই।
app-session-missing-on = সেশনটি খুঁজে পাওয়া যাচ্ছে না। এটি শেষ হয়ে গেছে, অথবা { $server }-এর gasho-daemon সংযুক্ত নেই।

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = worktree, সেশন ও অ্যাকশন খুঁজুন
app-palette-none = “{ $query }”-এর সঙ্গে কিছু মেলেনি
app-palette-move = উপরে-নিচে যান
app-palette-run = চালান
app-palette-toggle = খুলুন বা বন্ধ করুন
app-palette-actions = অ্যাকশন
app-palette-pages = পেজ
app-palette-worktrees = worktree
app-palette-sessions = সেশন
app-palette-open-sidebar = সাইডবার খুলুন
app-palette-fold-sidebar = সাইডবার গুটিয়ে রাখুন
app-palette-next = পরের worktree-তে যান
app-palette-no-next = এটি সাইডবারের শেষ worktree।
app-palette-previous = আগের worktree-তে যান
app-palette-no-previous = এটি সাইডবারের প্রথম worktree।
app-palette-next-session = পরের সেশনে যান
app-palette-no-next-session = এটি সাইডবারের শেষ সেশন।
app-palette-previous-session = আগের সেশনে যান
app-palette-no-previous-session = এটি সাইডবারের প্রথম সেশন।
app-palette-delete-session = খোলা সেশনটি মুছুন…
app-palette-no-session = কোনো সেশন খোলা থাকলে ব্যবহার করা যায়।
app-palette-new-session = নতুন সেশন…
app-palette-repos = রিপোজিটরি যোগ করুন বা সরান…
app-palette-clone = রিপোজিটরি ক্লোন করুন…
app-palette-settings = সেটিংস
app-palette-accounts = অ্যাকাউন্ট
app-palette-branch = ব্রাঞ্চ { $branch }
app-palette-folder = ফোল্ডার { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = নতুন শিরোনামের নাম
app-heading-name = শিরোনামের নাম
app-filter-conversations = প্রম্পট বা প্রথম লাইন দিয়ে ফিল্টার করুন
app-search-settings = সেটিংস খুঁজুন
app-login-code = কোড
app-api-name = যেমন: কোম্পানির ইনফারেন্স সার্ভার
app-reaction-name = যেমন: epic-review
app-folder-name = যেমন: my-workspace
app-clone-repo = owner/name বা GitHub URL
app-clone-folder = খালি রাখলে রিপোজিটরির নাম
app-other-answer = অন্য কিছু (নিজের ভাষায় উত্তর দিন)
app-plan-feedback = কী বদলাতে হবে লিখুন, Claude আবার পরিকল্পনা করবে
app-screen-feedback = কেন নয়, বা এর বদলে কী করতে হবে, { $agent }-কে জানান (ঐচ্ছিক)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = এটি ব্যবহার করতে { $server }-এর ~/.qwen/-এ একটি মডেল ও API কী সেট করুন।
app-agent-needs-login = এটি ব্যবহার করতে { $server }-এ { $command } চালান।
app-agent-not-checked = { $server }-এ { $agent }-এর অবস্থা যাচাই করা যাচ্ছে না।
app-launch-tip = { $action }: { $agent } (এজেন্ট বেছে নিতে ডান-ক্লিক করুন বা চেপে ধরে রাখুন)
app-folder-missing = একটি ফোল্ডার লিখুন।
app-launched = শুরু হয়েছে
app-launched-warning = শুরু হয়েছে ({ $warning })
app-not-launched = শুরু করা যায়নি।
app-not-launched-in = “{ $worktree }”-এ নতুন সেশন: { $why }
app-unknown-reason = কারণ অজানা
app-register-folder-in-panel = সাইডবারের “রিপোজিটরি যোগ করুন” থেকে এই ফোল্ডারটি যোগ করতে পারবেন।
app-register-folder-in-menu = ফিল্টার মেনুর “রিপোজিটরি যোগ করুন বা সরান…” থেকে এই ফোল্ডারটি যোগ করতে পারবেন।

## The open session (src/ui/mod.rs)

app-send-failed = পাঠানো যায়নি
app-not-sent = পাঠানো যায়নি।
app-task-not-stopped = থামানো যায়নি।
app-not-answered = উত্তর পাঠানো যায়নি।
app-cancel-failed = বাতিল করা যায়নি।
app-background-not-kept = ব্যাকগ্রাউন্ডের তালিকা খোলা না বন্ধ, তা সেভ করা যায়নি। { $error }
app-skills-outdated = এই ওয়ার্কিং সার্ভারের gasho-daemon পুরোনো, তাই স্কিলের পরামর্শ দেখানো যায় না। gasho-daemon আপডেট করুন।
app-skills-failed = স্কিল লোড করা যায়নি: { $error }
app-skills-not-loaded = কারণ অজানা
app-skills-loading = স্কিল লোড হচ্ছে…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = এই সেশনে ফাইল অ্যাটাচ করা যায় না।
app-attach-remove = এই সেশনে ফাইল অ্যাটাচ করা যায় না। অ্যাটাচমেন্টগুলো সরান।
app-attach-pick = অ্যাটাচ করার ফাইল বেছে নিন
app-attach-pick-failed = ফাইল বেছে নেওয়ার উইন্ডো খোলা যায়নি: { $error }
app-save-where-failed = সেভ করার ডায়ালগ খোলা যায়নি: { $error }
app-file-saved = সেভ হয়েছে: { $path }
app-file-not-saved = সেভ করা যায়নি: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = আগের কথোপকথন লোড করা যায়নি।
app-history-not-reopened = কথোপকথনটি আবার খোলা যায়নি।

## Told over the page (src/ui/mod.rs)

app-log-out-failed = লগ আউট করা যায়নি: { $error }
app-worktree-not-moved = { $worktrees } অন্য জায়গায় নেওয়া যায়নি ({ $reason })।
app-worktree-not-moved-first = “{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, “{ $worktree }”
app-sidebar-not-kept = সাইডবারের অবস্থা সেভ করা যায়নি। { $error }

## An agent on a working server (src/state.rs)

app-agent-available = ব্যবহার করা যায়
app-agent-logged-out = লগ ইন করা নেই
app-agent-unknown = যাচাই করা যায়নি
app-agy-missing = agy খুঁজে পাওয়া যাচ্ছে না (এটি PATH-এ রাখুন, অথবা GASHO_AGY_BIN-এ এর পাথ দিন)
app-agy-hub-outdated = এটি ব্যবহার করতে Gasho সার্ভার { $version } বা তার পরের ভার্সনে আপডেট করুন

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = খোলা
app-ref-draft = খসড়া
app-ref-done = সম্পন্ন
app-ref-not-planned = পরিকল্পনায় নেই
app-ref-merged = মার্জ করা
app-ref-closed = বন্ধ
app-ref-issue-opened = { $date }-এ এটি খুলেছেন
app-ref-pr-opened = { $date }-এ এটি খুলেছেন
app-ref-pr-merged = · { $date }-এ বন্ধ হয়েছে
app-ref-files = { $count }টি ফাইল
app-ref-no-changes = কোনো পরিবর্তন নেই
app-ref-sub-issues = সাব-ইস্যু { $done }/{ $total }
app-ref-no-sub-issues = কোনো সাব-ইস্যু নেই
app-ref-comments = { $count }টি মন্তব্য
app-ref-closed-on = { $date }-এ বন্ধ হয়েছে
app-ref-missing = #{ $number } খুঁজে পাওয়া যাচ্ছে না
app-ref-failed = GitHub থেকে লোড করা যায়নি
app-ref-gh-logged-out = এই মেশিনের gh-এ লগ ইন করা নেই। এটি দেখতে টার্মিনালে gh auth login চালান।
app-ref-rate-limit = API-র সীমা শেষ হয়ে গেছে। কিছুক্ষণ পরে আবার চেষ্টা করুন।
app-ref-gh-missing = এই মেশিনে gh ইনস্টল করা নেই।

## Small parts

app-resize-tip = প্রস্থ বদলাতে টেনে আনুন (আগের মাপে ফিরতে ডাবল-ক্লিক করুন)
app-undo = আগের অবস্থায় ফেরান
app-badge = { $count }টি সেশন আপনার অপেক্ষায়
app-desktop-comment = { $name }-এর নেটিভ অ্যাপ

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = সেটিংস ফাইলটি কোথায় থাকবে তা ঠিক করা যাচ্ছে না ({ $variable } সেট করুন)
app-config-failed = সেটিংস ফাইল পড়া বা লেখা যাচ্ছে না: { $error }
app-settings-not-kept = সেটিংস সেভ করা যায়নি। { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = এই ডিভাইস নিবন্ধিত নয়।
app-hub-shuts-out = Gasho সার্ভার এই ডিভাইসের নেটওয়ার্ক থেকে সংযোগের অনুমতি দেয় না। সার্ভারের সেটিংস (GASHO_ALLOW_NETS) দেখুন, অথবা https:// দিয়ে শুরু হওয়া URL ব্যবহার করুন।
app-hub-too-old = এই gasho-hub খুব পুরোনো। এর প্রোটোকল { $protocol }, আর এই অ্যাপ { $from }–{ $to } নিয়ে কাজ করে।
app-hub-too-new = এই GPUI অ্যাপ খুব পুরোনো। gasho-hub-এর প্রোটোকল { $protocol }, আর এই অ্যাপ { $from }–{ $to } নিয়ে কাজ করে।
app-hub-url = URL-এর শুরুতে http:// বা https:// থাকতে হবে: { $url }
app-hub-not-there = { $url } Gasho সার্ভার হিসেবে সাড়া দেয় না ({ $why })। { $then }
app-hub-not-where-told = { $url } যে { $hub } দেখিয়েছে, সেটি Gasho সার্ভার হিসেবে সাড়া দেয় না ({ $why })
app-hub-unreachable = Gasho সার্ভারের সঙ্গে সংযোগ করা যাচ্ছে না।
app-hub-status = { $path } থেকে { $status } এসেছে
app-hub-status-alone = Gasho সার্ভার থেকে { $status } এসেছে
app-hub-status-why = Gasho সার্ভার থেকে { $status } এসেছে: { $why }
app-hub-odd-answer = { $path }-এর সাড়া Gasho সার্ভারের সাড়ার মতো নয়
app-hub-not-ok = { $path } থেকে ok: false এসেছে
app-hub-not-json = { $path }-এর সাড়া { "{" }"hub"{ "}" } সহ JSON নয়
app-hub-not-url = { $path }-এর hub কোনো URL নয়: { $value }
app-hub-redirect-not-followed = { $path } অন্য ঠিকানায় রিডাইরেক্ট করে, কিন্তু এই অ্যাপ নিজে থেকে সেখানে সংযোগ করে না। সার্ভার সরিয়ে থাকলে নতুন URL দিয়ে আবার নিবন্ধন করুন।
app-hub-not-followed = { $path } যে { $hub } দেখিয়েছে, এই অ্যাপ নিজে থেকে সেখানে সংযোগ করে না। সার্ভার সরিয়ে থাকলে নতুন URL দিয়ে আবার নিবন্ধন করুন।
app-hub-no-cookie = Gasho সার্ভারের সাড়ায় gasho_device কুকি নেই
app-hub-refused-too-often = অনেকবার চেষ্টা করা হয়েছে। কয়েক মিনিট অপেক্ষা করে কোডটি আবার লিখুন।
app-hub-refused-code = কোডটি ভুল, আগেই ব্যবহার করা হয়েছে বা এর মেয়াদ শেষ হয়ে গেছে।
app-hub-refused = ত্রুটি ({ $status }): { $why }
app-hub-answer-unread = সাড়া পড়া যাচ্ছে না: { $error }
app-hub-file-unread = ফাইলটি পড়া যায়নি ({ $status })
app-hub-file-unread-why = ফাইলটি পড়া যায়নি ({ $status }): { $why }
app-hub-file-cut = পুরো ফাইলটি পড়া যায়নি: { $error }
app-hub-file-cut-or-changed = সংযোগ মাঝপথে বিচ্ছিন্ন হয়েছে, অথবা পড়ার সময় ফাইলটি বদলে গেছে
app-hub-file-size-unknown = ফাইলটি কত বড় তা জানা যায়নি
app-hub-file-refused = ওয়ার্কিং সার্ভার এই ফাইলটি পড়তে পারেনি (403)
app-hub-file-gone = ফাইলটি নেই (মুছে ফেলা হয়েছে বা সরানো হয়েছে)
app-hub-file-offline = ওয়ার্কিং সার্ভার অফলাইনে থাকায় ফাইলটি পড়া যায়নি (503)
app-hub-file-no-answer = ওয়ার্কিং সার্ভার সাড়া দেয়নি (504)
app-hub-file-too-large = ফাইলটি খুব বড় (সীমা: { $limit } MiB)
app-hub-image-failed = ছবিটি পড়া যায়নি: { $error }
app-hub-image-unread = ছবিটি পড়া যায়নি ({ $status })
app-hub-download-failed = ফাইলটি ডাউনলোড করা যায়নি ({ $status })
app-hub-download-failed-why = ফাইলটি ডাউনলোড করা যায়নি ({ $status }): { $why }
app-hub-save-cut = পুরো ফাইলটি সেভ করা যায়নি: { $error }
app-hub-save-not-placed = যেখানে সেভ করার কথা, ফাইলটি সেখানে রাখা যায়নি: { $error }
app-hub-no-temporary = অস্থায়ী ফাইল তৈরি করা যায়নি
app-hub-no-temporary-why = অস্থায়ী ফাইল তৈরি করা যায়নি: { $error }
app-hub-no-connection = gasho-hub-এর সঙ্গে সংযোগ করা যাচ্ছে না: { $error }
app-hub-component-refused = কম্পোনেন্টটি ডাউনলোড করা যায়নি ({ $status })
app-hub-component-refused-why = কম্পোনেন্টটি ডাউনলোড করা যায়নি ({ $status }): { $why }
app-hub-component-failed = কম্পোনেন্টটি ডাউনলোড করা যায়নি: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = আরেকটি আপডেট চলছে। সেটি শেষ হওয়া পর্যন্ত অপেক্ষা করুন।
app-update-unreachable = ডাউনলোড সাইটের সঙ্গে সংযোগ করা যাচ্ছে না: { $error }
app-update-status = ডাউনলোড সাইট থেকে { $status } এসেছে
app-update-answer-unread = ডাউনলোড সাইটের সাড়া পড়া যাচ্ছে না: { $error }
app-update-cut = ডাউনলোড মাঝপথে থেমে গেছে: { $error }
app-update-no-folder = আপডেটের জন্য ফোল্ডার তৈরি করা যাচ্ছে না: { $error }
app-update-no-lock = আপডেটের জন্য লক নেওয়া যাচ্ছে না: { $error }
app-update-not-written = ডাউনলোড করা ফাইল সেভ করা যাচ্ছে না: { $error }
app-update-wrong-size = { $file }-এর সাইজ { $came } B, কিন্তু ডাউনলোড সাইট অনুযায়ী { $told } B হওয়ার কথা
app-update-wrong-sha256 = { $file }-এর SHA-256 ডাউনলোড সাইটে দেওয়া SHA-256-এর সঙ্গে মেলে না
app-update-not-unpacked = { $file } আনপ্যাক করা যাচ্ছে না: { $error }
app-update-bad-path = আর্কাইভে কোনো লিংক আছে, অথবা এমন পাথ আছে যা আর্কাইভের বাইরে যায়: { $path }
app-update-without-app = { $file }-এ এই অ্যাপ নেই
app-update-no-program = আর্কাইভে চালানোর মতো কোনো প্রোগ্রাম নেই
app-update-not-run = নতুন ভার্সন চালানো যাচ্ছে না: { $error }
app-update-run-failed = নতুন ভার্সন চালানো যাচ্ছে না ({ $status })
app-update-says-nothing = নতুন ভার্সনটি কোন অ্যাপের, তা জানাচ্ছে না
app-update-says-unread = নতুন ভার্সনের সাড়া পড়া যাচ্ছে না
app-update-other-app = আর্কাইভে { $told } নয়, { $found } আছে
app-update-not-started = আপডেটের প্রসেস শুরু করা যাচ্ছে না: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = { $url }-এর সঙ্গে সংযোগ করা যাচ্ছে না: { $error }
app-ws-cookie = সেভ করা টোকেনটি কুকিতে রাখা যাচ্ছে না
app-ws-no-wait = WebSocket-এর জন্য অপেক্ষার ব্যবস্থা করা যাচ্ছে না: { $error }
app-ws-no-thread = WebSocket-এর থ্রেড শুরু করা যাচ্ছে না: { $error }
app-ws-handshake = হ্যান্ডশেকের সময় পেরিয়ে গেছে
app-ws-ping = gasho-hub ping-এ সাড়া দিচ্ছে না
app-ws-closed = gasho-hub সংযোগ বন্ধ করে দিয়েছে
app-ws-closed-code = gasho-hub সংযোগ বন্ধ করে দিয়েছে ({ $code })
app-ws-closed-why = gasho-hub সংযোগ বন্ধ করে দিয়েছে ({ $code }: { $reason })
app-ws-cut = gasho-hub-এর সঙ্গে সংযোগ বিচ্ছিন্ন হয়ে গেছে
app-ws-kind = এই ধরনের সংযোগের জন্য অপেক্ষা করা যায় না
app-ws-address = { $host }-এর কোনো ঠিকানা খুঁজে পাওয়া যাচ্ছে না
app-ws-full = gasho-hub বার্তা নিচ্ছে না, তাই পাঠানো যায়নি
app-ws-too-large = বার্তাটি খুব বড়, তাই পাঠানো যায়নি

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = পেজে gashoHost নেই
app-page-version = gashoHost-এর ভার্সন মিলছে না (পেজ: { $page }, এই অ্যাপ: { $app })
app-page-stopped = অ্যাপটি থেমে গেছে: { $error }
app-page-no-reason = পেজ কোনো কারণ জানায়নি
app-page-no-answer = পেজ সাড়া দেয়নি
app-direct-registers-both = এই মেশিনের gasho-daemon-ও একসঙ্গে নিবন্ধিত হবে, আর শিরোনাম ও সেটিংস আগের মতোই থাকবে।
app-direct-back = নিবন্ধন ছাড়াই ব্যবহার করুন
app-direct-moved = এই মেশিনের gasho-daemon একটি Gasho সার্ভারে নিবন্ধিত হয়েছে। আগের জায়গা থেকে চালিয়ে যেতে এই ডিভাইসও নিবন্ধন করুন।
app-direct-not-registered = এই মেশিনের gasho-daemon নিবন্ধন করা যায়নি: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Android অ্যাপ কোনো হোস্ট দেয়নি
