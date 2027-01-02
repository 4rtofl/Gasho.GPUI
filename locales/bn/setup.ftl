# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The server setup.

## The first page, and the one to choose how to set Gasho up on

setup-start = শুরু করুন
setup-method = সেটআপের পদ্ধতি
setup-method-note = সার্ভার সেটআপ যেকোনো সময় করা যায়।
setup-quick = দ্রুত সেটআপ
setup-quick-note-mac = এই Mac-এ Gasho সেটআপ করে।
setup-quick-note-pc = এই PC-তে Gasho সেটআপ করে।
setup-servers = সার্ভার সেটআপ
setup-servers-note = SSH দিয়ে আপনার সার্ভারে সংযোগ করে সেখানে Gasho সেটআপ করে।
setup-have-server = আগে থেকেই Gasho সার্ভার আছে?
setup-daemon-stopped = Daemon বন্ধ আছে
setup-daemon-not-ready = Daemon প্রস্তুত করা যায়নি।
setup-back = সেটআপে ফিরে যান

## The machines

setup-step-machines = মেশিন
setup-step-software = অন্যান্য সফটওয়্যার
setup-machines-title = এজেন্ট চালানোর মেশিন
setup-machines-note = যেসব মেশিনে এজেন্ট কাজ করবে, সেগুলো SSH দিয়ে যোগ করুন।
setup-machines-none = আগে সংযোগ করা কোনো মেশিন পাওয়া যায়নি।
setup-machine-add = মেশিন যোগ করুন
setup-os-unknown = OS অজানা
setup-connecting = সংযোগ করা হচ্ছে
setup-ssh-unreachable = { $host }-এর সঙ্গে সংযোগ করা যাচ্ছে না। ঠিকানা এবং সেখানে SSH সার্ভার চলছে কি না দেখুন।
setup-next = এগিয়ে যান

## Adding a machine

setup-add-title = মেশিন যোগ করুন
setup-add-name = প্রদর্শিত নাম
setup-add-host = হোস্টের নাম
setup-add-more = উন্নত সেটিংস
setup-add-port = পোর্ট (ঐচ্ছিক)
setup-add = যোগ করুন
setup-add-required = প্রদর্শিত নাম ও হোস্টের নাম লিখুন।
setup-port-invalid = 1 থেকে 65535-এর মধ্যে একটি পোর্ট নম্বর লিখুন।
setup-add-already = { $host } আগেই যোগ করা হয়েছে।

## Editing how a machine is connected to

setup-edit = সংযোগের তথ্য বদলান
setup-edit-user = ব্যবহারকারীর নাম
setup-edit-address = মেশিনের ঠিকানা
setup-edit-port = পোর্ট
setup-edit-rejoins = সেভ করলে নতুন তথ্য দিয়ে আবার সংযোগ করা হবে।
setup-edit-required = ব্যবহারকারীর নাম ও মেশিনের ঠিকানা লিখুন।
setup-edit-listed = { $host } আগে থেকেই তালিকায় আছে।

## Connecting to a machine

setup-connect-title = মেশিনে সংযোগ করুন
setup-ssh-going = SSH দিয়ে সংযোগ করা হচ্ছে…
setup-trust = এই মেশিনে প্রথমবার সংযোগ করা হচ্ছে। এর ফিঙ্গারপ্রিন্ট মিলিয়ে দেখুন। সংযোগ চালিয়ে যাবেন?
setup-trust-yes = হ্যাঁ
setup-trust-no = না
setup-checking = যাচাই হচ্ছে
setup-print-write = ফিঙ্গারপ্রিন্ট লিখুন
setup-print-label = মেশিনে পাওয়া ফিঙ্গারপ্রিন্ট
setup-print-match = মিলিয়ে সংযোগ করুন
setup-print-required = ফিঙ্গারপ্রিন্ট লিখুন।
setup-print-differs = ফিঙ্গারপ্রিন্ট মিলছে না।
setup-password = পাসওয়ার্ড
setup-connect = সংযোগ করুন
setup-password-required = পাসওয়ার্ড লিখুন।
setup-password-wrong = পাসওয়ার্ড ভুল। আবার লিখুন।
setup-refused = SSH কী দিয়ে সংযোগ করা যায়নি, আর মেশিনটি পাসওয়ার্ড দিয়ে সংযোগের অনুমতি দেয় না।
setup-refused-mac = এই Mac-এর পাবলিক কী মেশিনে নিবন্ধন করে আবার সংযোগ করুন।
setup-refused-pc = এই PC-র পাবলিক কী মেশিনে নিবন্ধন করে আবার সংযোগ করুন।

## What is to be installed, before it is

