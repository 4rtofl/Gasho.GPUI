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
app-notification-open = খুলুন

## Before the connection (src/ui/auth.rs)

app-connecting = gasho-hub-এর সঙ্গে সংযোগ করা হচ্ছে…
app-connect-failed = gasho-hub-এর সঙ্গে সংযোগ করা যাচ্ছে না
app-connect-failed-note = সার্ভারের URL দেখে নিয়ে আবার সংযোগ করুন।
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

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = হোম
app-worktree-not-listed = এই worktree সাইডবারে নেই।
app-worktree-empty = এই worktree-তে কোনো সেশন নেই। ট্যাবের ডানদিকের + দিয়ে নতুন সেশন শুরু করুন, অথবা বাঁদিকের ইতিহাস থেকে আগের কোনো কথোপকথন আবার খুলুন।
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

app-new-name = নতুন নাম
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
app-no-server-launches = সেশন শুরু করার মতো কোনো ওয়ার্কিং সার্ভার নেই।
app-folder-missing = একটি ফোল্ডার লিখুন।
app-launched = শুরু হয়েছে
app-launched-warning = শুরু হয়েছে ({ $warning })
app-launch-failed = শুরু করা যায়নি
app-launch-failed-why = শুরু করা যায়নি: { $error }
app-not-launched = শুরু করা যায়নি।
app-not-launched-in = “{ $worktree }”-এ নতুন সেশন: { $why }
app-unknown-reason = কারণ অজানা
app-register-folder-in-panel = সাইডবারের “রিপোজিটরি যোগ করুন” থেকে এই ফোল্ডারটি যোগ করতে পারবেন।
app-register-folder-in-menu = ফিল্টার মেনুর “রিপোজিটরি যোগ করুন বা সরান…” থেকে এই ফোল্ডারটি যোগ করতে পারবেন।

## The open session (src/ui/mod.rs)

