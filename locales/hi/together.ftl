# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Gasho सर्वर
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count } वर्किंग सर्वर
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } उपलब्ध है
# { $names }: the list above, which ends in Latin letters…
together-summary-can = अपडेट के लिए तैयार: { $names }
# …or does not.
together-summary-can-close = अपडेट के लिए तैयार: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count } आइटम { $version } पर अपडेट करें?
# Where they do not all go to one version.
together-ask-all = { $count } आइटम अपडेट करें?
together-ask-together = सभी एक साथ अपडेट होते हैं। अपडेट पूरा होने तक (1–2 मिनट) Gasho इस्तेमाल नहीं किया जा सकता। सेशन चलते रहते हैं।
together-ask-back = जो ठीक से शुरू नहीं होता, उसका पिछला वर्शन अपने-आप वापस आ जाता है।
# Only when this app is one of them.
together-ask-app-last = आखिर में यह ऐप फिर से खुलता है। अगर कोई टेक्स्ट भेजा नहीं गया है, तो उससे पहले आपसे पूछा जाता है।
# The last line of the dialog of one card's update.
together-ask-lock = अपडेट पूरा होने तक Gasho इस्तेमाल नहीं किया जा सकता।
together-ask-senju = “{ $name }” पर gasho-senju को { $version } पर अपडेट करें?
together-ask-senju-does = { $version } इंस्टॉल करके उस पर स्विच किया जाता है और gasho-senju को रीस्टार्ट किया जाता है। ऐसा न हो पाने पर कुछ भी नहीं बदला जाता।
together-ask-senju-meanwhile = रीस्टार्ट के दौरान (कुछ सेकंड) सेशन इस Senju को कंट्रोल नहीं कर सकते।
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } प्रॉम्प्ट भेजे जाने की कतार में है। उसके भेजे जाने के बाद ही वर्शन बदलेगा। अगर वह 5 मिनट बाद भी कतार में रहा, तो इस वर्किंग सर्वर का अपडेट रद्द हो जाएगा।
   *[other] { $count } प्रॉम्प्ट भेजे जाने की कतार में हैं। उनके भेजे जाने के बाद ही वर्शन बदलेगा। अगर उनमें से कोई 5 मिनट बाद भी कतार में रहा, तो इस वर्किंग सर्वर का अपडेट रद्द हो जाएगा।
}
together-ask-requests = { $count ->
    [one] अनुमति के { $count } अनुरोध को जवाब का इंतज़ार है। रीस्टार्ट के बाद Gasho से उसका जवाब नहीं दिया जा सकेगा, इसलिए टर्मिनल या आधिकारिक ऐप में जवाब दें।
   *[other] अनुमति के { $count } अनुरोधों को जवाब का इंतज़ार है। रीस्टार्ट के बाद Gasho से उनका जवाब नहीं दिया जा सकेगा, इसलिए टर्मिनल या आधिकारिक ऐप में जवाब दें।
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = GitHub पर बदलाव देखें
together-ask-run = अपडेट करें

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] { $count } आइटम अपडेट हो रहा है
   *[other] { $count } आइटम अपडेट हो रहे हैं
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = { $name } का अपडेट चल रहा है
# …or does not.
together-lock-title-one-close = { $name } का अपडेट चल रहा है
together-lock-sub = अपडेट पूरा होने तक Gasho इस्तेमाल नहीं किया जा सकता। सेशन चलते रहते हैं।
together-lock-leaving = { $version } के साथ फिर से खुल रहा है…
together-lock-failed = कुछ { $version } पर अपडेट नहीं हो सके
together-lock-failed-sub = { $count ->
    [one] { $count } अब भी पिछले वर्शन पर है
   *[other] { $count } अब भी पिछले वर्शन पर हैं
}
together-lock-ready = { $version } तैयार है
together-lock-ready-sub = ऐप फिर से खोलने पर, जो टेक्स्ट आपने नहीं भेजा है, वह खो जाएगा।
together-lock-ready-sub-files = ऐप फिर से खोलने पर, जो टेक्स्ट आपने नहीं भेजा है और फ़ाइलों के जो बदलाव सेव नहीं किए हैं, वे खो जाएँगे।
together-lock-done = { $version } पर अपडेट हो गया
together-lock-later = बाद में
together-lock-reopen = फिर से खोलें
together-lock-close = बंद करें

## A line of the panel: the step one update is at

together-step-starting = अपडेट शुरू हो रहा है
together-step-install = नया वर्शन इंस्टॉल हो रहा है
together-step-check = जाँचा जा रहा है कि यह शुरू हो सकता है या नहीं
together-step-check-hub = जाँचा जा रहा है कि यह शुरू हो सकता है और डेटाबेस खोल सकता है या नहीं
together-step-wait = कतार में लगे प्रॉम्प्ट भेजे जाने का इंतज़ार है
together-step-drain = चल रहे कमांड पूरे होने का इंतज़ार है
together-step-restart = नए वर्शन पर स्विच करके रीस्टार्ट हो रहा है
together-step-restart-hub = नए वर्शन पर स्विच करके रीस्टार्ट हो रहा है
together-step-trial = नया वर्शन परखा जा रहा है
# A step this version of the app does not know.
together-step-other = काम चल रहा है
together-step-download = { $version } डाउनलोड हो रहा है ({ $percent }%)
together-step-checking = { $version } की जाँच हो रही है…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = बाकी अपडेट पूरे होने का इंतज़ार है
together-step-ready = { $version } तैयार है
together-step-leaving = { $version } के साथ फिर से खुल रहा है…
together-step-done = अपडेट हो गया

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = { $version } पर अपडेट नहीं हो सका ({ $error })। कुछ भी नहीं बदला गया।
together-failed-plain = { $version } पर अपडेट नहीं हो सका। कुछ भी नहीं बदला गया।
together-rolled-back = { $from } शुरू नहीं हुआ, इसलिए { $to } को अपने-आप वापस लाया गया।
together-timed-out = { $version } पर अपडेट 10 मिनट बाद भी पूरा नहीं हुआ, इसलिए उसका इंतज़ार छोड़ दिया गया।
# { $error }: why, a sentence of its own, or nothing.
together-not-started = { $version } पर अपडेट शुरू नहीं हो सका। { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = अब { $version } उपलब्ध है। फिर से अपडेट करें।
together-not-answered = कोई जवाब नहीं मिला।
together-gone = रजिस्ट्रेशन हटा दिया गया है, इसलिए अपडेट नहीं हो सका।

## A Senju's card

# In its 「…」.
together-senju-update = { $version } पर अपडेट करें
together-senju-cannot = इसे Gasho से अपडेट नहीं किया जा सकता।
