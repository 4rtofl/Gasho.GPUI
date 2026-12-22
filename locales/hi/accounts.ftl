# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = अकाउंट
accounts-note = हर वर्किंग सर्वर के अकाउंट: Claude Code, Codex, Antigravity और API कनेक्शन।
accounts-note-two-agents = हर वर्किंग सर्वर के Claude Code और Codex अकाउंट।
accounts-no-machines = अभी कोई वर्किंग सर्वर नहीं है।
accounts-awaiting-machines = वर्किंग सर्वर की सूची का इंतज़ार है…
accounts-no-agents = न Claude Code मिला, न Codex।
accounts-agents-untold = यह gasho-daemon अपने एजेंट की स्थिति नहीं बताता।
accounts-daemon-too-old = इस gasho-daemon के साथ इस स्क्रीन से लॉग इन नहीं किया जा सकता और अकाउंट नहीं बदला जा सकता। इसके लिए gasho-daemon अपडेट करें।
accounts-log-in-by-command = लॉग इन करने के लिए, वर्किंग सर्वर पर यह कमांड चलाएँ।
accounts-none = कोई अकाउंट नहीं है।
accounts-none-add = कोई अकाउंट नहीं है। + से जोड़ें।

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API कनेक्शन
accounts-how-claude = ब्राउज़र में लॉग इन करें, फिर कोड पेस्ट करें
accounts-how-codex = ब्राउज़र में डिवाइस कोड डालें
accounts-how-antigravity = Google से लॉग इन करें, फिर कोड पेस्ट करें
accounts-how-api = URL, मॉडल और API कुंजी रजिस्टर करें

## An account

accounts-home = इस मशीन पर मौजूद लॉगिन
accounts-no-address = अकाउंट (पता अज्ञात)
accounts-this-one = इस अकाउंट
accounts-state-ready = इस्तेमाल के लिए तैयार
accounts-state-logged-out = लॉग इन नहीं है
accounts-state-unchecked = स्थिति की जाँच नहीं हो सकी
accounts-state-unknown = स्थिति अज्ञात
accounts-no-limits = यह Claude.ai प्लान नहीं है, इसलिए इस्तेमाल की सीमा नहीं है
accounts-reading-usage = इस्तेमाल की जानकारी लोड हो रही है…

## The buttons of the list

accounts-add = अकाउंट जोड़ें
accounts-log-in = लॉग इन करें
accounts-log-out = लॉग आउट करें
accounts-make-default = डिफ़ॉल्ट बनाएँ

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] अभी { $count } Codex टर्न चल रहा है। अकाउंट बदलने पर Codex रीस्टार्ट होगा और यह टर्न रुक जाएगा। फिर भी बदलें?
   *[other] अभी { $count } Codex टर्न चल रहे हैं। अकाउंट बदलने पर Codex रीस्टार्ट होगा और ये टर्न रुक जाएँगे। फिर भी बदलें?
}
accounts-ask-log-out = { $name } से लॉग आउट करें?
accounts-ask-log-out-default = { $name } से लॉग आउट करें? यह डिफ़ॉल्ट अकाउंट है, इसलिए इसके बाद इस मशीन पर मौजूद लॉगिन फिर से डिफ़ॉल्ट हो जाएगा।
accounts-ask-log-out-of = { $name } ({ $provider }) से लॉग आउट करें?
accounts-ask-log-out-in-use = नीचे दिए गए सेशन { $name } का इस्तेमाल कर रहे हैं। लॉग आउट करने पर वे इस अकाउंट से आगे नहीं चल पाएँगे। फिर भी लॉग आउट करें?
accounts-ask-remove-api = API कनेक्शन “{ $name }” हटाएँ? इसकी कुंजी भी इस मशीन से मिटा दी जाएगी।
accounts-ask-remove-api-in-use = नीचे दिए गए सेशन API कनेक्शन “{ $name }” का इस्तेमाल कर रहे हैं। इसे हटाने पर वे इससे आगे नहीं चल पाएँगे। फिर भी हटाएँ?
accounts-switch-now = रोकें और बदलें
accounts-log-out-now = लॉग आउट करें
accounts-remove-now = हटाएँ

## What was done, under the accounts

accounts-logged-in = लॉग इन हो गया।
accounts-logged-out = { $name } से लॉग आउट किया गया।
accounts-removed = { $name } को हटाया गया।
accounts-added = { $name } को जोड़ा गया।
accounts-cvp-on = { $name } के लिए CVP चालू किया गया। इस अकाउंट के Opus, Sonnet और Mythos सेशन में मॉडल के नाम के साथ “CVP” दिखता है।
accounts-cvp-off = { $name } के लिए CVP बंद किया गया।
accounts-switched = { $name } पर स्विच किया गया। नए सेशन इसी का इस्तेमाल करेंगे।
accounts-switched-stopped = { $count ->
    [one] { $name } पर स्विच किया गया। { $count } Codex टर्न रोका गया।
   *[other] { $name } पर स्विच किया गया। { $count } Codex टर्न रोके गए।
}
accounts-default-set = { $name } को { $provider } के लिए डिफ़ॉल्ट बनाया गया। नए सेशन इसी का इस्तेमाल करेंगे।
accounts-default-set-stopped = { $count ->
    [one] { $name } को { $provider } के लिए डिफ़ॉल्ट बनाया गया। { $count } Codex टर्न रोका गया।
   *[other] { $name } को { $provider } के लिए डिफ़ॉल्ट बनाया गया। { $count } Codex टर्न रोके गए।
}
accounts-failed = यह नहीं हो सका।

