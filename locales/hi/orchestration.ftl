# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = ऑर्केस्ट्रेशन

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = यह सेशन ऑर्केस्ट्रेटर बन जाता है: यह दूसरे एजेंट और मॉडल के सेशन को काम सौंपता है और उनके नतीजों को एक साथ जोड़ता है।
orchestration-commander-model = ऑर्केस्ट्रेटर का मॉडल
orchestration-launch = ऑर्केस्ट्रेशन के साथ शुरू करें…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $agent } की { $limit }
orchestration-limit-of-account = { $agent } ({ $account }) की { $limit }
orchestration-limit-of-model = { $model } वाली सीमा
orchestration-reached = { $limit } पूरी हो गई।
orchestration-used = { $limit } का { $percent }% इस्तेमाल हो चुका है।
orchestration-near = { $limit } पूरी होने वाली है।
orchestration-as-reached = { $limit } पूरी हो चुकी थी
orchestration-as-used = { $limit } का { $percent }% इस्तेमाल हो चुका था
orchestration-as-near = { $limit } पूरी होने वाली थी
orchestration-resets = { " " }{ $reset }।
orchestration-reset-done = { " " }यह रीसेट हो चुकी है।
orchestration-stays-once-usable = फिर से उपलब्ध होने पर इसी बातचीत में काम जारी रखा जा सकता है
orchestration-stays-after-reset = रीसेट के बाद इसी बातचीत में काम जारी रखा जा सकता है
orchestration-stays = इसी बातचीत में काम ऐसे ही जारी रखा जा सकता है
orchestration-not-switched = “न बदलें”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = ऑर्केस्ट्रेटर का हैंडओवर
orchestration-handoff-about = “हैंडओवर करें” दबाने पर, आपका चुना मॉडल नया ऑर्केस्ट्रेटर बन जाता है। वह चरणों की प्रगति और चल रहा काम संभालकर उसे आगे बढ़ाता है। यह बातचीत बनी रहेगी।
orchestration-handoff-none = अभी ऐसा कोई मॉडल नहीं है जो काम संभाल सके। हर मॉडल या तो उपलब्ध नहीं है या उसकी सीमा पूरी होने वाली है। यह बातचीत बनी रहेगी।
orchestration-handoff-best = सुझाया गया
orchestration-handoff-keep = न बदलें
orchestration-handoff-go = हैंडओवर करें
orchestration-handoff-going = हैंडओवर हो रहा है…
orchestration-handoff-failed = यह नहीं हो सका। फिर से कोशिश करें।
orchestration-handoff-notice = “{ $session }” का हैंडओवर: { $says }
orchestration-rerouted = { $from } से { $to } पर स्विच किया गया
orchestration-trust = फ़ोल्डर पर भरोसा
orchestration-trust-asks = क्या इस फ़ोल्डर पर भरोसा करके “{ $name }” शुरू करें?
orchestration-trust-about = भरोसा करने पर, Claude Code इस फ़ोल्डर की फ़ाइलें पढ़ और लिख सकता है और कमांड चला सकता है। फ़ोल्डर की सेटिंग और hooks आपसे पूछे बिना चल सकते हैं। Claude Code आपका फ़ैसला याद रखता है और आपसे दोबारा नहीं पूछा जाएगा।
orchestration-trust-changed = Claude Code की चेतावनियाँ बदल गई हैं, इसलिए फ़ोल्डर पर अभी भरोसा नहीं किया गया है। नई चेतावनियाँ देखें और फिर से जवाब दें।
orchestration-trust-refusing = “भरोसा न करें”: यह काम शुरू नहीं होगा और ऑर्केस्ट्रेटर को बता दिया जाएगा
orchestration-trust-refuse = भरोसा न करें
orchestration-trust-go = भरोसा करें और शुरू करें
orchestration-trust-going = शुरू हो रहा है…
orchestration-trust-notice = “{ $name }” के फ़ोल्डर पर भरोसा: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } इंस्टॉल नहीं है
orchestration-logged-out = { $agent } में लॉग इन नहीं है
orchestration-untold = { $agent } की स्थिति पता नहीं चल सकी
orchestration-no-account = यह API कनेक्शन मौजूद नहीं है

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count } रोल · { $changed }
orchestration-value-built-in = बिल्ट-इन
orchestration-value-changed = बदला गया
orchestration-needs-update = अपडेट ज़रूरी है
orchestration-old-hub = इसके लिए ऐसा Gasho सर्वर (gasho-hub) चाहिए जो यह सेटिंग सेव कर सके। इसे यहाँ बदलने के लिए gasho-hub अपडेट करें।
orchestration-old-daemon = किसी भी वर्किंग सर्वर के gasho-daemon में इस सेटिंग का सपोर्ट नहीं है। इसे यहाँ बदलने के लिए gasho-daemon अपडेट करें।
orchestration-not-saved-yet = यहाँ दिख रही सेटिंग अभी सेव नहीं हुई है। आपके बाकी डिवाइस और gasho-daemon अब भी पिछली सेटिंग इस्तेमाल कर रहे हैं।
orchestration-not-kept = सेव नहीं हो सका: { $why }
orchestration-discard = बदलाव खारिज करें
orchestration-save-again = फिर से सेव करें
orchestration-reset = डिफ़ॉल्ट पर रीसेट करें
orchestration-reset-ask = ऑर्केस्ट्रेशन की सभी सेटिंग मिटाकर बिल्ट-इन डिफ़ॉल्ट पर वापस जाएँ? आपके जोड़े हुए रोल और बदली हुई खूबियाँ भी मिट जाएँगी।
orchestration-reset-confirm = बिल्ट-इन डिफ़ॉल्ट पर वापस जाएँ