setup-confirm-title = ইনস্টল নিশ্চিত করুন
setup-confirm-daemon = যেসব মেশিনে Daemon ইনস্টল হবে
setup-confirm-daemon-note = Daemon সব সময় চালু থাকা একটি অ্যাপ, যার মাধ্যমে Gasho এজেন্ট নিয়ন্ত্রণ করে।
setup-confirm-windows = Windows মেশিনে SSH দিয়ে Daemon ইনস্টল করা যায় না।
setup-relay = রিলে সার্ভার
setup-relay-note = Gasho-র একটি রিলে সার্ভার দরকার, যা সব Daemon-কে একসঙ্গে যুক্ত করে।
setup-relay-windows = Windows মেশিনে রিলে সার্ভার নিজে ইনস্টল করতে হয়। বেছে নেওয়া মেশিনে এই ফাইলটি খুলুন। অন্য মেশিন থেকে সংযোগের জন্য সেই মেশিনের Windows ফায়ারওয়ালে TCP পোর্ট 7742 অনুমোদন করুন।
setup-relay-windows-off = { $machine }-এ রিলে সার্ভার চলছে না। ডাউনলোড করা ফাইলটি সেই মেশিনে খুলে আবার চেষ্টা করুন।
setup-relay-best = প্রস্তাবিত
setup-relay-find = মেশিন খুঁজুন
setup-relay-none = কোনো মেশিন পাওয়া যায়নি।
setup-install = ইনস্টল করুন
setup-terminal-run = { $machine }-এর টার্মিনালে এই কমান্ডটি চালান।

## The agents, Git and the GitHub CLI

setup-software-title = অন্যান্য সফটওয়্যার ইনস্টল করুন
setup-software-none = Claude Code, Codex, Antigravity ও Qwen Code-এর মধ্যে অন্তত একটি দরকার।
setup-install-all = সবগুলোতে ইনস্টল করুন
setup-login = লগ ইন করুন
setup-git-set = সেট করুন
setup-choose-machine = { $product }-এর জন্য মেশিন বেছে নিন
setup-do-install = { $machine }-এ ইনস্টল করুন
setup-do-login = { $machine }-এ লগ ইন করুন
setup-do-git = { $machine }-এ সেট করুন
setup-waiting = অপেক্ষায়
setup-installing = ইনস্টল হচ্ছে
setup-failed = ব্যর্থ
setup-logged-in = লগ ইন করা আছে
setup-git-done = সেট করা আছে
setup-optional = ঐচ্ছিক
setup-left = { $count }টি মেশিন বাকি
setup-installing-on = { $machines }-এ ইনস্টল হচ্ছে
setup-core-installing = রিলে সার্ভার ও Daemon ইনস্টল হচ্ছে
setup-not-installed = { $machine }-এ ইনস্টল করা যায়নি: { $product }
setup-relay-unreachable = { $host }-এর সঙ্গে সংযোগ করা যাচ্ছে না। ঠিকানা এবং রিলে সার্ভার চলছে কি না দেখুন।
setup-relay-shut-out = { $host }-এর রিলে সার্ভার Tailscale থেকে সংযোগ গ্রহণ করে না। ওই মেশিনের ~/.config/gasho/hub.env ফাইলে GASHO_ALLOW_NETS=lan,tailscale লিখে gasho-hub আবার চালু করুন।
setup-relay-another = { $server } আপনার বেছে নেওয়া রিলে সার্ভার নয়। ঠিকানা দেখুন।
setup-daemon-left = { $machine }-এ Daemon-এর নিবন্ধন বাতিল করা যায়নি। সেখানকার টার্মিনালে Daemon বন্ধ করুন।
setup-open = Gasho খুলুন
setup-quick-title-mac = এই Mac-এ Gasho
setup-quick-title-pc = এই PC-তে Gasho
setup-quick-installing-mac = এই Mac-এ ইনস্টল হচ্ছে
setup-quick-installing-pc = এই PC-তে ইনস্টল হচ্ছে
setup-quick-agent = একটি এজেন্ট ইনস্টল করুন
setup-quick-failed = { $count ->
    [one] { $count }টি ইনস্টল করা যায়নি
   *[other] { $count }টি ইনস্টল করা যায়নি
}

## The terms agreed to before a product is installed

setup-terms-title = { $product } ইনস্টল করুন
setup-terms-note = ইনস্টল করলে ধরা হবে আপনি এই শর্তগুলোতে সম্মত।
setup-terms-on = যেখানে ইনস্টল হবে: { $machines }
setup-terms-use = ব্যবহারের শর্তাবলি
setup-terms-commercial = বাণিজ্যিক শর্তাবলি
setup-terms-consumer = ভোক্তা শর্তাবলি
setup-terms-open = { $terms } খুলুন ({ $maker })
setup-agree = সম্মত হয়ে ইনস্টল করুন

## Logging in, and Git

setup-login-title = { $machine }-এ { $product }-এ লগ ইন করুন
setup-quick-login = { $product }-এ লগ ইন করুন
setup-login-next = এরপর { $machines }-এ লগ ইন করতে হবে।
setup-git-title = Git সেট করুন
setup-git-note = এই নাম ও ইমেইল ঠিকানা আপনার কমিটে লেখা থাকে।
setup-git-on = মেশিন: { $machines }
setup-git-name = নাম
setup-git-email = ইমেইল ঠিকানা
setup-git-required = নাম ও ইমেইল ঠিকানা লিখুন।
setup-git-email-invalid = ইমেইল ঠিকানার ফরম্যাট ঠিক আছে কি না দেখুন।

## The server the person has already

setup-hub-title = রিলে সার্ভারে সংযোগ করুন
setup-hub-address = রিলে সার্ভারের ঠিকানা
setup-hub-required = রিলে সার্ভারের ঠিকানা লিখুন।
setup-hub-invalid = ঠিকানার ফরম্যাট ঠিক আছে কি না দেখুন।
