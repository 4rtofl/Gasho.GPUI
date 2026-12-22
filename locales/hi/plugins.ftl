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
plugins-permissions = अनुमतियाँ: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = यह किसी वर्किंग सर्वर पर नहीं चल रहा है।
plugins-old-daemon = एक वर्किंग सर्वर का gasho-daemon पुराना है।
plugins-not-in-catalog = यह GashoPlugins के कैटलॉग में नहीं है।
plugins-absorbed = यह अब Gasho का हिस्सा है। प्लगइन हटा दें।
plugins-two-themes = दो या उससे ज़्यादा थीम चालू हैं और इनमें से { $theme } इस्तेमाल हो रही है। जो थीम इस्तेमाल नहीं करते, उन्हें बंद करें।
plugins-version-needs-api = { $version } के लिए API { $api } चाहिए।
plugins-needs-api = यह इस Gasho में नहीं चल सकता (प्लगइन API { $api } चाहिए)।
plugins-disabled = यह बंद है।
plugins-in-development = डेवलपमेंट में (फ़ोल्डर से लिंक किया गया)
plugins-web-part = इसका स्क्रीन में जुड़ने वाला हिस्सा Gasho के डेस्कटॉप ऐप में नहीं चलता (उसके लिए ब्राउज़र में Gasho इस्तेमाल करें)।

## Its detail

plugins-asks-nothing = सेशन या worktree पर कोई कार्रवाई नहीं करता
plugins-where = कहाँ चलता है
plugins-where-everywhere = ऐप में और हर वर्किंग सर्वर पर
plugins-where-app = सिर्फ़ ऐप में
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
plugins-waiting = एक दूसरा बदलाव अभी चल रहा है।
plugins-is-missing = प्लगइन इंस्टॉल नहीं है।
plugins-is-disabled = प्लगइन बंद है।
plugins-api-unsupported = प्लगइन API के इस वर्शन का सपोर्ट नहीं है।
plugins-result-unknown = Gasho सर्वर से कनेक्शन टूट गया, इसलिए नतीजा पता नहीं है।
