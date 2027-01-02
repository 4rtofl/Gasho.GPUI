# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = सेटिंग
settings-none-found = इससे मेल खाती कोई सेटिंग नहीं है।
settings-agents-heading = नए सेशन के लिए डिफ़ॉल्ट
settings-agents = एजेंट

## 一般

settings-general = सामान्य
settings-general-value-on = Ctrl+Enter से भेजें: चालू
settings-general-value-off = Ctrl+Enter से भेजें: बंद
settings-general-words = Ctrl+Enter से भेजें Enter Return नई लाइन लाइन ब्रेक मैसेज भेजना

settings-ctrl-enter-send = Ctrl+Enter से भेजें
settings-ctrl-enter-send-description = चालू होने पर, मैसेज बॉक्स में Enter से नई लाइन शुरू होती है और Ctrl+Enter (macOS पर ⌘+Enter) से मैसेज भेजा जाता है। बंद होने पर, Enter से मैसेज भेजा जाता है और Shift+Enter से नई लाइन शुरू होती है। यह सेटिंग सिर्फ़ इस डिवाइस के लिए है।
settings-ctrl-enter-send-not-saved = मैसेज भेजने का तरीका सेव नहीं हो सका। { $error }

## 表示

settings-display = डिस्प्ले
settings-display-value = बातचीत का टेक्स्ट { $size }px
settings-display-words = बातचीत के टेक्स्ट का साइज़ फ़ॉन्ट अक्षर नमूना डिफ़ॉल्ट पर रीसेट करें

settings-theme = थीम
settings-theme-description = पूरी स्क्रीन के रंग। जब तक आप कोई थीम नहीं चुनते, तब तक आपके चालू किए हुए थीम प्लगइन के रंग दिखते हैं। यह सेटिंग सिर्फ़ इस डिवाइस के लिए है।
settings-theme-gasho = Gasho (डिफ़ॉल्ट)
settings-theme-light = लाइट
settings-theme-not-saved = थीम सेव नहीं हो सकी। { $error }
settings-theme-plugin-note = थीम “सेटिंग” में “डिस्प्ले” के नीचे चुनी जा सकती है।
settings-theme-words = थीम रंग कलर स्कीम

settings-island-header = हेडर को Dynamic Island के रूप में दिखाएँ
settings-island-header-description = सेशन की स्क्रीन का हेडर Dynamic Island के रूप में बातचीत के ऊपर तैरता है। आम तौर पर यह सिमटा रहता है और इस पर पॉइंटर ले जाने पर खुलता है। यह सेटिंग सिर्फ़ इस डिवाइस के लिए है।
settings-island-header-not-saved = हेडर की सेटिंग सेव नहीं हो सकी। { $error }

settings-text-size = बातचीत के टेक्स्ट का साइज़
settings-text-size-description = सेशन स्क्रीन पर बातचीत का टेक्स्ट। मैसेज बॉक्स का टेक्स्ट नहीं बदलता। यह सेटिंग सिर्फ़ इस डिवाइस के लिए है।
settings-text-size-description-plugins = सेशन स्क्रीन पर बातचीत का टेक्स्ट और प्लगइन की स्क्रीन पर पढ़ा जाने वाला टेक्स्ट। मैसेज बॉक्स और बटन का टेक्स्ट नहीं बदलता। यह सेटिंग सिर्फ़ इस डिवाइस के लिए है।
settings-text-size-standard = { " " }(डिफ़ॉल्ट)
settings-text-size-reset = डिफ़ॉल्ट पर रीसेट करें
settings-text-size-smaller = छोटा करें
settings-text-size-larger = बड़ा करें
settings-text-size-sample = नमूना
settings-text-size-not-saved = टेक्स्ट का साइज़ सेव नहीं हो सका। { $error }

