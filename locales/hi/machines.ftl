# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App अपडेट किया जा सकता है
machines-can-update-both =
    { $count ->
        [one] Gasho App और { $count } मशीन अपडेट की जा सकती हैं
       *[other] Gasho App और { $count } मशीनें अपडेट की जा सकती हैं
    }
machines-can-update =
    { $count ->
        [one] { $count } मशीन अपडेट की जा सकती है
       *[other] { $count } मशीनें अपडेट की जा सकती हैं
    }
machines-update-all = सभी अपडेट करें
machines-checking = सबसे नए वर्शन की जाँच हो रही है
machines-all-latest = सब कुछ अप-टू-डेट है
machines-updating = अपडेट हो रहा है
machines-restarting = रीस्टार्ट हो रहा है
machines-coming = Daemon इंस्टॉल हो रहा है

## The page of a machine

machines-not-reached = अगर बिजली और नेटवर्क ठीक हैं, तो Daemon को रीस्टार्ट करें।
machines-restart = Daemon रीस्टार्ट करें
machines-software = सॉफ़्टवेयर
machines-screen = स्क्रीन कंट्रोल
machines-connection = कनेक्शन और वर्शन
machines-edit = बदलाव करें
machines-unregister-title = “{ $name }” का रजिस्ट्रेशन हटाएँ?

## The devices that are no machine

machines-devices = अन्य डिवाइस
machines-device-add = डिवाइस जोड़ें
machines-devices-none = कोई डिवाइस रजिस्टर नहीं है।
machines-device-add-title = डिवाइस जोड़ें
machines-device-add-note = नए डिवाइस पर Gasho खोलें और रिले सर्वर का पता और यह कोड डालें।
machines-device-address = पता
machines-device-code = रजिस्ट्रेशन कोड

## Updating (src/ui/trial/update_together.rs)

machines-update-to = { $version } पर अपडेट करें?
machines-update-one = { $name } को { $version } पर अपडेट करें?
machines-update-one-close = { $name } को { $version } पर अपडेट करें?
machines-update-lock = अपडेट पूरा होने तक (1–2 मिनट) Gasho इस्तेमाल नहीं किया जा सकता।
machines-update-goes-on = सेशन चलते रहते हैं।
machines-update-app-last = आखिर में Gasho App फिर से खुलता है।

## The category of the settings (src/ui/settings/nav.rs)

machines-words = मशीन अपडेट Gasho App Daemon Senju एजेंट लॉग इन रजिस्ट्रेशन कोड
machines-shown-once-connected = रिले सर्वर से कनेक्ट होने पर दिखेगा।
machines-none = अभी कोई मशीन नहीं है
machines-count = { $count ->
    [one] { $count } मशीन
   *[other] { $count } मशीनें
}
machines-lost-relay = रिले सर्वर से कनेक्ट नहीं हो पा रहा है
machines-offline = रिले सर्वर से कनेक्ट नहीं है
machines-db-failing = रिले सर्वर अपने डेटाबेस में लिख नहीं पा रहा है
machines-does-not-check = यह रिले सर्वर सबसे नए वर्शन की जाँच नहीं करता
machines-lost-note = इसे रीस्टार्ट हुए 2 मिनट से ज़्यादा हो गए हैं और अब भी इससे कनेक्ट नहीं हो पा रहा है। मशीन का लॉग देखें।
machines-lost-relay-note = इसे रीस्टार्ट हुए 2 मिनट से ज़्यादा हो गए हैं और अब भी इससे कनेक्ट नहीं हो पा रहा है। रिले सर्वर की मशीन पर लॉग देखें।
machines-db-failed = { $elapsed } से डेटाबेस (hub.db) में लिखा नहीं जा पा रहा है (पिछली नाकाम कोशिश: { $ago })। स्क्रीन अपडेट होती रहती हैं और काम भी करती हैं, लेकिन इस दौरान इवेंट, नोटिफ़िकेशन और कार्रवाइयाँ रिकॉर्ड नहीं होतीं। देखें कि रिले सर्वर की मशीन पर डिस्क में कितनी जगह खाली है और hub.db में लिखा जा सकता है या नहीं।
machines-agy-needs-relay = इसे इस्तेमाल करने के लिए रिले सर्वर को { $version } या उसके बाद के वर्शन पर अपडेट करें
machines-update-relay-title = रिले सर्वर को { $version } पर अपडेट करें?
machines-revert-relay-title = रिले सर्वर के वर्शन { $version } पर वापस जाएँ?
machines-restart-note = सेशन चलते रहते हैं। रीस्टार्ट के दौरान (करीब 10 सेकंड) Gasho को इस मशीन से कोई जानकारी नहीं मिलती।

machines-gassho-on = Gassho मोड चालू
machines-gassho-turn-off = बंद करें
machines-gassho-switched-on = Gassho मोड चालू हो गया। जवाबों में इमोजी के तौर पर सिर्फ़ 🙏 रहेगा।
machines-gassho-switched-off = Gassho मोड बंद हो गया।
machines-gassho-not-saved = Gassho मोड की सेटिंग सेव नहीं हो सकी। { $error }
