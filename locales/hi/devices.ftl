# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = डिवाइस
devices-machines = वर्किंग सर्वर
devices-browsers = ब्राउज़र
devices-add-machine = वर्किंग सर्वर रजिस्टर करें
devices-add-browser = ब्राउज़र रजिस्टर करें
devices-shown-once-connected = Gasho सर्वर से कनेक्ट होने पर दिखेगा।
devices-no-machines = अभी कोई वर्किंग सर्वर नहीं है
devices-no-senju = अभी कोई Senju नहीं है

## The sentence at the top, and what it offers

devices-see-changes = बदलाव देखें
devices-update-all = सभी अपडेट करें ({ $count })
devices-updating-all = अपडेट हो रहा है ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = { $version } पर अपडेट हो रहा है
devices-lost-machine = { $name } से कनेक्ट नहीं हो पा रहा है
devices-lost-machine-latin = { $name } से कनेक्ट नहीं हो पा रहा है
devices-lost-machine-since = रीस्टार्ट हुए 2 मिनट से ज़्यादा हो गए हैं
devices-lost-hub = Gasho सर्वर से कनेक्ट नहीं हो पा रहा है
devices-lost-hub-since = रीस्टार्ट हुए 2 मिनट से ज़्यादा हो गए हैं
devices-offline = Gasho सर्वर से कनेक्ट नहीं है
devices-offline-note = फिर से कनेक्ट होने पर मौजूदा स्थिति दिखेगी
devices-some-not-updated = कुछ अपडेट नहीं हो सके
devices-some-not-updated-to = कुछ { $version } पर अपडेट नहीं हो सके
devices-still-previous = { $count ->
    [one] { $count } अब भी पिछले वर्शन पर है
   *[other] { $count } अब भी पिछले वर्शन पर हैं
}
devices-not-logged-in = { $agent } में लॉग इन नहीं है
devices-not-logged-in-note = { $machine } पर { $agent } इस्तेमाल नहीं किया जा सकता
devices-db-failing = Gasho सर्वर अपने डेटाबेस में लिख नहीं पा रहा है
devices-db-failing-note = इस दौरान इवेंट, नोटिफ़िकेशन और कार्रवाइयाँ रिकॉर्ड नहीं होतीं
devices-checking = सबसे नए वर्शन की जाँच हो रही है
devices-update-out = { $version } उपलब्ध है
devices-can-update = अपडेट के लिए तैयार: { $names }
devices-update-by-command = इन्हें उसी मशीन पर कमांड चलाकर अपडेट करें: { $names }
devices-machine-count = { $count } वर्किंग सर्वर
devices-updated-to = { $version } पर अपडेट हो गया
devices-does-not-check = यह Gasho सर्वर सबसे नए वर्शन की जाँच नहीं करता
devices-check-failed = सबसे नए वर्शन की जाँच नहीं हो सकी
devices-latest-unknown = सबसे नए वर्शन अभी पता नहीं हैं
devices-all-latest = सब कुछ अप-टू-डेट है
devices-checked = { $ago } जाँचा गया
devices-check-now = अभी जाँचें

## The steps of an update

devices-step-install = नया वर्शन इंस्टॉल हो रहा है
devices-step-check = जाँचा जा रहा है कि यह शुरू हो सकता है या नहीं
devices-step-wait = कतार में लगे प्रॉम्प्ट भेजे जाने का इंतज़ार है
devices-step-restart = नए वर्शन पर स्विच करके रीस्टार्ट हो रहा है
devices-step-trial = नया वर्शन परखा जा रहा है
devices-step-unknown = काम चल रहा है
devices-hub-step-check = जाँचा जा रहा है कि यह शुरू हो सकता है और डेटाबेस खोल सकता है या नहीं
devices-hub-step-drain = चल रहे कमांड पूरे होने का इंतज़ार है
devices-hub-step-restart = नए वर्शन पर स्विच करके रीस्टार्ट हो रहा है
devices-hub-step-trial = नया वर्शन परखा जा रहा है (करीब 1 मिनट; अगर यह शुरू नहीं हो पाता, तो पिछला वर्शन अपने-आप वापस आ जाता है)
devices-trial = नया वर्शन परखा जा रहा है (अगर यह शुरू नहीं हो पाता, तो पिछला वर्शन अपने-आप वापस आ जाता है)
devices-trial-for = नया वर्शन परखा जा रहा है (करीब { $length }; अगर यह शुरू नहीं हो पाता, तो पिछला वर्शन अपने-आप वापस आ जाता है)
devices-minutes = { $count } मिनट
devices-seconds = { $count } सेकंड