## A login under way

accounts-open-login-page = लॉगिन पेज खोलें
accounts-copy-url = URL कॉपी करें
accounts-login-page = 1. लॉगिन पेज खोलें और लॉग इन करें।
accounts-login-enter-code = 2. पेज पर यह कोड डालें।
accounts-login-paste-code = 2. लॉग इन करने के बाद पेज पर दिखने वाला कोड यहाँ पेस्ट करें।
accounts-code = कोड
accounts-send-code = भेजें
accounts-login-waiting = लॉगिन पूरा होने का इंतज़ार है…
accounts-cancel-login = रद्द करें

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = { $provider } अकाउंट जोड़ें
accounts-add-api-title = API कनेक्शन रजिस्टर करें
accounts-add-saved-on = यह { $machine } पर सेव होगा
accounts-add-done = { $detail } को जोड़ा गया
accounts-step-page = लॉगिन पेज खोलें और लॉग इन करें
accounts-step-google = अपने Google अकाउंट से लॉग इन करें
accounts-step-enter-code = पेज पर यह कोड डालें
accounts-step-paste-code = लॉग इन करने के बाद पेज पर दिखने वाला कोड यहाँ पेस्ट करें
accounts-step-paste-code-google = पेज पर दिखने वाला ऑथराइज़ेशन कोड यहाँ पेस्ट करें
accounts-step-wait = लॉगिन पूरा होने का इंतज़ार करें
accounts-login-starting = लॉगिन शुरू हो रहा है…
accounts-login-again = फिर से शुरू करें
accounts-login-not-started = लॉगिन शुरू नहीं हो सका।
accounts-code-refused = यह कोड स्वीकार नहीं हुआ।

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = Anthropic के साथ कंपैटिबल API का URL
accounts-api-model = मॉडल का नाम
accounts-api-context = कॉन्टेक्स्ट (वैकल्पिक)
accounts-api-key = API कुंजी
accounts-api-key-note = सिर्फ़ इस वर्किंग सर्वर पर सेव होती है। Gasho सर्वर इसे नहीं रखता।
accounts-api-key-show = कुंजी दिखाएँ
accounts-api-key-hide = कुंजी छिपाएँ
accounts-api-name-wrong = नाम 1–{ $max } कैरेक्टर का होना चाहिए और उसमें कंट्रोल कैरेक्टर नहीं होने चाहिए।
accounts-api-model-wrong = मॉडल का नाम 1–{ $max } कैरेक्टर का होना चाहिए और उसमें कंट्रोल कैरेक्टर नहीं होने चाहिए।
accounts-api-context-wrong = कॉन्टेक्स्ट 1–{ $max } टोकन का होना चाहिए।
accounts-api-key-wrong = API कुंजी 1–{ $max } बाइट की एक ही लाइन होनी चाहिए और उसमें स्पेस या कंट्रोल कैरेक्टर नहीं होने चाहिए।
accounts-api-url-wrong = URL सही नहीं है।
accounts-api-url-scheme = URL https:// या http:// से शुरू होना चाहिए।
accounts-api-url-login = URL में यूज़रनेम या पासवर्ड नहीं हो सकता।
accounts-api-url-far = http वाला URL सिर्फ़ इस मशीन, प्राइवेट पते या Tailscale पते के लिए काम करता है। बाकी सभी के लिए https इस्तेमाल करें।

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = अकाउंट बदलें
accounts-switch-about = यह सेशन पॉज़ होगा और यही बातचीत आपके चुने अकाउंट से फिर से शुरू होगी। प्रॉम्प्ट कैश खत्म हो जाता है, इसलिए अगले जवाब में ज़्यादा समय लगता है और आपकी सीमा का ज़्यादा हिस्सा खर्च होता है।
accounts-switch-about-paused = यह सेशन पॉज़ है। अगली बार फिर से शुरू होने पर यह आपके चुने अकाउंट से चलेगा।
accounts-switch-current = मौजूदा अकाउंट: { $name }
accounts-switch-run = बदलें
accounts-switch-running = बदला जा रहा है…
accounts-switch-failed = अकाउंट नहीं बदला जा सका।
accounts-switch-not-claude = सिर्फ़ Claude Code सेशन का अकाउंट बदला जा सकता है।
accounts-switch-api-stays = API कनेक्शन पर चल रही बातचीत का अकाउंट नहीं बदला जा सकता (ताकि उसकी सामग्री किसी दूसरी सेवा को न भेजी जाए)।
accounts-switch-in-turn = टर्न के दौरान अकाउंट नहीं बदला जा सकता। सेशन के इनपुट के लिए तैयार होने पर बदलें।
accounts-switch-input-waits = एक प्रॉम्प्ट अभी भेजे जाने की कतार में है। उसके भेजे जाने और सेशन के इनपुट के लिए तैयार होने पर बदलें।
accounts-switch-background = बैकग्राउंड में काम चल रहा है। उसके पूरा होने या उसे रोकने के बाद बदलें।
accounts-switch-no-target = बदलने के लिए कोई दूसरा अकाउंट नहीं है। “अकाउंट” स्क्रीन पर लॉग इन करें।
