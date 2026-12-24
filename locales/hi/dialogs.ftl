# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = इसे इस्तेमाल करने के लिए, { $name } पर gasho-daemon को 0.9.0 या उसके बाद के वर्शन पर अपडेट करें।
dialogs-working-server = वर्किंग सर्वर
dialogs-sessions = { $count } सेशन
dialogs-rename-run = नाम बदलें
dialogs-renaming = नाम बदला जा रहा है…
dialogs-not-renamed = नाम नहीं बदला जा सका
dialogs-not-deleted = मिटाया नहीं जा सका
dialogs-not-removed = “{ $name }”: { $error }
dialogs-session-gone = सेशन नहीं मिला

## Registering repositories

dialogs-repos-title = रिपॉज़िटरी जोड़ें या हटाएँ
dialogs-repos-note = आपकी जोड़ी गई रिपॉज़िटरी के worktree, Gasho में कोई बातचीत न होने पर भी साइडबार में दिखते हैं। हर वर्किंग सर्वर की अपनी रिपॉज़िटरी होती हैं।
dialogs-repos-no-server = कोई वर्किंग सर्वर नहीं है।
dialogs-repos-old = इस वर्किंग सर्वर का gasho-daemon पुराना है, इसलिए रिपॉज़िटरी नहीं जोड़ी जा सकतीं। gasho-daemon अपडेट करें।
dialogs-repos-offline = कनेक्ट होने पर आपकी जोड़ी गई रिपॉज़िटरी यहाँ दिखेंगी।
dialogs-repos-none = कोई रिपॉज़िटरी नहीं जोड़ी गई है।
dialogs-repos-worktrees = { $count } worktree
dialogs-repos-unregister = हटाएँ
dialogs-repos-unregistering = हटाया जा रहा है…
dialogs-repos-not-unregistered = हटाया नहीं जा सका।
dialogs-repos-offered = जोड़ने के लिए रिपॉज़िटरी
dialogs-repos-search = रिपॉज़िटरी के नाम या पाथ से फ़िल्टर करें
dialogs-repos-no-match = मेल खाती कोई रिपॉज़िटरी नहीं है।
dialogs-repos-offers-old = इस वर्किंग सर्वर का gasho-daemon पुराना है, इसलिए रिपॉज़िटरी के सुझाव नहीं दिखाए जा सकते। सुझाव देखने के लिए gasho-daemon अपडेट करें।
dialogs-repos-none-trusted = Claude Code जिन फ़ोल्डर पर भरोसा करता है, उनमें कोई Git रिपॉज़िटरी नहीं है।
dialogs-repos-all-registered = Claude Code जिन फ़ोल्डर पर भरोसा करता है, उनकी सभी रिपॉज़िटरी जोड़ी जा चुकी हैं।
dialogs-repos-other-folder = ऐसा फ़ोल्डर जोड़ें जो सूची में नहीं है (worktree का या कई worktree वाला फ़ोल्डर देने पर, उनकी रिपॉज़िटरी जोड़ी जाती है)
dialogs-repos-register = जोड़ें
dialogs-repos-not-absolute = फ़ोल्डर का पूरा पाथ डालें।
dialogs-repos-registered = { $path } को जोड़ा गया
dialogs-repos-not-registered = जोड़ा नहीं जा सका।

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = यह रिपॉज़िटरी हटाएँ?
dialogs-repo-unregister-does = { $name } को { $server } पर जोड़ी गई रिपॉज़िटरी में से हटाया जाएगा। इसके फ़ोल्डर और फ़ाइलें नहीं मिटाई जाएँगी।
dialogs-repo-unregister-staying = { $count ->
    [one] सेशन वाला { $count } worktree ({ $sessions }) इसके बाद भी सूची में रहेगा।
   *[other] सेशन वाले { $count } worktree ({ $sessions }) इसके बाद भी सूची में रहेंगे।
}
dialogs-repo-unregister-leaving = { $count ->
    [one] बिना सेशन वाला { $count } worktree सूची से हट जाएगा।
   *[other] बिना सेशन वाले { $count } worktree सूची से हट जाएँगे।
}
dialogs-repo-unregister-run = हटाएँ
dialogs-repo-unregister-running = हटाया जा रहा है…
dialogs-repo-unregister-failed = रिपॉज़िटरी नहीं हटाई जा सकी।

## Naming a worktree, and several at once