settings-sample-request = लॉगिन बटन कभी-कभी दबता नहीं है। वजह पता करके इसे ठीक करें
settings-sample-cause = वजह वह शर्त थी जो बटन को बंद कर देती है। ईमेल पते के आगे या पीछे **स्पेस** होने पर उसे गलत मान लिया जाता था।
settings-sample-trimmed = अब जाँच से पहले पते के आगे और पीछे के स्पेस हटा दिए जाते हैं
settings-sample-tested = `LoginForm` का एक टेस्ट जोड़ा

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = “{ $title }” के बारे में

## 通知

settings-notifications = नोटिफ़िकेशन
settings-notifications-on = चालू · { $count } तरह के
settings-notifications-off = बंद
settings-notifications-words = घंटी डेस्कटॉप नोटिफ़िकेशन सूचना इस डिवाइस पर सूचित करें होम पर नोटिफ़िकेशन पूरा हुआ आपका इंतज़ार इनपुट के लिए तैयार गड़बड़ी

settings-notify = इस डिवाइस पर सूचित करें
settings-notify-description = Gasho के चलते समय, सिस्टम नोटिफ़िकेशन में सिर्फ़ सेशन का नाम और नोटिफ़िकेशन का प्रकार दिखता है, बातचीत की सामग्री कभी नहीं। जब Gasho सामने खुला हो, तब इस डिवाइस पर सूचित नहीं किया जाता। यह सेटिंग सिर्फ़ इस डिवाइस के लिए है।
settings-notify-choose = इसे चालू करके चुनें कि आपको किन चीज़ों की सूचना चाहिए।
settings-notify-not-saved = नोटिफ़िकेशन की सेटिंग सेव नहीं हो सकीं। { $error }
settings-notify-not-shown = इस डिवाइस पर नोटिफ़िकेशन नहीं दिखाया जा सका: { $why }

settings-home-notify = होम पर नोटिफ़िकेशन
settings-home-notify-description = वे प्रकार जो होम की सूची में, “होम” के बगल की संख्या में और साइडबार व टैब की घंटियों पर दिखते हैं। जो प्रकार आप बंद करते हैं, उनके नोटिफ़िकेशन भी रखे जाते हैं। इस डिवाइस पर कौन-से नोटिफ़िकेशन आएँगे, यह “इस डिवाइस पर सूचित करें” से तय होता है। यह सेटिंग हर डिवाइस पर एक जैसी रहती है।

settings-notify-done = पूरा हुआ
settings-notify-done-note = जब एजेंट अपना जवाब पूरा कर ले
settings-notify-permission = आपका इंतज़ार
settings-notify-permission-note = जब अनुमति के अनुरोध, सवाल या योजना पर आपके जवाब की ज़रूरत हो
settings-notify-idle = इनपुट के लिए तैयार
settings-notify-idle-note = जब जवाब के बाद कुछ देर तक कोई इनपुट न मिले
settings-notify-error = गड़बड़ी
settings-notify-error-note = जब कोई सेशन गड़बड़ी की वजह से रुक जाए

## The agents' defaults

settings-agent-default = { $agent } का डिफ़ॉल्ट
settings-no-effort = कोई Effort नहीं
settings-claude-words = डिफ़ॉल्ट एजेंट डिफ़ॉल्ट मॉडल डिफ़ॉल्ट Effort Opus Fable Sonnet Haiku
settings-agent-words = डिफ़ॉल्ट एजेंट मॉडल Effort
settings-qwen-words = डिफ़ॉल्ट एजेंट मॉडल Effort बिना सोचे
settings-defaults-words = डिफ़ॉल्ट एजेंट मॉडल Effort कीमत

