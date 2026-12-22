# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = होम
home-server-count = { $count } वर्किंग सर्वर
home-session-count = { $count } सेशन
home-new-session = नया सेशन
home-reset-order = लेआउट रीसेट करें
home-reset-order-tip = टाइलों को उनके मूल क्रम में वापस लगाएँ
home-order-not-saved = टाइलों का क्रम सेव नहीं हो सका। { $error }
home-tile-move = जगह बदलने के लिए ड्रैग करें (ऐरो कुंजियाँ भी काम करती हैं)

## The numbers at the top

home-busy = काम जारी
home-waiting = आपका इंतज़ार
home-idle = निष्क्रिय
home-sent = भेजे गए प्रॉम्प्ट
home-tokens = टोकन
home-names-more = { $names } और { $count } अन्य
home-names-none = कोई नहीं
home-last-day = पिछले 24 घंटे
home-last-day-both = पिछले 24 घंटे (Claude Code और Codex)
home-last-day-subagents = पिछले 24 घंटे (सबएजेंट सहित)
home-day-before = उससे पहले के 24 घंटों की तुलना में
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = सेशन
home-sessions-none = अभी Gasho से कोई सेशन शुरू नहीं किया गया है।
home-sessions-loading = सूची का इंतज़ार है…
home-start-session = सेशन शुरू करें
home-show-less = कम दिखाएँ
home-show-all = सभी दिखाएँ ({ $count })
home-queued = कतार में { $count }
home-session-tokens = { $total } टोकन
home-session-tokens-with = इस सेशन में अब तक इस्तेमाल हुए टोकन (सबएजेंट सहित)
home-session-tokens-without = इस सेशन में अब तक इस्तेमाल हुए टोकन (सबएजेंट के बिना)
home-cost = ${ $cost }
home-needs-permission = अनुमति का अनुरोध
home-needs-answer = जवाब का इंतज़ार
home-waits-for-answer = सवाल पर आपके जवाब का इंतज़ार है
home-waits-for-plan = योजना पर आपकी मंज़ूरी का इंतज़ार है
home-waits = आपका इंतज़ार है

## The notifications

home-notifications = नोटिफ़िकेशन
home-notifications-count = { " " }({ $count })
home-notifications-spread = सभी दिखाएँ
home-notifications-stack = स्टैक करें
home-notifications-read = सभी को पढ़ा मार्क करें
home-notifications-none = कोई नया नोटिफ़िकेशन नहीं है

## The tokens