dialogs-worktree-name-note = हर डिवाइस के साइडबार में ब्रांच की जगह यह नाम दिखता है। फिर से ब्रांच दिखाने के लिए नाम हटा दें।
dialogs-worktree-name-clear = नाम हटाएँ
dialogs-worktree-names-title = { $count ->
    [one] { $count } worktree का नाम बदलें
   *[other] { $count } worktree के नाम बदलें
}
dialogs-worktree-names-note = मौजूदा नामों में (नाम न होने पर ब्रांच में) खोजा गया टेक्स्ट जहाँ-जहाँ है, हर जगह बदल दिया जाता है।
dialogs-worktree-names-search = यह खोजें
dialogs-worktree-names-replace = इससे बदलें
dialogs-worktree-names-cleared = { $branch } (नाम हटाया गया)
dialogs-worktree-names-unchanged = कोई बदलाव नहीं
dialogs-worktree-names-run = { $count ->
    [one] { $count } का नाम बदलें
   *[other] { $count } के नाम बदलें
}

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = यह worktree मिटाएँ?
dialogs-worktree-remove-does = डिस्क से इसकी फ़ाइलें मिट जाएँगी (git worktree remove)।
dialogs-worktree-remove-ends = { $count ->
    [one] इसमें मौजूद { $count } सेशन खत्म हो जाएगा और डिस्क से फ़ाइलें मिट जाएँगी (git worktree remove)।
   *[other] इसमें मौजूद { $count } सेशन खत्म हो जाएँगे और डिस्क से फ़ाइलें मिट जाएँगी (git worktree remove)।
}
dialogs-worktree-remove-ends-claude = इसमें मौजूद { $count } सेशन में Claude Code बंद हो जाएगा और डिस्क से फ़ाइलें मिट जाएँगी (git worktree remove)।
dialogs-worktree-remove-stops = { " " }जिन सेशन में अभी काम चल रहा है, उनका काम बीच में ही रुक जाएगा।
dialogs-worktree-remove-kept = बातचीत का रिकॉर्ड { $server } पर बना रहेगा।
dialogs-worktree-remove-branch = लोकल ब्रांच { $branch } भी मिटाएँ
dialogs-worktree-remove-forced = बदलाव खारिज करके मिटाएँ
dialogs-worktree-no-branch = (कोई नहीं)
dialogs-changes-uncommitted = { $count ->
    [one] कमिट न किया गया { $count } बदलाव
   *[other] कमिट न किए गए { $count } बदलाव
}
dialogs-changes-unpushed = { $count ->
    [one] पुश न किया गया { $count } कमिट
   *[other] पुश न किए गए { $count } कमिट
}
dialogs-worktree-kept = इसे नहीं मिटाया गया, क्योंकि इसमें यह बाकी है: { $changes }। मिटाने पर यह सब खो जाएगा।
dialogs-worktree-removing = इसे मिटाया जा रहा है।
dialogs-worktree-server-gone = इसका वर्किंग सर्वर अब सूची में नहीं है।
dialogs-bulk-remove-title = { $count } worktree मिटाएँ?
dialogs-bulk-remove-kept = बातचीत का रिकॉर्ड अपने-अपने वर्किंग सर्वर पर बना रहेगा।
dialogs-bulk-remove-left-out = जो worktree नहीं मिटाए जाएँगे
dialogs-bulk-remove-branches = उनकी लोकल ब्रांच भी मिटाएँ
dialogs-bulk-remove-has = इसमें बाकी: { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree नहीं मिटाया गया, क्योंकि उसमें कमिट न किए गए बदलाव या पुश न किए गए कमिट हैं। मिटाने पर वे खो जाएँगे।
   *[other] { $count } worktree नहीं मिटाए गए, क्योंकि उनमें कमिट न किए गए बदलाव या पुश न किए गए कमिट हैं। मिटाने पर वे खो जाएँगे।
}
dialogs-bulk-remove-done = मिटाया गया
dialogs-bulk-remove-run = { $count } worktree मिटाएँ
dialogs-bulk-remove-running = मिटाया जा रहा है… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = इस worktree की बातचीत Gasho में ले जाएँ?
dialogs-end-outside-note = Gasho के बाहर (Orca या टर्मिनल में) खुली, नीचे दी गई बातचीत में Claude Code बंद हो जाएगा।
dialogs-end-outside-working = Gasho के बाहर (Orca या टर्मिनल में) खुली, नीचे दी गई बातचीत में Claude Code बंद हो जाएगा। जिस बातचीत में अभी काम चल रहा है, उसका काम बीच में ही रुक जाएगा।
dialogs-end-outside-kept = बातचीत का रिकॉर्ड { $server } पर बना रहेगा। जो बातचीत जारी रखनी है, उसे टैब के बाईं ओर, पिछली बातचीत से Gasho में फिर से खोला जा सकता है।
dialogs-end-outside-run = Claude Code बंद करें
dialogs-end-outside-running = बंद हो रहा है…
dialogs-end-outside-failed = Claude Code बंद नहीं हो सका
dialogs-end-outside-changed = बातचीत की सूची या उनमें चल रहे काम की स्थिति बदल गई है। सूची देखें, फिर दोबारा “Claude Code बंद करें” दबाएँ।
dialogs-end-outside-none-left = Gasho के बाहर ऐसा कोई सेशन नहीं बचा जिसे खत्म करना हो।
dialogs-end-outside-no-server = वर्किंग सर्वर नहीं मिला।
dialogs-end-outside-offline = वर्किंग सर्वर ऑफ़लाइन है।
dialogs-end-outside-old = यह वर्किंग सर्वर Gasho के बाहर के सेशन खत्म नहीं कर सकता।

