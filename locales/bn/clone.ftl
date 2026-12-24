# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = নতুন সেশন শুরু করুন
clone-launch-note = ওয়ার্কিং সার্ভারে একটি সেশন শুরু করে। Gasho থেকে এতে লিখতে পারবেন।
clone-launch-note-claude = ওয়ার্কিং সার্ভারে { $command } শুরু করে। Gasho থেকে এতে লিখতে পারবেন, অফিশিয়াল অ্যাপ থেকেও ব্যবহার করতে পারবেন।
clone-launch-no-server = সেশন শুরু করার মতো কোনো ওয়ার্কিং সার্ভার নেই। এমন একটি দরকার যেটি সংযুক্ত আছে এবং সেশনের জন্য টার্মিনাল খুলতে পারে (gasho-daemon doctor-এ টার্মিনালের লাইনটি দেখুন)।
clone-launch-server = ওয়ার্কিং সার্ভার
clone-launch-name = নাম (ঐচ্ছিক)
clone-launch-name-claude = নাম (ঐচ্ছিক, অফিশিয়াল অ্যাপেও দেখা যায়)
clone-launch-name-by-codex = খালি রাখলে Codex নাম দেবে
clone-launch-name-by-message = খালি রাখলে প্রথম মেসেজ থেকে
clone-launch-name-example = যেমন: Bobert নিয়ে গবেষণা
clone-launch-agent = এজেন্ট
clone-launch-account-default = { $name } (ডিফল্ট)
clone-launch-other-folder = অন্য ফোল্ডার লিখুন…
clone-launch-folder-example = /home/rg/repos/… (অ্যাবসোলিউট পাথ)
clone-launch-folders-note = তালিকায় Claude Code-এর বিশ্বস্ত ফোল্ডার আর সেগুলোর প্যারেন্ট ফোল্ডার থাকে। কোনো ফোল্ডার এখনও বিশ্বস্ত না হলে, সেখানে সেশন শুরু হওয়ার আগে আপনাকে জিজ্ঞেস করা হবে সেটি বিশ্বাস করবেন কি না।
clone-launch-folders-note-old = তালিকায় Claude Code-এর বিশ্বস্ত ফোল্ডারগুলো থাকে। অন্য ফোল্ডার ব্যবহার করতে টার্মিনালে সেখানে একবার claude শুরু করে ফোল্ডারটি বিশ্বাস করুন।
clone-launch-start = শুরু করুন
clone-launch-starting = শুরু হচ্ছে… (সর্বোচ্চ 30 সেকেন্ড)
clone-launch-started = সেশন শুরু হয়েছে।
clone-launch-open = সেশন খুলুন

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = ফোল্ডার তৈরি ও রিপোজিটরি ক্লোন করতে { $server }-এর gasho-daemon 0.10.0 বা তার পরের ভার্সনে আপডেট করুন।
clone-launch-new-folder = নতুন ফোল্ডার
clone-launch-from-github = GitHub থেকে ক্লোন করুন
clone-launch-new-folder-name = বেছে নেওয়া ফোল্ডারের ভেতরে যে ফোল্ডার তৈরি হবে, তার নাম
clone-launch-make = তৈরি করুন
clone-launch-making = তৈরি হচ্ছে…
clone-launch-made = ফোল্ডারটি তৈরি করে বেছে নেওয়া হয়েছে
clone-launch-not-made = ফোল্ডার তৈরি করা যায়নি।
clone-launch-repo = রিপোজিটরি (owner/name বা GitHub URL)
clone-launch-repo-example = যেমন: owner/repo
clone-launch-clone-name = ফোল্ডারের নাম (ঐচ্ছিক; খালি রাখলে রিপোজিটরির নাম)
clone-launch-clone-name-empty = যে ফোল্ডারে ক্লোন হবে তার নাম লিখুন।
clone-launch-clone-note = { $server }-এর GitHub CLI দিয়ে { $command } চালায়। gh-এ লগ ইন করা থাকতে হবে। বড় রিপোজিটরিতে কয়েক মিনিট লাগে।
clone-launch-clone = ক্লোন করুন
clone-launch-cloning = ক্লোন হচ্ছে…
clone-launch-cloned = { $repo } ক্লোন হয়েছে
clone-launch-pick-made = এই ফোল্ডার ব্যবহার করুন

