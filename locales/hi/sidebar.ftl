# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = होम
sidebar-devices = डिवाइस
sidebar-devices-update = अपडेट करें
sidebar-plugins = प्लगइन
sidebar-automations = ऑटोमेशन
sidebar-more = अन्य टूल
sidebar-more-plugin = { $name } प्लगइन
sidebar-more-settings = साइडबार कस्टमाइज़ करें
sidebar-settings = सेटिंग
sidebar-accounts = अकाउंट
sidebar-accounts-login = लॉग इन करें
sidebar-mark-updates = { $count } अपडेट उपलब्ध
sidebar-mark-notices = { $count } नोटिफ़िकेशन
sidebar-mark-update = अपडेट उपलब्ध
sidebar-reconnecting = फिर से कनेक्ट हो रहा है…

## The Reactions

sidebar-reactions-none = अभी कोई Reaction नहीं है
sidebar-reactions-unfold = फैलाएँ
sidebar-reactions-fold = समेटें
sidebar-reactions-by-run = हाल में चले पहले
sidebar-reactions-not-run = अभी तक नहीं चला

## The list of worktrees

sidebar-worktrees = Worktree
sidebar-worktrees-of = Worktree · { $repos }
sidebar-clone = रिपॉज़िटरी क्लोन करें
sidebar-order-reset = आखिरी इस्तेमाल का क्रम वापस लाएँ
sidebar-list-not-started = अभी तक शुरू नहीं हुआ
sidebar-list-not-shown = worktree दिखाए जा रहे हैं, क्योंकि { $plugin } की सूची नहीं दिखाई जा सकती (वजह प्लगइन की स्क्रीन पर है)।
sidebar-list-trouble = साइडबार में सेशन की सूची: { $why }
sidebar-worktree-deleting = मिट रहा है
sidebar-worktree-waiting = इंतज़ार
sidebar-worktree-unfold = फैलाएँ
sidebar-worktree-fold = समेटें
sidebar-worktree-branch = ब्रांच { $branch }
sidebar-worktree-folder = फ़ोल्डर { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = रिपॉज़िटरी से फ़िल्टर करें
sidebar-filter-grouping = ग्रुप का आधार
sidebar-filter-flat = कोई ग्रुप नहीं
sidebar-filter-by-repo = रिपॉज़िटरी
sidebar-filter-by-status = काम जारी या निष्क्रिय
sidebar-filter-by-hand = आपके बनाए स्टेटस
sidebar-filter-view = व्यू
sidebar-filter-nest = worktree नेस्ट करें
sidebar-filter-manage = रिपॉज़िटरी जोड़ें या हटाएँ…
sidebar-filter-button = फ़िल्टर और ग्रुप करें
sidebar-filter-button-on = फ़िल्टर और ग्रुप करें ({ $states })
sidebar-filter-on-repos = फ़िल्टर: { $repos }
sidebar-filter-on-grouping = ग्रुप का आधार: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = आपका इंतज़ार
sidebar-group-waiting-tip = ऐसे worktree जिनके किसी सेशन को अनुमति के अनुरोध या सवाल पर आपके जवाब का, या योजना पर आपकी मंज़ूरी का इंतज़ार है
sidebar-group-busy = काम जारी
sidebar-group-busy-tip = ऐसे worktree जिनके किसी सेशन में Claude काम कर रहा है
sidebar-group-idle = निष्क्रिय
sidebar-group-idle-tip = ऐसे worktree जहाँ Claude आपके अगले प्रॉम्प्ट के लिए तैयार है
sidebar-group-offline-tip = ऐसे worktree जिनके सेशन उस वर्किंग सर्वर पर हैं जो कनेक्ट नहीं है
sidebar-group-none = कोई सेशन नहीं
sidebar-group-none-tip = बिना सेशन वाले worktree (जिनके सेशन खत्म हो चुके हैं और जो जोड़ी गई रिपॉज़िटरी के हैं; जो वर्किंग सर्वर कनेक्ट नहीं हैं, उनके worktree भी)
sidebar-group-other = अन्य
sidebar-group-outside = रिपॉज़िटरी के बाहर
sidebar-group-outside-tip = { $machine } · रिपॉज़िटरी के बाहर के फ़ोल्डर
sidebar-group-folder-unknown = अज्ञात फ़ोल्डर
sidebar-group-waiting-count = इंतज़ार में { $count }

## Starting a session from a heading

sidebar-launch-in = { $group } में नया सेशन शुरू करें
sidebar-launch-with-agent = एजेंट चुनकर शुरू करें
sidebar-launch-with-account = एजेंट और अकाउंट चुनकर शुरू करें
sidebar-launch-failed = सेशन शुरू नहीं हो सका।

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = फिर से शुरू हो रहा है
sidebar-state-waiting = आपका इंतज़ार
sidebar-state-failed = गड़बड़ी
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = { $count } और

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = नाम डालें।
sidebar-name-too-long = नाम ज़्यादा से ज़्यादा { $count } कैरेक्टर का हो सकता है।
sidebar-name-control = नाम में लाइन ब्रेक या कंट्रोल कैरेक्टर नहीं हो सकते।
sidebar-delete-outside = Git रिपॉज़िटरी के बाहर के फ़ोल्डर Gasho से नहीं मिटाए जा सकते।
sidebar-delete-main = रिपॉज़िटरी का मुख्य worktree (यानी रिपॉज़िटरी का अपना फ़ोल्डर) नहीं मिटाया जा सकता।
sidebar-delete-outdated = { $machine } का gasho-daemon पुराना है, इसलिए worktree नहीं मिटाए जा सकते। gasho-daemon अपडेट करें।
sidebar-remove-outdated = { $machine } का gasho-daemon पुराना है, इसलिए रिपॉज़िटरी नहीं हटाई जा सकतीं। gasho-daemon अपडेट करें।
sidebar-remove-not-added = यह रिपॉज़िटरी { $machine } पर नहीं जोड़ी गई है।