## Its orchestrator

orchestration-commander = ऑर्केस्ट्रेटर
orchestration-commander-about = वह मॉडल जो सेशन शुरू करने की स्क्रीन पर “ऑर्केस्ट्रेशन” चालू करते ही पहले से चुना हुआ मिलता है
orchestration-commander-none = तय नहीं (सेशन शुरू करने की स्क्रीन पर चुनें)
orchestration-own-model = डिफ़ॉल्ट मॉडल
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (API कनेक्शन)
orchestration-api-of = { $agent } का API कनेक्शन

## Its roles

orchestration-roles = हर रोल के मॉडल
orchestration-roles-about = ऑर्केस्ट्रेटर जो काम सौंपता है, उसके रोल। विकल्पों में ऊपर से जो पहला मॉडल इस्तेमाल किया जा सके, वही रोल संभालता है। यह सेटिंग हर डिवाइस पर एक जैसी रहती है।
orchestration-role = रोल
orchestration-role-model = मॉडल
orchestration-role-and-model = रोल और मॉडल
orchestration-role-own = कस्टम
orchestration-role-changed = बदला गया
orchestration-role-no-model = अभी कोई मॉडल उपलब्ध नहीं है
orchestration-role-others = +{ $count } और
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon, { $agent } को पहली बार काम सौंपते समय उसके मॉडल की सूची पढ़ता है
orchestration-unread-short = अभी पता नहीं कि इस्तेमाल हो सकता है या नहीं
orchestration-role-reset = इस रोल को बिल्ट-इन पर रीसेट करें
orchestration-role-delete = यह रोल मिटाएँ
orchestration-candidate-add = मॉडल जोड़ें…
orchestration-candidate-remove = विकल्पों से हटाएँ
orchestration-role-new = रोल जोड़ें
orchestration-role-new-name = रोल का नाम (जैसे: अनुवाद)
orchestration-role-new-model = मॉडल…
orchestration-role-new-add = जोड़ें
orchestration-role-no-name = रोल का नाम डालें।
orchestration-role-there = “{ $name }” पहले से मौजूद है।
orchestration-role-pick-model = रोल के लिए मॉडल चुनें।
orchestration-role-too-many = बदले गए और जोड़े गए रोल मिलाकर ज़्यादा से ज़्यादा { $max } हो सकते हैं।

## The Effort of a role

orchestration-effort-recommended = सुझाया गया
orchestration-effort-recommended-of = सुझाया गया ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = तय
orchestration-effort-as-role = रोल जैसा ही
orchestration-effort-fixed-about = ऑर्केस्ट्रेटर चाहे जो तय करे, काम इसी स्तर पर चलता है। अगर मॉडल में यह स्तर नहीं है, तो सबसे करीबी स्तर इस्तेमाल होता है।
orchestration-effort-about = काम कितना मुश्किल है, यह देखकर ऑर्केस्ट्रेटर तय करता है।
orchestration-effort-usual-about = आम तौर पर { $usual }। ऑर्केस्ट्रेटर काम के हिसाब से इसे बदल सकता है।
orchestration-effort-range-about = आम तौर पर { $usual } और मुश्किल काम के लिए { $hard }। ऑर्केस्ट्रेटर इसे बदल सकता है।

## What the models are good at

orchestration-models = मॉडल की खूबियाँ
orchestration-models-about = काम सौंपने के लिए मॉडल चुनते समय ऑर्केस्ट्रेटर इन्हें पढ़ता है। यह सेटिंग हर डिवाइस पर एक जैसी रहती है।
orchestration-models-others = अन्य मॉडल ({ $count })
orchestration-models-none = अभी कुछ नहीं लिखा गया है
orchestration-tags = खूबियाँ (कॉमा से अलग करें)
orchestration-tags-example = जैसे: तेज़, रिसर्च
orchestration-tags-too-many = ज़्यादा से ज़्यादा { $max } खूबियाँ डाली जा सकती हैं।
orchestration-tag-too-long = हर खूबी ज़्यादा से ज़्यादा { $max } कैरेक्टर की हो सकती है।
orchestration-note = नोट
orchestration-note-example = जैसे: Rust के रिव्यू में अच्छा
orchestration-model-reset = बिल्ट-इन पर वापस जाएँ
orchestration-model-clear = लिखा हुआ मिटाएँ

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = जब इस्तेमाल की सीमा पूरी होने वाली हो
orchestration-limits-about = सीमा का कितना हिस्सा इस्तेमाल होने पर किसी दूसरे मॉडल पर स्विच किया जाए, ताकि सीमा पूरी होने से काम न रुके। सौंपा गया काम अपने-आप स्विच होता है, जबकि ऑर्केस्ट्रेटर को स्विच करने से पहले आपसे पूछा जाता है। यह सेटिंग हर डिवाइस पर एक जैसी रहती है।
orchestration-limits-worker = सौंपा गया काम
orchestration-limits-worker-about = इतना इस्तेमाल होने पर काम अपने-आप रोल के अगले विकल्प को मिल जाता है
orchestration-limits-commander-about = इतना इस्तेमाल होने पर बातचीत में आपसे पूछा जाता है कि किसी दूसरे मॉडल को हैंडओवर करना है या नहीं
orchestration-limits-default = { $share }% (डिफ़ॉल्ट)