## Claude Code's question whether to trust the folder

clone-trust-title = এই ফোল্ডারটি এখনও Claude Code-এর বিশ্বস্ত নয়
clone-trust-note = বিশ্বাস করলে Claude Code এই ফোল্ডারের ফাইল পড়তে ও লিখতে পারবে এবং কমান্ড চালাতে পারবে। ফোল্ডারের ভেতরের সেটিংসও ব্যবহার হবে (যেমন .claude/settings.json-এর অনুমতি ও hooks)। শুধু নিজের তৈরি করা জিনিস আর ভালোভাবে চেনা রিপোজিটরি বিশ্বাস করুন। Claude Code আপনার সিদ্ধান্ত মনে রাখবে, আর জিজ্ঞেস করবে না।
clone-trust-warnings = Claude Code-এর সতর্কতা
clone-trust-mcp = ফোল্ডারের .mcp.json-এ MCP সার্ভার থাকলেও Gasho সেগুলো চালু করে না (সেগুলো বন্ধ রেখেই সেশন শুরু হয়)।
clone-trust-start = বিশ্বাস করে শুরু করুন

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = ফোল্ডারের নাম লিখুন।
clone-folder-name-spaces = ফোল্ডারের নামের শুরুতে বা শেষে স্পেস থাকা যাবে না।
clone-folder-name-reserved = এই নাম ব্যবহার করা যাবে না।
clone-folder-name-slash = ফোল্ডারের নামে / ব্যবহার করা যাবে না।
clone-folder-name-control = ফোল্ডারের নামে লাইন ব্রেক বা কন্ট্রোল ক্যারেক্টার ব্যবহার করা যাবে না।
clone-folder-name-dash = নামের শুরুতে “-” থাকা যাবে না।
clone-folder-name-long = ফোল্ডারের নামটি খুব লম্বা।
clone-repo-empty = যে রিপোজিটরি ক্লোন করবেন সেটি লিখুন।
clone-repo-long = রিপোজিটরির নাম বা URL খুব লম্বা।
clone-repo-form = রিপোজিটরি “owner/name” হিসেবে বা এর GitHub URL দিয়ে লিখুন।
clone-parent-empty = যে ফোল্ডারে ক্লোন হবে সেটি লিখুন।
clone-parent-not-absolute = যে ফোল্ডারে ক্লোন হবে তার অ্যাবসোলিউট পাথ লিখুন।

## The clone dialog: its box, and the steps under its list

clone-search-repo = যে রিপোজিটরি ক্লোন হবে (owner/name বা URL)
clone-search-place = ফোল্ডার খুঁজুন, বা / দিয়ে শুরু হওয়া পাথ লিখুন
clone-search-name = ফোল্ডারের নাম
clone-step-repo = রিপোজিটরি
clone-step-place = অবস্থান
clone-step-name = নাম
clone-step-clone = ক্লোন
clone-status-cloning = ক্লোন হচ্ছে
clone-status-registering = সাইডবারে যোগ হচ্ছে
clone-status-done = সম্পন্ন
clone-status-not-registered = যোগ করা যায়নি

## Its list where no working server can clone

clone-no-server = ক্লোন করার মতো কোনো ওয়ার্কিং সার্ভার নেই
clone-no-server-note = gasho-daemon 0.10.0 বা তার পরের ভার্সনের একটি সংযুক্ত ওয়ার্কিং সার্ভার দরকার।
clone-servers = ওয়ার্কিং সার্ভার
clone-server-old = gasho-daemon 0.10.0-এর চেয়ে পুরোনো