settings-default-agent = इसे डिफ़ॉल्ट एजेंट बनाएँ
settings-default-agent-claude = “+” से Claude Code शुरू होता है। किसी दूसरे एजेंट को डिफ़ॉल्ट बनाने पर यह बंद हो जाता है। यह सेटिंग हर डिवाइस पर एक जैसी रहती है।
settings-default-agent-other = “+” से { $agent } शुरू होता है। जिस वर्किंग सर्वर पर { $agent } इस्तेमाल नहीं किया जा सकता, वहाँ Claude Code शुरू होता है। वापस Claude Code पर जाने के लिए इसे बंद करें। यह सेटिंग हर डिवाइस पर एक जैसी रहती है।
settings-defaults-agent = डिफ़ॉल्ट एजेंट
settings-defaults-agent-description = “+” से शुरू होने वाला एजेंट। जिस वर्किंग सर्वर पर आपका चुना एजेंट इस्तेमाल नहीं किया जा सकता, वहाँ Claude Code शुरू होता है। यह सेटिंग हर डिवाइस पर एक जैसी रहती है।
settings-defaults-claude-description = नए Claude Code सेशन का मॉडल और Effort, चाहे सेशन स्क्रीन से शुरू हो, प्लगइन से या gasho-daemon session launch से। अगर मॉडल में यह Effort नहीं है, तो सेशन उस मॉडल के सबसे करीबी Effort से शुरू होता है। सेशन शुरू होने के बाद, सिर्फ़ उस सेशन के लिए दोनों को मैसेज बॉक्स में बदला जा सकता है। सेशन फिर से खोलने या फ़ोर्क करने पर यह लागू नहीं होता। यह सेटिंग हर डिवाइस पर एक जैसी रहती है।
settings-defaults-pick-model = मॉडल चुनें
settings-defaults-models = { $agent } के मॉडल
settings-defaults-price = इनपुट ${ $input } · आउटपुट ${ $output }
settings-defaults-model-missing = { $model }: { $why }।

settings-claude-model-description = नए Claude Code सेशन का मॉडल, चाहे सेशन स्क्रीन से शुरू हो, प्लगइन से या gasho-daemon session launch से। सेशन शुरू होने के बाद उसका मॉडल मैसेज बॉक्स में बदला जा सकता है। सेशन फिर से खोलने या फ़ोर्क करने पर यह लागू नहीं होता। यह सेटिंग हर डिवाइस पर एक जैसी रहती है।
settings-claude-effort-description = नए Claude Code सेशन का Effort। अगर मॉडल में यह Effort नहीं है, तो सेशन उस मॉडल के सबसे करीबी Effort से शुरू होता है। सेशन फिर से खोलने या फ़ोर्क करने पर यह लागू नहीं होता। यह सेटिंग हर डिवाइस पर एक जैसी रहती है।
settings-agent-model-description = नए { $agent } सेशन का मॉडल और Effort, चाहे सेशन स्क्रीन से शुरू हो, प्लगइन से या gasho-daemon session launch से। अगर वर्किंग सर्वर के { $agent } में इनमें से कोई एक नहीं है, तो सेशन उसके बिना शुरू होता है और स्क्रीन पर यह बताया जाता है। सेशन फिर से खोलने या फ़ोर्क करने पर यह लागू नहीं होता। यह सेटिंग हर डिवाइस पर एक जैसी रहती है।
settings-agent-model-description-near = नए { $agent } सेशन का मॉडल और Effort, चाहे सेशन स्क्रीन से शुरू हो, प्लगइन से या gasho-daemon session launch से। अगर वर्किंग सर्वर के { $agent } में यह मॉडल नहीं है, तो सेशन उसके बिना शुरू होता है। अगर मॉडल में यह Effort नहीं है, तो सबसे करीबी Effort इस्तेमाल होता है। दोनों ही हाल में स्क्रीन पर यह बताया जाता है। सेशन फिर से खोलने या फ़ोर्क करने पर यह लागू नहीं होता। यह सेटिंग हर डिवाइस पर एक जैसी रहती है।

