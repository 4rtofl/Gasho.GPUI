# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = नया सेशन शुरू करें
clone-launch-note = वर्किंग सर्वर पर सेशन शुरू होता है। आप उसमें Gasho से टाइप कर सकते हैं।
clone-launch-note-claude = वर्किंग सर्वर पर { $command } शुरू होता है। आप उसमें Gasho से टाइप कर सकते हैं और उसे आधिकारिक ऐप से भी इस्तेमाल कर सकते हैं।
clone-launch-no-server = कोई भी वर्किंग सर्वर सेशन शुरू नहीं कर सकता। ऐसा वर्किंग सर्वर चाहिए जो कनेक्ट हो और सेशन के लिए टर्मिनल खोल सके (gasho-daemon doctor में टर्मिनल वाली लाइन देखें)।
clone-launch-server = वर्किंग सर्वर
clone-launch-name = नाम (वैकल्पिक)
clone-launch-name-claude = नाम (वैकल्पिक, आधिकारिक ऐप में दिखता है)
clone-launch-name-by-codex = खाली छोड़ने पर Codex नाम देगा
clone-launch-name-by-message = खाली छोड़ने पर पहले मैसेज से
clone-launch-name-example = जैसे: Bobert पर रिसर्च
clone-launch-agent = एजेंट
clone-launch-account-default = { $name } (डिफ़ॉल्ट)
clone-launch-other-folder = कोई और फ़ोल्डर डालें…
clone-launch-folder-example = /home/rg/repos/… (पूरा पाथ)
clone-launch-folders-note = सूची में वे फ़ोल्डर हैं जिन पर Claude Code भरोसा करता है, और उनके पैरंट फ़ोल्डर। अगर Claude Code किसी फ़ोल्डर पर अभी भरोसा नहीं करता, तो वहाँ सेशन शुरू होने से पहले आपसे पूछा जाता है कि उस पर भरोसा करना है या नहीं।
clone-launch-folders-note-old = सूची में वे फ़ोल्डर हैं जिन पर Claude Code पहले से भरोसा करता है। कोई और फ़ोल्डर इस्तेमाल करने के लिए, टर्मिनल में एक बार वहाँ claude शुरू करें और उस पर भरोसा करें।
clone-launch-start = शुरू करें
clone-launch-starting = शुरू हो रहा है… (ज़्यादा से ज़्यादा 30 सेकंड)
clone-launch-started = सेशन शुरू हो गया।
clone-launch-open = सेशन खोलें

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = फ़ोल्डर बनाने और रिपॉज़िटरी क्लोन करने के लिए, { $server } पर gasho-daemon को 0.10.0 या उसके बाद के वर्शन पर अपडेट करें।
clone-launch-new-folder = नया फ़ोल्डर
clone-launch-from-github = GitHub से क्लोन करें
clone-launch-new-folder-name = चुने गए फ़ोल्डर में बनाए जाने वाले फ़ोल्डर का नाम
clone-launch-make = बनाएँ
clone-launch-making = बनाया जा रहा है…
clone-launch-made = फ़ोल्डर बनाकर चुन लिया गया
clone-launch-not-made = फ़ोल्डर नहीं बनाया जा सका।
clone-launch-repo = रिपॉज़िटरी (owner/name या GitHub का URL)
clone-launch-repo-example = जैसे: owner/repo
clone-launch-clone-name = फ़ोल्डर का नाम (वैकल्पिक; खाली छोड़ने पर रिपॉज़िटरी का नाम)
clone-launch-clone-name-empty = जिस फ़ोल्डर में क्लोन करना है, उसका नाम डालें।
clone-launch-clone-note = { $server } पर GitHub CLI से { $command } चलता है। gh में लॉग इन होना ज़रूरी है। बड़ी रिपॉज़िटरी में कुछ मिनट लगते हैं।
clone-launch-clone = क्लोन करें
clone-launch-cloning = क्लोन हो रहा है…
clone-launch-cloned = { $repo } को क्लोन किया गया
clone-launch-pick-made = यह फ़ोल्डर इस्तेमाल करें

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code इस फ़ोल्डर पर अभी भरोसा नहीं करता
clone-trust-note = भरोसा करने पर, Claude Code इस फ़ोल्डर की फ़ाइलें पढ़ और लिख सकता है और कमांड चला सकता है। फ़ोल्डर की सेटिंग भी इस्तेमाल होती हैं (जैसे .claude/settings.json की अनुमतियाँ और hooks)। सिर्फ़ उन्हीं चीज़ों पर भरोसा करें जो आपने खुद बनाई हैं और उन रिपॉज़िटरी पर जिन्हें आप अच्छी तरह जानते हैं। Claude Code आपका फ़ैसला याद रखता है और आपसे दोबारा नहीं पूछा जाएगा।
clone-trust-warnings = Claude Code की चेतावनियाँ
clone-trust-mcp = फ़ोल्डर की .mcp.json में MCP सर्वर होने पर भी Gasho उन्हें चालू नहीं करता (सेशन उन्हें बंद रखकर शुरू होता है)।
clone-trust-start = भरोसा करें और शुरू करें

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = फ़ोल्डर का नाम डालें।
clone-folder-name-spaces = फ़ोल्डर का नाम स्पेस से शुरू या खत्म नहीं हो सकता।
clone-folder-name-reserved = यह नाम इस्तेमाल नहीं किया जा सकता।
clone-folder-name-slash = फ़ोल्डर के नाम में / नहीं हो सकता।
clone-folder-name-control = फ़ोल्डर के नाम में लाइन ब्रेक या कंट्रोल कैरेक्टर नहीं हो सकते।
clone-folder-name-dash = नाम “-” से शुरू नहीं हो सकता।
clone-folder-name-long = फ़ोल्डर का नाम बहुत लंबा है।
clone-repo-empty = क्लोन करने के लिए रिपॉज़िटरी डालें।
clone-repo-long = रिपॉज़िटरी का नाम या URL बहुत लंबा है।
clone-repo-form = रिपॉज़िटरी को “owner/name” के रूप में या उसके GitHub URL से डालें।
clone-parent-empty = जिस फ़ोल्डर में क्लोन करना है, उसे डालें।
clone-parent-not-absolute = जिस फ़ोल्डर में क्लोन करना है, उसका पूरा पाथ डालें।