## The cards

devices-hub-version-unknown = gasho-hub · वर्शन अज्ञात
devices-version-unknown = वर्शन अज्ञात
devices-not-connected-yet = अभी कनेक्ट नहीं हुआ
devices-this-device = यह डिवाइस
devices-last-seen = पिछला कनेक्शन
devices-queued = कतार में

## What a card says when something is to be done about it

devices-lost-machine-note = इसे रीस्टार्ट हुए 2 मिनट से ज़्यादा हो गए हैं और अब भी इससे कनेक्ट नहीं हो पा रहा है। वर्किंग सर्वर का लॉग देखें।
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = इसे रीस्टार्ट हुए 2 मिनट से ज़्यादा हो गए हैं और अब भी इससे कनेक्ट नहीं हो पा रहा है। Gasho सर्वर की मशीन पर लॉग देखें।
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = यह वर्शन Gasho से अपडेट नहीं किया जा सकता। इसे एक बार इस कमांड से अपडेट करें, उसके बाद Gasho इसे अपडेट कर सकेगा।
devices-machine-install-to = यह वर्शन Gasho से { $version } पर अपडेट नहीं किया जा सकता। इसे एक बार इस कमांड से अपडेट करें, उसके बाद Gasho इसे अपडेट कर सकेगा।
devices-hub-install = यह वर्शन Gasho से अपडेट नहीं किया जा सकता। एक बार यह कमांड चलाएँ, उसके बाद Gasho इसे अपडेट कर सकेगा।
devices-cannot-update = इसे Gasho से अपडेट नहीं किया जा सकता।
devices-update-failed = { $version } पर अपडेट नहीं हो सका ({ $ago })। कुछ भी नहीं बदला गया।
devices-rolled-back = { $from } शुरू नहीं हुआ, इसलिए { $to } को अपने-आप वापस लाया गया ({ $ago })।
devices-db-failed = { $elapsed } से डेटाबेस (hub.db) में लिखा नहीं जा पा रहा है (पिछली नाकाम कोशिश: { $ago })। स्क्रीन अपडेट होती रहती हैं और काम भी करती हैं, लेकिन इस दौरान इवेंट, नोटिफ़िकेशन और कार्रवाइयाँ रिकॉर्ड नहीं होतीं। देखें कि Gasho सर्वर की मशीन पर डिस्क में कितनी जगह खाली है और hub.db में लिखा जा सकता है या नहीं।
devices-codex-old = { $version } से पुराना (Gasho को { $version } के साथ परखा गया है)
devices-agy-missing = agy नहीं मिला (इसे PATH में रखें या GASHO_AGY_BIN में इसका पाथ दें)
devices-agy-needs-hub = इसे इस्तेमाल करने के लिए Gasho सर्वर को { $version } या उसके बाद के वर्शन पर अपडेट करें

## The menu of a card