settings-model-own = जो वर्किंग सर्वर के { $agent } में सेट है
settings-model-not-listed = सूची में नहीं है
settings-model-not-anywhere = किसी भी वर्किंग सर्वर की सूची में नहीं है
settings-model-not-on-pro = Pro प्लान में उपलब्ध नहीं है
settings-more-models = अन्य मॉडल
settings-no-fable-on-pro = Pro प्लान वाले वर्किंग सर्वर पर Fable इस्तेमाल नहीं किया जा सकता। डिफ़ॉल्ट मॉडल Fable होने पर भी, वहाँ सेशन Claude Code के डिफ़ॉल्ट मॉडल से शुरू होते हैं।
settings-no-models-yet = { $agent } का कोई सेशन खोलने पर, यहाँ { $agent } के मॉडल में से चुना जा सकता है।

settings-claude-effort-own = वर्किंग सर्वर के Claude Code की सेटिंग (effortLevel) से शुरू होता है।
settings-agent-effort-own = { $agent } की सेटिंग से शुरू होता है।
settings-model-without-effort = { $model } में Effort के स्तर नहीं हैं।
settings-effort-none = बिना सोचे
settings-effort-none-note = सोचे बिना जवाब देता है
settings-effort-minimal-note = बहुत कम सोचकर जवाब देता है
settings-effort-ultra-note = सबसे ज़्यादा सोचता है और काम को खुद ही हिस्सों में बाँटता है

settings-default-model-gone = डिफ़ॉल्ट मॉडल “{ $model }” किसी भी वर्किंग सर्वर पर { $agent } की सूची में नहीं है। उसकी जगह सेशन { $agent } के अपने डिफ़ॉल्ट मॉडल से शुरू होते हैं।
settings-default-effort-without = { $model } में Effort के स्तर नहीं हैं। सेशन डिफ़ॉल्ट Effort “{ $effort }” के बिना शुरू होते हैं।
settings-default-effort-near = { $model } में डिफ़ॉल्ट Effort “{ $effort }” नहीं है। सेशन उसके सबसे करीबी Effort से शुरू होते हैं।
settings-default-effort-not-on-model = डिफ़ॉल्ट Effort “{ $effort }” को { $model } के साथ इस्तेमाल नहीं किया जा सकता। उसकी जगह सेशन { $agent } के अपने डिफ़ॉल्ट Effort से शुरू होते हैं।
settings-default-effort-not-on-any = डिफ़ॉल्ट Effort “{ $effort }” को { $agent } के किसी भी मॉडल के साथ इस्तेमाल नहीं किया जा सकता। उसकी जगह सेशन { $agent } के अपने डिफ़ॉल्ट Effort से शुरू होते हैं।

## サイドバー

settings-sidebar = साइडबार
settings-sidebar-value-no-headings = worktree की कोई हेडिंग नहीं
settings-sidebar-value-headings = worktree की { $count } हेडिंग
settings-sidebar-value-items = { $count } आइटम · छिपे: { $hidden }
settings-sidebar-words = worktree की हेडिंग आपके बनाए स्टेटस साइडबार के आइटम क्रम बदलें अन्य टूल मूल क्रम वापस लाएँ

settings-item-look = साइडबार के आइटम कैसे दिखें
settings-item-look-description = साइडबार में ऊपर, “होम” से “सेटिंग” तक के आइटम किस तरह दिखते हैं। यह सेटिंग सिर्फ़ इस डिवाइस के लिए है।
settings-item-look-names = नाम के साथ
settings-item-look-standard = (डिफ़ॉल्ट)
settings-item-look-tiles = सिर्फ़ आइकॉन
settings-item-look-not-saved = यह सेव नहीं हो सका कि साइडबार के आइटम कैसे दिखें। { $error }
settings-item-look-words = साइडबार के आइटम कैसे दिखें नाम के साथ सिर्फ़ आइकॉन टाइल

