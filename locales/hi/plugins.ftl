# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = प्लगइन
plugins-search = नाम या सुविधा से खोजें
plugins-tab-installed = इंस्टॉल किए गए
plugins-tab-find = ब्राउज़ करें
plugins-tab-updates = अपडेट
plugins-none-match = इससे मेल खाता कोई प्लगइन नहीं है।
plugins-none-to-update = अपडेट करने के लिए कोई प्लगइन नहीं है।
plugins-none-installed = अभी कोई प्लगइन इंस्टॉल नहीं है।
plugins-no-catalog = GashoPlugins का कोई कैटलॉग नहीं है।
plugins-catalog-loading = कैटलॉग लोड हो रहा है…
plugins-catalog-empty = GashoPlugins में कोई प्लगइन नहीं है।
plugins-catalog-not-loaded = कैटलॉग अभी लोड नहीं हुआ है।
plugins-on-server = Gasho सर्वर पर इंस्टॉल किए गए प्लगइन।
plugins-catalog-failed = कैटलॉग लोड नहीं हो सका: { $why }

## Updating them all

plugins-update-all = सभी अपडेट करें ({ $count })
plugins-updating-all = अपडेट हो रहा है ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count } प्लगइन अपडेट करें?
plugins-update-all-how = नए वर्शन GashoPlugins से डाउनलोड होते हैं और एक-एक करके पुराने की जगह लेते हैं। हर नया वर्शन खुली स्क्रीन पर और gasho-daemon में तुरंत चलने लगता है।
plugins-update-all-failed-one = जो प्लगइन अपडेट नहीं हो पाता, वह पहले जैसा ही रहता है और बाकी अपडेट होते रहते हैं।
plugins-update-all-leaving = यह स्क्रीन छोड़ने पर, उस समय अपडेट हो रहा प्लगइन पूरा होता है, लेकिन उसके बाद वाले अपडेट नहीं होते।
plugins-confirm-update = अपडेट करें

## A card and its button

plugins-actions = { $count ->
    [one] { $count } कार्रवाई
   *[other] { $count } कार्रवाइयाँ
}
plugins-asks = यह Gasho से क्या करवाता है
plugins-runs = यह कौन-से कमांड चलाता है
plugins-install = इंस्टॉल करें
plugins-installing = इंस्टॉल हो रहा है…
plugins-installed = इंस्टॉल हो गया
plugins-is-installed = इंस्टॉल है
plugins-update = अपडेट करें
plugins-updating = अपडेट हो रहा है…
plugins-updated = अपडेट हो गया

## What a plugin may do, one to a line

plugins-may-input = सेशन में मैसेज भेजना
plugins-may-launch = सेशन शुरू करना
plugins-may-remove-session = सेशन मिटाना
plugins-may-remove-worktree = worktree मिटाना
plugins-may-notification = सेशन के नोटिफ़िकेशन पाना
plugins-may-terminal = टर्मिनल खोलना
plugins-may-process = कमांड चलाना
plugins-may-github-read = GitHub से पढ़ना
plugins-may-github-write = GitHub पर लिखना
plugins-may-files-read = रिपॉज़िटरी की फ़ाइलें पढ़ना
plugins-may-session-read = सेशन की बातचीत पढ़ना
plugins-may-session-ask = सेशन की कॉपी में सवाल पूछना
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = अनुमतियाँ: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = यह किसी वर्किंग सर्वर पर नहीं चल रहा है।
plugins-old-daemon = एक वर्किंग सर्वर का gasho-daemon पुराना है।
plugins-old-daemons = { $servers } का gasho-daemon पुराना है, इसलिए यह वर्शन वहाँ नहीं चलेगा। पहले gasho-daemon अपडेट करें।
plugins-old-daemons-of-all = { $servers } का gasho-daemon पुराना है, इसलिए इन प्लगइन के नए वर्शन वहाँ नहीं चलेंगे: { $plugins }। पहले gasho-daemon अपडेट करें।
plugins-not-in-catalog = यह GashoPlugins के कैटलॉग में नहीं है।
plugins-absorbed = यह अब Gasho का हिस्सा है। प्लगइन हटा दें।
plugins-two-themes = दो या उससे ज़्यादा थीम चालू हैं और इनमें से { $theme } इस्तेमाल हो रही है। जो थीम इस्तेमाल नहीं करते, उन्हें बंद करें।
plugins-version-needs-api = { $version } के लिए API { $api } चाहिए।
plugins-needs-api = यह इस Gasho में नहीं चल सकता (प्लगइन API { $api } चाहिए)।
plugins-disabled = यह बंद है।
plugins-in-development = डेवलपमेंट में (फ़ोल्डर से लिंक किया गया)
plugins-web-part = इसका स्क्रीन में जुड़ने वाला हिस्सा Gasho के डेस्कटॉप ऐप में नहीं चलता (उसके लिए ब्राउज़र में Gasho इस्तेमाल करें)।
plugins-component-views = इसका स्क्रीन में जुड़ने वाला हिस्सा इस Gasho में नहीं चलता (यह Gasho Canary में चलता है)।