devices-menu-update = { $version } पर अपडेट करें
devices-menu-revert = { $version } पर वापस जाएँ
devices-unregister = रजिस्ट्रेशन हटाएँ

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = “{ $name }” पर gasho-daemon को { $version } पर अपडेट करें?
devices-revert-machine-title = “{ $name }” पर gasho-daemon के वर्शन { $version } पर वापस जाएँ?
devices-update-hub-title = Gasho सर्वर को { $version } पर अपडेट करें?
devices-revert-hub-title = Gasho सर्वर के वर्शन { $version } पर वापस जाएँ?
devices-update-all-title = { $count } आइटम अपडेट करें?
devices-update-all-title-to = { $count } आइटम { $version } पर अपडेट करें?
devices-update-run = अपडेट करें
devices-revert-run = वापस जाएँ
devices-update-starting = शुरू हो रहा है…
devices-changes-since = GitHub पर देखें कि { $version } के बाद क्या बदला है
devices-changes-tip = GitHub पर बदलाव देखें
devices-machine-switches = पहले से इंस्टॉल { $version } पर स्विच करके gasho-daemon को रीस्टार्ट किया जाता है।
devices-machine-installs = { $version } इंस्टॉल करके जाँचा जाता है कि वह शुरू हो सकता है या नहीं। फिर उस पर स्विच करके gasho-daemon को रीस्टार्ट किया जाता है। ऐसा न हो पाने पर कुछ भी नहीं बदला जाता।
devices-machine-restart = सेशन चलते रहते हैं। रीस्टार्ट के दौरान (करीब 10 सेकंड) Gasho को इस वर्किंग सर्वर से कोई जानकारी नहीं मिलती।
devices-machine-goes-back = अगर नया वर्शन ठीक से शुरू नहीं होता ({ $length } के अंदर रुक जाता है), तो पिछला वर्शन अपने-आप वापस आ जाता है।
devices-inputs-wait = { $count ->
    [one] { $count } प्रॉम्प्ट भेजे जाने की कतार में है। उसके भेजे जाने के बाद ही वर्शन बदलेगा। अगर वह 5 मिनट बाद भी कतार में रहा, तो अपडेट रद्द हो जाएगा।
   *[other] { $count } प्रॉम्प्ट भेजे जाने की कतार में हैं। उनके भेजे जाने के बाद ही वर्शन बदलेगा। अगर उनमें से कोई 5 मिनट बाद भी कतार में रहा, तो अपडेट रद्द हो जाएगा।
}
devices-inputs-wait-one = { $count ->
    [one] { $count } प्रॉम्प्ट भेजे जाने की कतार में है। उसके भेजे जाने के बाद ही वर्शन बदलेगा। अगर वह 5 मिनट बाद भी कतार में रहा, तो इस वर्किंग सर्वर का अपडेट रद्द हो जाएगा।
   *[other] { $count } प्रॉम्प्ट भेजे जाने की कतार में हैं। उनके भेजे जाने के बाद ही वर्शन बदलेगा। अगर उनमें से कोई 5 मिनट बाद भी कतार में रहा, तो इस वर्किंग सर्वर का अपडेट रद्द हो जाएगा।
}
devices-requests-wait = { $count ->
    [one] अनुमति के { $count } अनुरोध को जवाब का इंतज़ार है। रीस्टार्ट के बाद Gasho से उसका जवाब नहीं दिया जा सकेगा, इसलिए टर्मिनल या आधिकारिक ऐप में जवाब दें।
   *[other] अनुमति के { $count } अनुरोधों को जवाब का इंतज़ार है। रीस्टार्ट के बाद Gasho से उनका जवाब नहीं दिया जा सकेगा, इसलिए टर्मिनल या आधिकारिक ऐप में जवाब दें।
}
devices-hub-switches = पहले से इंस्टॉल { $version } पर स्विच करके Gasho सर्वर को रीस्टार्ट किया जाता है।
devices-hub-installs = { $version } इंस्टॉल करके जाँचा जाता है कि वह शुरू हो सकता है और डेटाबेस (की कॉपी) खोल सकता है या नहीं। फिर उस पर स्विच करके Gasho सर्वर को रीस्टार्ट किया जाता है। ऐसा न हो पाने पर कुछ भी नहीं बदला जाता।
devices-hub-drains = रीस्टार्ट से पहले, चल रहे कमांड पूरे होने का इंतज़ार किया जाता है (सेशन में भेजना, सेशन शुरू करना, प्लगइन जोड़ना वगैरह)। इस दौरान नए कमांड नहीं लिए जाते और 2 मिनट बाद भी काम पूरा न होने पर अपडेट रद्द हो जाता है।
devices-hub-restart = रीस्टार्ट के दौरान (कुछ सेकंड) Gasho से कनेक्ट नहीं किया जा सकता। सेशन वर्किंग सर्वर पर चलते रहते हैं।
devices-hub-goes-back = अगर नया वर्शन ठीक से शुरू नहीं होता (1 मिनट के अंदर रुक जाता है), तो पिछला वर्शन अपने-आप वापस आ जाता है।
devices-hub-reloads = खुले हुए पेज फिर से कनेक्ट होने पर नई स्क्रीन के साथ दोबारा लोड होते हैं। अगर किसी पेज के मैसेज बॉक्स में ऐसा कुछ लिखा है जो भेजा नहीं गया, तो वह लोड होने से पहले पूछता है।
devices-update-all-note = अपडेट ऊपर से नीचे के क्रम में होते हैं। सेशन नहीं रुकते। यह स्क्रीन छोड़ने पर बाकी अपडेट नहीं होते।