## Forking a session

dialogs-fork-title = फ़ोर्क करें
dialogs-fork-note = अब तक की बातचीत के साथ उसी फ़ोल्डर में नया सेशन शुरू होता है। मूल सेशन पहले की तरह इस्तेमाल किया जा सकता है।
dialogs-fork-name = नए सेशन का नाम (आधिकारिक ऐप में भी दिखता है)
dialogs-fork-name-codex = नए सेशन का नाम (Codex में भी दिखता है)
dialogs-fork-name-of = { $name } (फ़ोर्क)
dialogs-fork-name-empty = नाम डालें।
dialogs-fork-name-long = नाम ज़्यादा से ज़्यादा 60 कैरेक्टर का हो सकता है।
dialogs-fork-name-control = नाम में लाइन ब्रेक या कंट्रोल कैरेक्टर नहीं हो सकते।
dialogs-fork-account-own = { $name } (मूल सेशन वाला ही)
dialogs-fork-run = फ़ोर्क करें
dialogs-fork-running = शुरू हो रहा है…
dialogs-fork-failed = सेशन फ़ोर्क नहीं हो सका।
dialogs-fork-opened = फ़ोर्क किया गया सेशन खुल गया है।

## Renaming a session

dialogs-session-rename-claude = Gasho और आधिकारिक ऐप में नाम बदलता है। Claude Code को /rename से बताया जाता है (अगर वह काम कर रहा है, तो काम पूरा होने पर)।
dialogs-session-rename-codex = Gasho और Codex में नाम बदलता है।
dialogs-session-rename-antigravity = Gasho में नाम बदलता है। Antigravity में बातचीत का शीर्षक वैसा ही रहता है।
dialogs-session-rename-qwen = Gasho में नाम बदलता है। Qwen Code में बातचीत का शीर्षक वैसा ही रहता है।
dialogs-session-renamed = नाम बदल दिया गया।
dialogs-session-not-renamed = नाम नहीं बदला जा सका।

## Deleting a session

dialogs-session-remove-title = यह सेशन मिटाएँ?
dialogs-session-remove-does = “{ $name }” को Gasho की सूची से हटाया जाएगा।
dialogs-session-remove-does-claude = “{ $name }” में Claude Code बंद हो जाएगा और इसे Gasho की सूची से हटाया जाएगा।
dialogs-session-remove-stops = { " " }इसका काम बीच में ही रुक जाएगा।
dialogs-session-remove-unsent = { $count ->
    [one] { " " }कतार में लगा { $count } मैसेज नहीं भेजा जाएगा।
   *[other] { " " }कतार में लगे { $count } मैसेज नहीं भेजे जाएँगे।
}
dialogs-session-remove-kept = बातचीत का रिकॉर्ड { $server } पर बना रहेगा। इसे टैब के बाईं ओर, पिछली बातचीत से फिर से खोला जा सकता है।
dialogs-session-remove-kept-terminal = बातचीत का रिकॉर्ड { $server } पर बना रहेगा। इसे टर्मिनल में { $command } से फिर से खोला जा सकता है।
dialogs-session-remove-kept-codex = बातचीत Codex में बनी रहेगी। इसे { $server } पर codex resume से खोला जा सकता है।
dialogs-session-remove-kept-agent = बातचीत { $server } पर { $agent } में बनी रहेगी। इसे टैब के बाईं ओर, पिछली बातचीत से फिर से खोला जा सकता है (आपकी भेजी इमेज के बिना)।

## The menus a right click opens

dialogs-menu-rename = नाम बदलें…
dialogs-menu-delete = मिटाएँ…
dialogs-menu-unregister = हटाएँ…
dialogs-menu-unregister-named = { $name } को हटाएँ…
dialogs-menu-worktrees = { $count ->
    [one] { $count } worktree चुना गया
   *[other] { $count } worktree चुने गए
}
dialogs-menu-worktrees-kept = चुने गए worktree में से कोई भी नहीं मिटाया जा सकता।
dialogs-menu-fork = फ़ोर्क करें…
dialogs-menu-pin = टैब पिन करें
dialogs-menu-unpin = टैब अनपिन करें
dialogs-menu-account-add = { $server } पर जोड़ें
dialogs-menu-account-add-old = इसके लिए gasho-daemon अपडेट करें
dialogs-menu-account-default = { $provider } के लिए डिफ़ॉल्ट बनाएँ
dialogs-menu-account-cvp = CVP चालू है
dialogs-menu-account-cvp-note = Opus, Sonnet और Mythos सेशन में मॉडल के नाम के साथ “CVP” दिखाएँ
dialogs-menu-account-remove = हटाएँ…
dialogs-menu-account-logout = लॉग आउट करें…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = पुष्टि करें
dialogs-plugin-button-yes = जारी रखें