settings-items = साइडबार के आइटम
settings-items-description = क्रम बदलने के लिए ड्रैग करें या ↑↓ इस्तेमाल करें। प्लगइन के जोड़े आइटम को साइडबार से छिपाने के लिए उसे बंद करें; वह “सेटिंग” के ऊपर “अन्य टूल” से खोला जा सकता है। यह सेटिंग हर डिवाइस पर एक जैसी रहती है।
settings-items-reset = मूल क्रम वापस लाएँ
settings-items-drag = क्रम बदलने के लिए ड्रैग करें
settings-items-show = साइडबार में { $item } दिखाएँ
settings-items-of-gasho = Gasho का हिस्सा
settings-items-of-plugin = { $plugin } प्लगइन
settings-items-of-plugin-hidden = { $plugin } प्लगइन · “अन्य टूल” में
settings-items-more = अन्य टूल
settings-items-more-holds = { $count ->
    [one] इसमें { $count } छिपा आइटम है। हमेशा “सेटिंग” के ऊपर रहता है
   *[other] इसमें { $count } छिपे आइटम हैं। हमेशा “सेटिंग” के ऊपर रहता है
}
settings-items-more-empty = सिर्फ़ तब दिखता है जब कोई आइटम छिपा हो
settings-items-last = हमेशा सबसे आखिर में

settings-headings = worktree की हेडिंग
settings-headings-description = वे हेडिंग जो साइडबार में worktree के ग्रुप “आपके बनाए स्टेटस” के आधार पर बनाने पर दिखती हैं। इन्हें इसी क्रम में देखने के लिए, साइडबार में worktree की सूची का ▤ मेन्यू खोलें और ग्रुप का आधार “आपके बनाए स्टेटस” चुनें। worktree को किसी हेडिंग में डालने के लिए उसे उस हेडिंग पर ड्रैग करें। जो worktree किसी हेडिंग में नहीं रखे गए हैं या जिनकी हेडिंग मिटा दी गई है, वे आखिर में “अन्य” के नीचे दिखते हैं। हेडिंग और उनमें रखे worktree हर डिवाइस पर एक जैसे रहते हैं।
settings-headings-count = { $count } हेडिंग
settings-headings-none = अभी कोई हेडिंग नहीं है। सभी worktree “अन्य” के नीचे दिखते हैं।
settings-headings-add = हेडिंग जोड़ें
settings-headings-delete = मिटाएँ
settings-headings-too-long = हेडिंग का नाम ज़्यादा से ज़्यादा { $max } कैरेक्टर का हो सकता है।
settings-move-up = ऊपर ले जाएँ
settings-move-down = नीचे ले जाएँ

## プラグイン

settings-plugins = प्लगइन
settings-plugins-words = प्लगइन की सेटिंग
settings-orchestration-words = ऑर्केस्ट्रेटर हर रोल के मॉडल विकल्प Effort रोल जोड़ें इस्तेमाल की सीमा पूरी होने वाली मॉडल की खूबियाँ डिफ़ॉल्ट पर रीसेट करें

## バージョン

