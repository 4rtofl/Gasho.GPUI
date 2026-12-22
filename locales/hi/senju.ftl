# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = देखें
senju-level-operate = कंट्रोल करें
senju-level-use = इस्तेमाल करें
senju-level-view-note = स्क्रीनशॉट लेकर और उन्हें ज़ूम करके देखता है
senju-level-operate-note = क्लिक, टाइप, स्क्रोल वगैरह करता है (देखना भी शामिल है)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = स्क्रीन की अनुमति
senju-ask-view = { $device } की स्क्रीन देखना
senju-ask-operate = { $device } की स्क्रीन कंट्रोल करना
senju-ask-use = { $device } की स्क्रीन इस्तेमाल करना
senju-ask-operate-note = कंट्रोल करने में देखना भी शामिल है।
senju-ask-held = अभी कंट्रोल “{ $session }” के पास है। कंट्रोल इस सेशन को देने पर वह उस सेशन के पास नहीं रहेगा।
senju-answer-once = सिर्फ़ इस बार
senju-answer-once-tip = सिर्फ़ इसी एक बार की अनुमति दें
senju-answer-session = इस सेशन के लिए
senju-answer-session-view-tip = यह सेशन खत्म होने तक स्क्रीन देखने दें
senju-answer-session-operate-tip = यह सेशन खत्म होने तक स्क्रीन कंट्रोल करने दें
senju-answer-session-use-tip = यह सेशन खत्म होने तक स्क्रीन इस्तेमाल करने दें
senju-answer-move = इस सेशन को दें
senju-answer-move-tip = कंट्रोल इस सेशन को दें
senju-ask-refuse = अस्वीकार करें
senju-ask-refuse-tip = अनुरोध अस्वीकार होगा और इस सेशन में दोबारा नहीं पूछा जाएगा। साथ में लिखी बात { $agent } को मिलेगी।

## What a session is allowed, on its card on the home

senju-revoke = अनुमति वापस लें
senju-grant = स्क्रीन की अनुमति दें
senju-not-revoked = अनुमति वापस नहीं ली जा सकी।
senju-connection-lost = कनेक्शन टूट गया, इसलिए नतीजा पता नहीं है।

## The dialog that allows a session a screen

senju-grant-heading = स्क्रीन की अनुमति दें
senju-grant-note = यह सेशन खत्म होने तक आपके चुने डिवाइस की स्क्रीन इस्तेमाल कर सकेगा। सेशन के कार्ड पर यह अनुमति कभी भी वापस ली जा सकती है।
senju-grant-device = डिवाइस
senju-grant-no-device = Senju वाला कोई डिवाइस नहीं है।
senju-grant-device-off = डिवाइस की सेटिंग “{ $policy }” है
senju-grant-level = यह क्या कर सकता है
senju-grant-moves = अभी कंट्रोल “{ $session }” के पास है। अनुमति देने पर कंट्रोल इस सेशन के पास आ जाएगा।
senju-grant-confirm = अनुमति दें
senju-grant-move = कंट्रोल { $session } से लें
senju-not-granted = अनुमति नहीं दी जा सकी।

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = रुका हुआ है
senju-needs-human = डिवाइस पर आपकी ज़रूरत है
senju-stopped-note = रोकने वाला स्विच चालू है। स्क्रीन टूल के सभी कॉल अस्वीकार किए जाते हैं और पहले दी गई अनुमतियाँ भी हट गई हैं।
senju-operator = कंट्रोल करने वाला सेशन: { $session }
senju-policy-heading = सेशन को किस चीज़ की अनुमति है
senju-policy-off = अनुमति न दें
senju-policy-off-note = कोई भी सेशन इसे इस्तेमाल नहीं कर सकता और इसके लिए पूछा भी नहीं जाता
senju-policy-ask = हमेशा पूछें
senju-policy-ask-note = देखने और कंट्रोल करने, दोनों के लिए हर सेशन में पूछा जाता है
senju-policy-view = देखने की अनुमति दें
senju-policy-view-note = देखने की अनुमति बिना पूछे मिलती है, कंट्रोल करने के लिए पूछा जाता है
senju-policy-operate = कंट्रोल की अनुमति दें
senju-policy-operate-note = देखने और कंट्रोल करने, दोनों की अनुमति बिना पूछे मिलती है