## The clone dialog: its box, and the steps under its list

clone-search-repo = क्लोन की जाने वाली रिपॉज़िटरी (owner/name या URL)
clone-search-place = फ़ोल्डर खोजें या / से शुरू होने वाला पाथ डालें
clone-search-name = फ़ोल्डर का नाम
clone-step-repo = रिपॉज़िटरी
clone-step-place = जगह
clone-step-name = नाम
clone-step-clone = क्लोन
clone-status-cloning = क्लोन हो रहा है
clone-status-registering = साइडबार में जोड़ा जा रहा है
clone-status-done = पूरा हुआ
clone-status-not-registered = जोड़ा नहीं जा सका

## Its list where no working server can clone

clone-no-server = कोई भी वर्किंग सर्वर क्लोन नहीं कर सकता
clone-no-server-note = ऐसा कनेक्ट किया हुआ वर्किंग सर्वर चाहिए जिस पर gasho-daemon 0.10.0 या उसके बाद का वर्शन हो।
clone-servers = वर्किंग सर्वर
clone-server-old = gasho-daemon 0.10.0 से पुराना है

## Its list of the repositories

clone-repos-mine = आपकी GitHub रिपॉज़िटरी
clone-repos-loading = लोड हो रहा है
clone-repos-matching = मेल खाती रिपॉज़िटरी
clone-repos-no-match = मेल खाती कोई रिपॉज़िटरी नहीं है। सीधे क्लोन करने के लिए owner/name या URL डालें।
clone-repos-failed = आपकी रिपॉज़िटरी की सूची नहीं मिल सकी
clone-repos-failed-hint = सीधे क्लोन करने के लिए owner/name या URL डालें।
clone-repo-typed = ठीक वही क्लोन होगा जो आपने डाला है

## Its list of the folders to clone into

clone-place-typed = आपका डाला गया फ़ोल्डर
clone-place-repos = { $count ->
    [one] इसमें आपकी जोड़ी गई { $count } रिपॉज़िटरी है
   *[other] इसमें आपकी जोड़ी गई { $count } रिपॉज़िटरी हैं
}
clone-place-holder = { $count ->
    [one] इसमें { $count } भरोसेमंद फ़ोल्डर है
   *[other] इसमें { $count } भरोसेमंद फ़ोल्डर हैं
}
clone-place-trusted = इस पर Claude Code भरोसा करता है
clone-place-no-match = मेल खाता कोई फ़ोल्डर नहीं है। किसी फ़ोल्डर में क्लोन करने के लिए / से शुरू होने वाला उसका पाथ डालें।
clone-place-server-offline = ऑफ़लाइन है, इसलिए अभी क्लोन नहीं हो सकता
clone-place-server-old = अभी क्लोन नहीं हो सकता: gasho-daemon 0.10.0 से पुराना है

## Its folder's name

clone-name-at = क्लोन करने की जगह
clone-name-does = { $repo } को { $server } पर क्लोन किया जाएगा
clone-name-taken = यह फ़ोल्डर पहले से मौजूद है। कोई और नाम इस्तेमाल करें।
clone-name-server-offline = { $server } पर अभी क्लोन नहीं हो सकता, क्योंकि वह ऑफ़लाइन है। कोई और जगह चुनें।
clone-name-server-old = { $server } पर अभी क्लोन नहीं हो सकता, क्योंकि उसका gasho-daemon 0.10.0 से पुराना है। कोई और जगह चुनें।

## The clone as it goes, and how it ended