app-result-lost = ফলাফল আসার আগেই সংযোগ বিচ্ছিন্ন হয়ে গেছে। না পৌঁছে থাকলে আবার পাঠান।
app-refused = gasho-hub এটি গ্রহণ করেনি: { $error }
app-send-failed = পাঠানো যায়নি
app-send-failed-why = পাঠানো যায়নি: { $error }
app-not-sent = পাঠানো যায়নি।
app-sent-unknown = Gasho সার্ভারের সঙ্গে সংযোগ বিচ্ছিন্ন হয়ে গেছে, তাই আপনার প্রম্পটটি হয়তো পাঠানো হয়নি। Claude কাজ করার সময় কোনো প্রম্পট পৌঁছালে, কাজ শেষ হওয়ার পর সেটি কথোপকথনে দেখা যায়। দেখা না গেলে প্রম্পটটি মেসেজ বক্সে ফিরিয়ে এনে আবার পাঠান।
app-sent-unknown-unread = Gasho সার্ভারের সঙ্গে সংযোগ বিচ্ছিন্ন হয়ে গেছে, তাই আপনার প্রম্পটটি হয়তো পাঠানো হয়নি। Claude কাজ করার সময় কোনো প্রম্পট পৌঁছালে, কাজ শেষ হওয়ার পর সেটি কথোপকথনে দেখা যায়। সংযোগ না থাকার সময়ের কথোপকথন লোড করতে উপরে স্ক্রল করুন। সেখানেও না থাকলে প্রম্পটটি মেসেজ বক্সে ফিরিয়ে এনে আবার পাঠান।
app-hub-connection-lost = gasho-hub-এর সঙ্গে সংযোগ বিচ্ছিন্ন হয়ে গেছে।
app-resume-unknown = সংযোগ বিচ্ছিন্ন হয়ে গেছে, তাই সেশনটি হয়তো আবার চালু হয়নি।
app-stopped = থামানো হয়েছে
app-stop-failed = থামানো যায়নি
app-task-not-stopped = থামানো যায়নি।
app-task-stop-failed = থামানো যায়নি
app-not-answered = উত্তর পাঠানো যায়নি।
app-cancel-failed = বাতিল করা যায়নি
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
app-history-read-failed = ইতিহাস লোড করা যায়নি। { $error }
app-history-resume-failed = আবার চালু করা যায়নি। { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = লগ আউট করা যায়নি: { $error }
app-not-marked-read = পঠিত হিসেবে চিহ্নিত করা যায়নি: { $error }
app-worktree-not-moved = “{ $worktree }” অন্য জায়গায় নেওয়া যায়নি ({ $reason })।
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

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = এই ডিভাইসের নিবন্ধন আর বৈধ নয়। আবার নিবন্ধন করুন।
app-hub-too-old = এই gasho-hub খুব পুরোনো। এর প্রোটোকল { $protocol }, আর এই অ্যাপ { $from }–{ $to } নিয়ে কাজ করে।
app-hub-too-new = এই GPUI অ্যাপ খুব পুরোনো। gasho-hub-এর প্রোটোকল { $protocol }, আর এই অ্যাপ { $from }–{ $to } নিয়ে কাজ করে।
app-hub-url = URL-এর শুরুতে http:// বা https:// থাকতে হবে: { $url }
app-hub-not-there = { $url } gasho-hub হিসেবে সাড়া দেয় না ({ $why })। { $then }
app-hub-not-where-told = { $url } যে { $hub } দেখিয়েছে, সেটি gasho-hub হিসেবে সাড়া দেয় না ({ $why })
app-hub-no-answer = সংযোগ করা যাচ্ছে না: { $error }
app-hub-unreachable = gasho-hub-এর সঙ্গে সংযোগ করা যাচ্ছে না: { $error }
app-hub-status = { $what } থেকে { $status } এসেছে
app-hub-status-why = gasho-hub থেকে { $status } এসেছে: { $why }
app-hub-odd-answer = { $path }-এর সাড়া gasho-hub-এর মতো নয়
app-hub-not-ok = { $path } থেকে ok: false এসেছে
app-hub-path-unread = { $path } পড়া যাচ্ছে না: { $error }
app-hub-not-json = { $path }-এর সাড়া { "{" }"hub"{ "}" } সহ JSON নয়
app-hub-not-url = { $path }-এর hub কোনো URL নয়: { $value }
app-hub-no-cookie = gasho-hub-এর সাড়ায় gasho_device কুকি নেই
app-hub-answer-unread = সাড়া পড়া যাচ্ছে না: { $error }
app-hub-file-unread = ফাইলটি পড়া যায়নি ({ $status })
app-hub-file-unread-why = ফাইলটি পড়া যায়নি ({ $status }): { $why }
app-hub-file-cut = পুরো ফাইলটি পড়া যায়নি: { $error }
app-hub-file-too-large = ফাইলটি খুব বড় (সীমা: { $limit } MiB)
app-hub-image-failed = ছবিটি পড়া যায়নি: { $error }
app-hub-image-unread = ছবিটি পড়া যায়নি ({ $status })
app-hub-download-failed = ফাইলটি ডাউনলোড করা যায়নি ({ $status })
app-hub-download-failed-why = ফাইলটি ডাউনলোড করা যায়নি ({ $status }): { $why }
app-hub-save-cut = পুরো ফাইলটি সেভ করা যায়নি: { $error }
app-hub-save-not-placed = যেখানে সেভ করার কথা, ফাইলটি সেখানে রাখা যায়নি: { $error }
app-hub-no-temporary = অস্থায়ী ফাইল তৈরি করা যায়নি
app-hub-no-temporary-why = অস্থায়ী ফাইল তৈরি করা যায়নি: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = { $url }-এর সঙ্গে সংযোগ করা যাচ্ছে না: { $error }
app-ws-cookie = সেভ করা টোকেনটি কুকিতে রাখা যাচ্ছে না
app-ws-no-wait = WebSocket-এর জন্য অপেক্ষার ব্যবস্থা করা যাচ্ছে না: { $error }
app-ws-no-thread = WebSocket-এর থ্রেড শুরু করা যাচ্ছে না: { $error }
app-ws-over = gasho-hub-এর সঙ্গে সংযোগ বন্ধ আছে
app-ws-handshake = হ্যান্ডশেকের সময় পেরিয়ে গেছে
app-ws-ping = gasho-hub ping-এ সাড়া দিচ্ছে না
app-ws-closed = gasho-hub সংযোগ বন্ধ করে দিয়েছে
app-ws-closed-code = gasho-hub সংযোগ বন্ধ করে দিয়েছে ({ $code })
app-ws-closed-why = gasho-hub সংযোগ বন্ধ করে দিয়েছে ({ $code }: { $reason })
app-ws-kind = এই ধরনের সংযোগের জন্য অপেক্ষা করা যায় না
app-ws-address = { $host }-এর কোনো ঠিকানা খুঁজে পাওয়া যাচ্ছে না