## Its list of the repositories

clone-repos-mine = আপনার GitHub রিপোজিটরি
clone-repos-loading = লোড হচ্ছে
clone-repos-matching = মিলে যাওয়া রিপোজিটরি
clone-repos-no-match = কোনো রিপোজিটরি মেলেনি। owner/name বা URL লিখলে সরাসরি সেটিই ক্লোন করা যাবে।
clone-repos-failed = আপনার রিপোজিটরির তালিকা আনা যায়নি
clone-repos-failed-hint = owner/name বা URL লিখলে সরাসরি সেটিই ক্লোন করা যাবে।
clone-repo-typed = আপনি যা লিখেছেন ঠিক সেটিই ক্লোন হবে

## Its list of the folders to clone into

clone-place-typed = আপনার লেখা ফোল্ডার
clone-place-repos = আপনার যোগ করা { $count }টি রিপোজিটরি আছে
clone-place-holder = { $count }টি বিশ্বস্ত ফোল্ডার আছে
clone-place-trusted = Claude Code-এর বিশ্বস্ত
clone-place-no-match = কোনো ফোল্ডার মেলেনি। / দিয়ে শুরু হওয়া পাথ লিখলে সেই ফোল্ডারে ক্লোন করা যাবে।
clone-place-server-offline = অফলাইনে আছে, তাই এখন ক্লোন করা যাবে না
clone-place-server-old = এখন ক্লোন করা যাবে না: gasho-daemon 0.10.0-এর চেয়ে পুরোনো

## Its folder's name

clone-name-at = যেখানে ক্লোন হবে
clone-name-does = { $server }-এ { $repo } ক্লোন হবে
clone-name-taken = এই ফোল্ডারটি আগে থেকেই আছে। অন্য নাম দিন।
clone-name-server-offline = { $server } অফলাইনে আছে, তাই এখন সেখানে ক্লোন করা যাবে না। অন্য অবস্থান বেছে নিন।
clone-name-server-old = { $server }-এর gasho-daemon 0.10.0-এর চেয়ে পুরোনো, তাই এখন সেখানে ক্লোন করা যাবে না। অন্য অবস্থান বেছে নিন।

## The clone as it goes, and how it ended

clone-stage-register = সাইডবারে যোগ করা
clone-stage-wait = বড় রিপোজিটরিতে 10 মিনিট পর্যন্ত লাগতে পারে। শেষ না হওয়া পর্যন্ত এটি বন্ধ করা যাবে না।
clone-done-start = এখানে সেশন শুরু করুন
clone-failed = ক্লোন করা যায়নি
clone-failed-unknown = ক্লোন করা যায়নি।
clone-failed-again = অন্য রিপোজিটরি বেছে নিন
clone-not-registered = ক্লোন হয়েছে, কিন্তু যোগ করা যায়নি
clone-not-registered-unknown = কারণ জানা যায়নি।
clone-not-registered-again = আবার যোগ করার চেষ্টা করুন

## The clone whose end is not known: the connection was lost