## Its detail

plugins-asks-nothing = सेशन या worktree पर कोई कार्रवाई नहीं करता
plugins-where = कहाँ चलता है
plugins-where-everywhere = ऐप में और हर वर्किंग सर्वर पर
plugins-where-app = सिर्फ़ ऐप में
plugins-where-hub = ऐप में और Gasho सर्वर पर
plugins-where-hub-and-everywhere = ऐप में, Gasho सर्वर पर और हर वर्किंग सर्वर पर
plugins-where-unknown = यह ऐप के बाहर भी चल सकता है
plugins-open-settings = इस प्लगइन की सेटिंग खोलें
plugins-enabled-at-once = इंस्टॉल होते ही यह चालू हो जाता है।
plugins-detail-installing = इंस्टॉल हो रहा है…
plugins-detail-updating = अपडेट हो रहा है…
plugins-detail-changing = बदला जा रहा है…
plugins-update-to = v{ $version } पर अपडेट करें
plugins-enable = चालू करें
plugins-disable = बंद करें
plugins-remove = हटाएँ
plugins-remove-link = हटाएँ (लिंक मिटाएँ)
plugins-disabled-everywhere = यह बंद है, इसलिए किसी भी वर्किंग सर्वर पर नहीं चल रहा है।
plugins-no-working-servers = अभी कोई वर्किंग सर्वर रजिस्टर नहीं है।

## How its part on a working server stands

plugins-state-running = चल रहा है
plugins-state-stopped = शुरू हो रहा है
plugins-state-off = बंद
plugins-state-old = gasho-daemon पुराना है
plugins-state-failed = फ़ेल हुआ

## Before it is installed

plugins-install-ask = { $name } इंस्टॉल करें?
plugins-version-description = { $version } · { $description }
plugins-install-note = इंस्टॉल होते ही यह चालू हो जाता है। प्लगइन उन्हीं अनुमतियों के साथ चलते हैं जो Gasho की अपनी स्क्रीन के पास हैं।
plugins-install-servers = वर्किंग सर्वर पर चलने वाला हिस्सा सभी वर्किंग सर्वर पर चलता है, बाद में रजिस्टर किए जाने वाले सर्वर पर भी।

## Removing it, with 元に戻す

plugins-removed = { $name } को हटाया गया
plugins-restored = { $name } को वापस लाया गया

## Its settings

plugins-setting-shared = सभी डिवाइस के लिए एक ही सेटिंग
plugins-not-a-number = कोई संख्या डालें।

## Errors