home-breakdown = टोकन का ब्योरा (पिछले 24 घंटे)
home-breakdown-none = पिछले 24 घंटों में कोई टोकन इस्तेमाल नहीं हुआ।
home-tokens-input = इनपुट
home-tokens-output = आउटपुट
home-tokens-cache-write = कैश में लिखे गए
home-tokens-cache-read = कैश से पढ़े गए
home-tokens-cache-read-note = “कैश से पढ़े गए” टोकन अब तक की बातचीत के हैं, जिसे हर बार दोबारा पढ़ा जाता है।
home-heatmap = टोकन हीटमैप
home-heatmap-loading = लोड हो रहा है…
home-heatmap-none = अभी कोई टोकन इस्तेमाल नहीं हुआ है। Gasho से शुरू किए गए सेशन में टोकन इस्तेमाल होने पर, हर दिन की मात्रा यहाँ दिखेगी।
home-heatmap-outdated = कोई भी gasho-daemon हर दिन के टोकन की जानकारी नहीं भेज रहा है। इसे यहाँ देखने के लिए gasho-daemon अपडेट करें।
home-heatmap-note = दिन जापान के समय के हिसाब से हैं। सबएजेंट शामिल हैं।
home-heatmap-note-both = दिन जापान के समय के हिसाब से हैं। Claude Code में सबएजेंट शामिल हैं, लेकिन Codex में नहीं।

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = टोकन
home-heatmap-less = कम
home-heatmap-more = ज़्यादा
home-heatmap-best = सबसे ज़्यादा: { $date } ·{ " " }
home-heatmap-year = पिछले एक साल में { $total } { $unit }
home-heatmap-months = { $count ->
    [one] पिछले { $count } महीने में { $total } { $unit }
   *[other] पिछले { $count } महीनों में { $total } { $unit }
}
home-heatmap-weeks = { $count ->
    [one] पिछले { $count } हफ़्ते में { $total } { $unit }
   *[other] पिछले { $count } हफ़्तों में { $total } { $unit }
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] { $count } फ़ाइल भेजी
   *[other] { $count } फ़ाइलें भेजीं
}
home-did-send-prompt = प्रॉम्प्ट भेजा
home-did-what = { $did }: { $what }
home-did-allow = अनुमति दी
home-did-allow-always = हमेशा के लिए अनुमति दी
home-did-deny = अस्वीकार किया
home-did-answer = सवाल का जवाब दिया
home-did-approve = योजना मंज़ूर की
home-did-revise = योजना में बदलाव माँगे
home-did-answer-permission = अनुमति के अनुरोध का जवाब दिया
home-did-stop-at-question = सवाल का जवाब दिए बिना रोका
home-did-stop-at-plan = योजना मंज़ूर किए बिना रोका
home-did-screen = स्क्रीन पर कार्रवाई
home-did-screen-times = स्क्रीन पर { $count } बार कार्रवाई
home-did-screen-times-on = स्क्रीन पर { $count } बार कार्रवाई · { $device }
home-did-screen-times-on-others = स्क्रीन पर { $count } बार कार्रवाई · { $device } और अन्य
home-did-enable-plugin = प्लगइन चालू किया
home-did-disable-plugin = प्लगइन बंद किया
home-did-move-plugin = प्लगइन के वर्किंग सर्वर बदले
home-did-set-plugin = प्लगइन की सेटिंग बदली
home-did-add-plugin = प्लगइन जोड़ा
home-did-update-plugin = प्लगइन अपडेट किया
home-did-remove-plugin = प्लगइन हटाया
home-did-update-daemon = gasho-daemon अपडेट किया
home-did-open-terminal = टर्मिनल खोला
home-did-close-terminal = टर्मिनल बंद किया
home-did-end-terminal = टर्मिनल खत्म किया
home-did-create-folder = फ़ोल्डर बनाया
home-did-start = शुरू किया
home-did-trust-and-start = भरोसा करके शुरू किया
home-did-clone = क्लोन किया
home-did-add-repo = रिपॉज़िटरी जोड़ी
home-did-remove-repo = रिपॉज़िटरी हटाई
home-did-create-file = फ़ाइल बनाई
home-did-save-file = फ़ाइल सेव की
home-did-interrupt = काम रोका
home-did-stop-task = बैकग्राउंड टास्क रोका
home-did-stop-tasks = सभी बैकग्राउंड टास्क रोके
home-did-rename = नाम बदला
home-did-rename-unnamed = सेशन का नाम बदला
home-did-fork = फ़ोर्क किया
home-did-fork-unnamed = सेशन फ़ोर्क किया
home-did-delete = मिटाया
home-did-delete-unnamed = सेशन मिटाया
home-did-pin = टैब पिन किया
home-did-unpin = टैब अनपिन किया
home-did-end-outside = Gasho के बाहर की बातचीत खत्म की
home-did-delete-worktree = worktree मिटाया
home-did-delete-worktree-force = worktree मिटाया (उसके बदलाव खारिज करके)
home-operations = हाल की कार्रवाइयाँ
home-operations-none = अभी कोई कार्रवाई नहीं हुई है।
home-operation-of-plugin = प्लगइन
home-operation-of-ended = खत्म हो चुका सेशन

## The working servers

home-machines = वर्किंग सर्वर
home-machines-none = कोई वर्किंग सर्वर रजिस्टर नहीं है।
home-machine-sessions = { $count } सेशन
home-machine-can-update = { $facts } (अपडेट उपलब्ध)
home-machine-offline = ऑफ़लाइन · पिछला कनेक्शन: { $when }

## The memory

home-memory = मेमोरी
home-memory-caution = सावधानी
home-memory-warning = चेतावनी
home-memory-unsupported = सपोर्ट नहीं है