settings-versions = वर्शन
settings-versions-words = वर्शन संस्करण gasho-hub gasho-daemon gasho-gpui प्लगइन API कॉपी अपडेट
settings-versions-hub = Gasho सर्वर (gasho-hub)
settings-versions-build = ऐप का बिल्ड
settings-versions-plugin-api = प्लगइन API
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = प्लगइन API { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = वर्शन कॉपी करें
settings-versions-copied = कॉपी हो गया
settings-versions-update = { $version } पर अपडेट करें
settings-versions-newer = { $version } आ गया है
settings-versions-open-updates = “डिवाइस” स्क्रीन पर अपडेट खोलें

## ログ

settings-logs = लॉग
settings-logs-words = रन लॉग रिकॉर्ड गड़बड़ी चेतावनी एक्सपोर्ट
settings-logs-source = किसका लॉग देखना है
settings-logs-level = लेवल
settings-logs-level-all = सभी लेवल
settings-logs-level-info = जानकारी और उससे ऊपर
settings-logs-level-warn = चेतावनी और उससे ऊपर
settings-logs-level-error = सिर्फ़ गड़बड़ियाँ
settings-logs-since = पहला दिन
settings-logs-since-all = शुरुआत से
settings-logs-since-day = शुरू: { $day }
settings-logs-until = आख़िरी दिन
settings-logs-until-all = सबसे नए तक
settings-logs-until-day = आख़िर: { $day }
settings-logs-search = शब्दों से फ़िल्टर करें
settings-logs-refresh = रीफ़्रेश करें
settings-logs-export = एक्सपोर्ट करें
settings-logs-offline = कनेक्ट न होने की वजह से लॉग नहीं पढ़ा जा सकता।
settings-logs-outdated = लॉग पढ़ने के लिए अपडेट करें: { $programs }
settings-logs-off = सेटिंग में लॉग रखना बंद है।
settings-logs-unreadable = लॉग नहीं पढ़ा जा सका।
settings-logs-no-answer = कोई जवाब नहीं आया।
settings-logs-none = कोई लाइन मेल नहीं खाती।
settings-logs-empty = अभी कोई लॉग नहीं है।
settings-logs-end = इससे पुराना कोई लॉग नहीं है।
settings-logs-searched = यहाँ तक कोई लाइन मेल नहीं खाती।
settings-logs-search-on = और खोजें
settings-logs-skipped = जो लाइनें नहीं पढ़ी जा सकीं: { $count }
settings-logs-saved = सेव हो गई: { $file }
settings-logs-not-saved = सेव नहीं हो सकी: { $error }

## モニタ

settings-monitor = मॉनिटर
settings-monitor-words = हार्डवेयर मॉनिटर CPU GPU मेमोरी डिस्क नेटवर्क लोड इस्तेमाल
settings-monitor-every = हर 2 सेकंड में अपडेट
settings-monitor-outdated = इसे देखने के लिए gasho-daemon और Gasho सर्वर अपडेट करें।
settings-monitor-outdated-direct = इसे देखने के लिए gasho-daemon अपडेट करें।
settings-monitor-behind = विंडो के पीछे रहने तक अपडेट रुका रहता है।
settings-monitor-stopped = अपडेट रुक गया है।
settings-monitor-cores = { $count } कोर
settings-monitor-load = लोड { $load }
settings-monitor-disk = डिस्क
settings-monitor-network = नेटवर्क
settings-monitor-read = रीड { $speed }
settings-monitor-written = राइट { $speed }
settings-monitor-received = प्राप्त { $speed }
settings-monitor-sent = भेजा { $speed }
settings-monitor-speed = { $amount }/से॰
settings-monitor-highest = अधिकतम { $speed }
settings-monitor-graph = पिछले 5 मिनट: { $values }
settings-monitor-range = { $low } से { $high }
settings-monitor-gpus-unreadable = GPU की वैल्यू नहीं पढ़ी जा सकतीं
settings-monitor-no-gpu = कोई GPU नहीं है
settings-monitor-gpu-driver = nvidia-smi उपलब्ध नहीं है, इसलिए इस्तेमाल नहीं पढ़ा जा सकता
settings-monitor-gpu-permission = अनुमति नहीं है, इसलिए इस्तेमाल नहीं पढ़ा जा सकता
settings-monitor-gpu-unsupported = इस GPU का इस्तेमाल नहीं पढ़ा जा सकता
settings-monitor-unreadable = नहीं पढ़ा जा सकता
settings-monitor-disk-space-unreadable = इस्तेमाल की गई जगह नहीं पढ़ी जा सकती
settings-monitor-disk-speed-unreadable = रीड और राइट की स्पीड नहीं पढ़ी जा सकती

## Errors

settings-file-missing = सेटिंग फ़ाइल नहीं मिली।
settings-not-saved = सेव नहीं हो सका: { $error }
settings-refused = Gasho सर्वर ने इसे अस्वीकार कर दिया।
settings-no-answer = कोई जवाब नहीं आया।