clone-stage-register = इसे साइडबार में जोड़ें
clone-stage-wait = बड़ी रिपॉज़िटरी में 10 मिनट तक लग सकते हैं। पूरा होने तक इसे बंद नहीं किया जा सकता।
clone-done-start = यहाँ सेशन शुरू करें
clone-failed = क्लोन नहीं हो सका
clone-failed-unknown = क्लोन नहीं हो सका।
clone-failed-again = कोई और रिपॉज़िटरी चुनें
clone-not-registered = क्लोन हो गया, लेकिन जोड़ा नहीं जा सका
clone-not-registered-unknown = वजह पता नहीं है।
clone-not-registered-again = फिर से जोड़ने की कोशिश करें

## The clone whose end is not known: the connection was lost

clone-lost-cloning = पता नहीं कि क्लोन हुआ या नहीं
clone-lost-cloning-hub = क्लोन होते समय Gasho सर्वर से कनेक्शन टूट गया। हो सकता है कि वर्किंग सर्वर पर क्लोन अब भी चल रहा हो।
clone-lost-cloning-server = क्लोन होते समय वर्किंग सर्वर का Gasho सर्वर से कनेक्शन टूट गया। हो सकता है कि वहाँ क्लोन अब भी चल रहा हो।
clone-lost-cloning-hint = क्लोन पूरा होने पर यह फ़ोल्डर वहाँ होगा। { $register }
clone-lost-cloning-server-hint = क्लोन पूरा होने पर यह फ़ोल्डर वहाँ होगा। वर्किंग सर्वर के फिर से कनेक्ट होने का इंतज़ार करें। { $register }
clone-lost-registering = क्लोन हो गया, लेकिन पता नहीं कि जोड़ा गया या नहीं
clone-lost-registering-hub = जोड़ते समय Gasho सर्वर से कनेक्शन टूट गया।
clone-lost-registering-server = जोड़ते समय वर्किंग सर्वर का Gasho सर्वर से कनेक्शन टूट गया।
clone-lost-registering-hint = साइडबार की सूची में नहीं दिख रहा? { $register }
clone-lost-registering-server-hint = वर्किंग सर्वर के फिर से कनेक्ट होने के बाद भी साइडबार की सूची में नहीं दिख रहा? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = फ़ोल्डर बनाया गया: { $path }
clone-left-folder-not-made = फ़ोल्डर नहीं बनाया जा सका: { $why }
clone-left-cloned = क्लोन हो गया: { $path }
clone-left-not-cloned = क्लोन नहीं हो सका: { $why }
clone-left-needs-trust = Claude Code पूछ रहा है कि इस फ़ोल्डर पर भरोसा करना है या नहीं। जवाब देने के लिए सेशन दोबारा शुरू करें।

## The panel that adds a repository, beside the worktrees' title

clone-add = रिपॉज़िटरी जोड़ें
clone-add-search = खोजें या / से शुरू होने वाला पाथ डालें
clone-add-from-github = GitHub से क्लोन करें…
clone-add-offered = जोड़ने के लिए रिपॉज़िटरी
clone-add-typed = आपका डाला गया फ़ोल्डर
clone-add-unreadable = जो रिपॉज़िटरी नहीं पढ़ी जा सकतीं
clone-add-unregister = हटाएँ
clone-add-done = जोड़ी गई
clone-add-start = सेशन शुरू करें
clone-add-registered = पहले से जोड़ी गई
clone-add-failed = जोड़ा नहीं जा सका।
clone-add-refused = { $name } को जोड़ने में गड़बड़ी: { $why }

## What the panel says in place of repositories

clone-add-no-server = कोई वर्किंग सर्वर नहीं है।
clone-add-none-connected = कोई वर्किंग सर्वर कनेक्ट नहीं है।
clone-add-server-offline = { $server } ऑफ़लाइन है। कनेक्ट होने पर रिपॉज़िटरी जोड़ी जा सकती हैं।
clone-add-server-old = { $server } का gasho-daemon पुराना है, इसलिए रिपॉज़िटरी नहीं जोड़ी जा सकतीं। gasho-daemon अपडेट करें।
clone-add-offers-old = { $server } का gasho-daemon पुराना है, इसलिए रिपॉज़िटरी के सुझाव नहीं दिखाए जा सकते। सुझाव देखने के लिए gasho-daemon अपडेट करें।
clone-add-no-match =
    मेल खाती कोई रिपॉज़िटरी नहीं है।
    जो फ़ोल्डर सूची में नहीं है, उसे जोड़ने के लिए / से शुरू होने वाला पाथ डालें।
clone-add-none-trusted =
    Claude Code जिन फ़ोल्डर पर भरोसा करता है, उनमें कोई Git रिपॉज़िटरी नहीं है।
    कोई और फ़ोल्डर जोड़ने के लिए / से शुरू होने वाला पाथ डालें।
clone-add-all-registered =
    मिली हुई सभी रिपॉज़िटरी जोड़ी जा चुकी हैं।
    कोई और फ़ोल्डर जोड़ने के लिए / से शुरू होने वाला पाथ डालें।

## The sidebar's list while it is empty

clone-add-none-yet = अभी कोई रिपॉज़िटरी नहीं है।
clone-add-none-shown = दिखाने के लिए कोई रिपॉज़िटरी नहीं है।