plugins-not-installed-now = इंस्टॉल नहीं हो सका।
plugins-not-updated = अपडेट नहीं हो सका।
plugins-not-updated-to = { $version } पर अपडेट नहीं हो सका।
plugins-not-removed = हटाया नहीं जा सका।
plugins-failed-why = { $failed } { $why }
plugins-is-missing = प्लगइन इंस्टॉल नहीं है।
plugins-is-disabled = प्लगइन बंद है।
plugins-api-unsupported = प्लगइन API के इस वर्शन का सपोर्ट नहीं है।

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = इस प्लगइन में ऐसा कोई कंपोनेंट (app) नहीं है जो ऐप में चलता हो।
plugins-part-newer-api = यह Gasho प्लगइन API { $api } तक के app वाले हिस्से ही चला सकता है (इस प्लगइन के लिए { $wanted } चाहिए)।
plugins-part-disabled = { $name } बंद है।
plugins-part-unavailable = इस मशीन पर app वाले हिस्से नहीं चल सकते।
plugins-part-not-here = प्लगइन के app वाले हिस्से इस स्क्रीन पर नहीं चल सकते।
plugins-part-no-wasmtime = wasmtime तैयार नहीं किया जा सका: { $error }
plugins-part-no-thread = प्लगइन का थ्रेड शुरू नहीं किया जा सकता: { $error }
plugins-part-no-runtime = प्लगइन चलाने की व्यवस्था नहीं बनाई जा सकती: { $error }
plugins-part-stopped = प्लगइन रुक गया।
plugins-part-panicked = प्लगइन चलाते समय Gasho में गड़बड़ी हुई, इसलिए प्लगइन को रोक दिया गया।
plugins-part-failed = कोई गड़बड़ी हुई। ज़्यादा जानकारी के लिए Gasho का लॉग देखें।
plugins-component-wrong-shape = कंपोनेंट सही फ़ॉर्मैट में नहीं है: { $error }
plugins-component-too-large = कंपोनेंट बहुत बड़ा है ({ $size } बाइट)।
plugins-component-unread = कंपोनेंट नहीं पढ़ा जा सका: { $error }
plugins-call-no-answer = Gasho सर्वर से जवाब नहीं मिला।
plugins-call-not-sent = Gasho सर्वर को भेजा नहीं जा सका।
plugins-call-bad-json = वैल्यू JSON नहीं है।
plugins-log-call = { $name }: { $method }
plugins-view-missing = यह व्यू अब मौजूद नहीं है। इसे फिर से खोलें।
plugins-view-unknown-part = Gasho का यह वर्शन इस हिस्से को नहीं दिखा सकता
plugins-view-bad-tree = व्यू का ट्री सही फ़ॉर्मैट में नहीं है।
plugins-view-no-part = प्लगइन का जो हिस्सा यह स्क्रीन दिखाता है, वह अभी नहीं चल रहा है।
plugins-view-starting = शुरू हो रहा है…
plugins-view-old-daemon = इस वर्किंग सर्वर का gasho-daemon पुराना है, इसलिए यह प्लगइन नहीं चलाया जा सकता। gasho-daemon अपडेट करें।
plugins-view-part-failed = प्लगइन नहीं चलाया जा सका।
plugins-view-server-missing = इस स्क्रीन का वर्किंग सर्वर नहीं मिला।
plugins-view-server-offline = { $server } से कनेक्ट नहीं है, इसलिए यह स्क्रीन नहीं दिखाई जा सकती।
plugins-view-unusable = यह स्क्रीन नहीं दिखाई जा सकती, क्योंकि { $server } पर { $plugin } का इस्तेमाल नहीं किया जा सकता ({ $why })।
plugins-view-why-old = वहाँ चल रहा वर्शन इसे नहीं दिखा सकता
plugins-view-why-not-there = वहाँ इंस्टॉल नहीं है
plugins-view-too-many = प्लगइन की बहुत ज़्यादा स्क्रीन खुली हैं। बाकी स्क्रीन बंद करें।
plugins-view-timed-out = इसमें बहुत ज़्यादा समय लग रहा था, इसलिए इसे रोक दिया गया।
plugins-view-offline = वर्किंग सर्वर ऑफ़लाइन है। कनेक्ट होने पर काम वहीं से आगे बढ़ाया जा सकता है।
plugins-view-still-loading = स्क्रीन लोड हो रही है। थोड़ा रुककर फिर से कोशिश करें।
plugins-view-not-sent-why = भेजा नहीं जा सका। { $why }
plugins-view-hub-lost-unsent = Gasho सर्वर से कनेक्शन टूट गया, इसलिए भेजा नहीं जा सका।
plugins-view-server-lost = वर्किंग सर्वर से कनेक्शन टूट गया, इसलिए नतीजा पता नहीं है।
plugins-view-server-lost-unsent = वर्किंग सर्वर से कनेक्शन टूट गया, इसलिए भेजा नहीं जा सका।
plugins-view-part-lost = प्लगइन रुक गया, इसलिए नतीजा पता नहीं है।
plugins-view-part-lost-unsent = प्लगइन रुक गया, इसलिए भेजा नहीं जा सका।
plugins-view-no-terminal = इस सेशन का टर्मिनल खुला नहीं है।
plugins-number-between = { $min } से { $max } तक की संख्या डालें।
plugins-number-at-least = { $min } या उससे बड़ी संख्या डालें।
plugins-number-at-most = { $max } या उससे छोटी संख्या डालें।
plugins-view-board-keys = ऐरो कुंजियों से खिसकाएँ और Enter से रखें। Esc दबाने पर यह अपनी जगह वापस चला जाता है।
plugins-view-menu = मेन्यू
plugins-view-details = विवरण
plugins-view-pick = चुनें
plugins-view-choose = कोई एक चुनें
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = { $name } को हटाएँ
plugins-view-lines-before = { $count ->
    [one] पिछली { $count } लाइन दिखाएँ
   *[other] पिछली { $count } लाइनें दिखाएँ
}
plugins-view-lines-after = { $count ->
    [one] बाकी { $count } लाइन दिखाएँ
   *[other] बाकी { $count } लाइनें दिखाएँ
}
plugins-view-bad-image = इसका फ़ॉर्मैट पढ़ा नहीं जा सकता
plugins-view-filter = फ़िल्टर करें
plugins-view-create = “{ $name }” बनाएँ
plugins-view-picker-loading = लोड हो रहा है…
plugins-view-picker-none = कुछ नहीं मिला।
plugins-view-picker-more = और भी हैं। नाम आगे टाइप करें।
plugins-view-picker-apply = लागू करें
plugins-view-unknown-server = वर्किंग सर्वर { $server } के बारे में जानकारी नहीं है।
plugins-view-no-session = यह सेशन ({ $id }) नहीं मिला। यह खत्म हो गया है या इसके वर्किंग सर्वर का gasho-daemon कनेक्ट नहीं है।
plugins-view-no-worktree = यह worktree ({ $path }) नहीं मिला।
plugins-view-one-talk = एक स्क्रीन पर सिर्फ़ एक बातचीत दिखाई जा सकती है।
plugins-view-not-managed = यह सेशन नहीं दिखाया गया है, क्योंकि इसे Gasho से शुरू नहीं किया गया था।
plugins-view-may-not-send = { $plugin } को सेशन में मैसेज भेजने की अनुमति नहीं है (gasho-plugin.json में permissions)।
plugins-view-talk-unread = बातचीत नहीं पढ़ी जा सकी: { $why }
plugins-view-talk-waits = आपका इंतज़ार है। सेशन की स्क्रीन पर जवाब दें।
plugins-view-talk-works = काम चल रहा है…
plugins-no-page = यह पेज मौजूद नहीं है।
plugins-no-panel = यह पैनल मौजूद नहीं है।
plugins-no-settings = सेटिंग की कोई स्क्रीन नहीं है।
plugins-no-tile = यह टाइल मौजूद नहीं है।
plugins-no-view = यह स्क्रीन मौजूद नहीं है।
plugins-not-on-server = यह प्लगइन Gasho सर्वर पर इंस्टॉल नहीं है।
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = “{ $session }” को दूसरी जगह नहीं ले जाया जा सका ({ $why })।