clone-lost-cloning = হয়তো ক্লোন হয়নি
clone-lost-cloning-hub = ক্লোন হওয়ার সময় Gasho সার্ভারের সঙ্গে সংযোগ বিচ্ছিন্ন হয়ে গেছে। ওয়ার্কিং সার্ভারে ক্লোন হয়তো এখনও চলছে।
clone-lost-cloning-server = ক্লোন হওয়ার সময় ওয়ার্কিং সার্ভার ও Gasho সার্ভারের মধ্যে সংযোগ বিচ্ছিন্ন হয়ে গেছে। ওয়ার্কিং সার্ভারে ক্লোন হয়তো এখনও চলছে।
clone-lost-cloning-hint = ক্লোন শেষ হলে এই ফোল্ডারটি তৈরি হয়ে যাবে। { $register }
clone-lost-cloning-server-hint = ক্লোন শেষ হলে এই ফোল্ডারটি তৈরি হয়ে যাবে। ওয়ার্কিং সার্ভার আবার সংযুক্ত হওয়া পর্যন্ত অপেক্ষা করুন। { $register }
clone-lost-registering = ক্লোন হয়েছে, কিন্তু হয়তো যোগ হয়নি
clone-lost-registering-hub = যোগ করার সময় Gasho সার্ভারের সঙ্গে সংযোগ বিচ্ছিন্ন হয়ে গেছে।
clone-lost-registering-server = যোগ করার সময় ওয়ার্কিং সার্ভার ও Gasho সার্ভারের মধ্যে সংযোগ বিচ্ছিন্ন হয়ে গেছে।
clone-lost-registering-hint = সাইডবারের তালিকায় নেই? { $register }
clone-lost-registering-server-hint = ওয়ার্কিং সার্ভার আবার সংযুক্ত হওয়ার পরেও সাইডবারের তালিকায় নেই? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = ফোল্ডার তৈরি হয়েছে: { $path }
clone-left-folder-not-made = ফোল্ডার তৈরি করা যায়নি: { $why }
clone-left-cloned = ক্লোন হয়েছে: { $path }
clone-left-not-cloned = ক্লোন করা যায়নি: { $why }
clone-left-needs-trust = ফোল্ডারটি বিশ্বাস করেন কি না, Claude Code তা জানতে চাইছে। উত্তর দিতে সেশনটি আবার শুরু করুন।

## The panel that adds a repository, beside the worktrees' title

clone-add = রিপোজিটরি যোগ করুন
clone-add-search = খুঁজুন, বা / দিয়ে শুরু হওয়া পাথ লিখুন
clone-add-from-github = GitHub থেকে ক্লোন করুন…
clone-add-offered = যেসব রিপোজিটরি যোগ করা যায়
clone-add-typed = আপনার লেখা ফোল্ডার
clone-add-unreadable = যেসব রিপোজিটরি পড়া যাচ্ছে না
clone-add-unregister = সরান
clone-add-done = যোগ হয়েছে
clone-add-start = সেশন শুরু করুন
clone-add-registered = আগেই যোগ করা
clone-add-failed = যোগ করা যায়নি।
clone-add-refused = { $name } যোগ করা: { $why }

## What the panel says in place of repositories

clone-add-no-server = কোনো ওয়ার্কিং সার্ভার নেই।
clone-add-none-connected = কোনো ওয়ার্কিং সার্ভার সংযুক্ত নেই।
clone-add-server-offline = { $server } অফলাইনে আছে। সংযুক্ত হলে রিপোজিটরি যোগ করতে পারবেন।
clone-add-server-old = { $server }-এর gasho-daemon পুরোনো, তাই রিপোজিটরি যোগ করা যায় না। gasho-daemon আপডেট করুন।
clone-add-offers-old = { $server }-এর gasho-daemon পুরোনো, তাই রিপোজিটরির পরামর্শ দেখানো যায় না। পরামর্শ দেখতে gasho-daemon আপডেট করুন।
clone-add-no-match =
    কোনো রিপোজিটরি মেলেনি।
    তালিকায় নেই এমন ফোল্ডার যোগ করতে / দিয়ে শুরু হওয়া পাথ লিখুন।
clone-add-none-trusted =
    Claude Code-এর বিশ্বস্ত ফোল্ডারগুলোতে কোনো Git রিপোজিটরি নেই।
    অন্য ফোল্ডার যোগ করতে / দিয়ে শুরু হওয়া পাথ লিখুন।
clone-add-all-registered =
    পাওয়া সব রিপোজিটরি আগেই যোগ করা হয়েছে।
    অন্য ফোল্ডার যোগ করতে / দিয়ে শুরু হওয়া পাথ লিখুন।

## The sidebar's list while it is empty

clone-add-none-yet = এখনও কোনো রিপোজিটরি নেই।
clone-add-none-shown = দেখানোর মতো কোনো রিপোজিটরি নেই।