## Why an update did not go

devices-already-starting = अपडेट पहले से शुरू हो रहा है
devices-start-unconfirmed = पुष्टि नहीं हो सकी कि अपडेट शुरू हुआ।
devices-start-failed = अपडेट शुरू नहीं हो सका।
devices-start-failed-why = अपडेट शुरू नहीं हो सका
devices-not-started = { $version } पर अपडेट शुरू नहीं हो सका। { $why }
devices-gave-up = { $version } पर अपडेट 10 मिनट बाद भी पूरा नहीं हुआ, इसलिए उसका इंतज़ार किए बिना बाकी अपडेट जारी रहे।

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = डिवाइस की सूची और साइडबार में दिखने वाला नाम बदलता है। हर डिवाइस पर यही नाम दिखता है।
devices-rename-note = डिवाइस की सूची में दिखने वाला नाम बदलता है। हर डिवाइस पर यही नाम दिखता है।
devices-unregistering = रजिस्ट्रेशन हटाया जा रहा है…
devices-unregister-this-title = इस डिवाइस का रजिस्ट्रेशन हटाएँ?
devices-unregister-this-note = आप अभी इसी डिवाइस (“{ $name }”) का इस्तेमाल कर रहे हैं। रजिस्ट्रेशन हटाने पर आप वापस रजिस्ट्रेशन स्क्रीन पर पहुँच जाएँगे और फिर से रजिस्टर करने तक यहाँ Gasho इस्तेमाल नहीं कर पाएँगे।
devices-unregister-title = { $device } का रजिस्ट्रेशन हटाएँ?
devices-unregister-note = फिर से रजिस्टर किए जाने तक इसे इस्तेमाल नहीं किया जा सकेगा।
devices-named = { $kind } “{ $name }”
devices-kind-machine = वर्किंग सर्वर
devices-kind-browser = ब्राउज़र

## Registering a device (src/ui/devices/register.rs)

devices-register-title = डिवाइस रजिस्टर करें
devices-tab-browser = ब्राउज़र
devices-tab-machine = वर्किंग सर्वर
devices-code-new = कोड पाएँ
devices-code-issuing = कोड लिया जा रहा है…
devices-code-failed = कोड नहीं मिल सका।
devices-code-left = { $time } बाकी
devices-code-expired = समय खत्म
devices-code-again = नया कोड पाएँ
devices-register-browser = नए डिवाइस पर Gasho खोलें और यह कोड डालें।
devices-register-machine = जिस मशीन को रजिस्टर करना है, उस पर यह कमांड चलाएँ।
devices-register-copy = रजिस्ट्रेशन कोड कॉपी करें

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] { $count } बातचीत में Claude Code बंद किया गया। इसे टैब के बाईं ओर, पिछली बातचीत से Gasho में फिर से खोला जा सकता है।
   *[other] { $count } बातचीत में Claude Code बंद किया गया। इन्हें टैब के बाईं ओर, पिछली बातचीत से Gasho में फिर से खोला जा सकता है।
}
