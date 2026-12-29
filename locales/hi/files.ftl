# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = फ़ाइलें
files-new = नई फ़ाइल
files-new-tip = इस फ़ोल्डर में नई फ़ाइल बनाएँ
files-edit = एडिट करें
files-edit-tip = यह फ़ाइल एडिट करें
files-edit-read-only = इस फ़ाइल में लिखा नहीं जा सकता (सिर्फ़ पढ़ने के लिए)
files-stop-editing = रद्द करें
files-save-tip = सेव करें (Ctrl+S, ⌘S)

## A new file

files-new-name = नई फ़ाइल का नाम (इसी फ़ोल्डर में बनेगी)
files-create = बनाएँ
files-creating = बन रही है…
files-not-created = फ़ाइल नहीं बनाई जा सकी।
files-name-missing = फ़ाइल का नाम डालें।
files-name-spaces = फ़ाइल का नाम स्पेस से शुरू या खत्म नहीं हो सकता।
files-name-not-allowed = यह नाम इस्तेमाल नहीं किया जा सकता।
files-name-slash = नाम में / नहीं हो सकता। फ़ाइल को किसी और फ़ोल्डर में बनाने के लिए, पहले वह फ़ोल्डर खोलें।
files-name-control = फ़ाइल के नाम में लाइन ब्रेक या कंट्रोल कैरेक्टर नहीं हो सकते।
files-name-long = फ़ाइल का नाम बहुत लंबा है।

## The files of a folder

files-empty-folder = यह फ़ोल्डर खाली है।
files-truncated = नाम के क्रम में पहले { $count } आइटम दिखाए जा रहे हैं।
files-read-at = { $time } बजे लोड हुआ
files-outside = फ़ोल्डर के बाहर
files-outside-tip = सेशन के फ़ोल्डर के बाहर ले जाने वाले लिंक नहीं खोले जा सकते।
files-broken-link = टूटा हुआ लिंक
files-cannot-open = नहीं खुल सकती
files-unsaved = सेव नहीं हुई

## A file

files-changed = { $time } अपडेट हुई
files-lines = { $count ->
    [one] { $count } लाइन
   *[other] { $count } लाइनें
}
files-crlf = इस फ़ाइल के लाइन ब्रेक CRLF हैं। सेव करने पर भी वे CRLF ही रहेंगे।
files-read-only = सिर्फ़ पढ़ने के लिए
files-unsaved-changes = बदलाव सेव नहीं हुए हैं
files-saved = सेव हो गई ({ $time })
files-view = प्रीव्यू
files-source = टेक्स्ट
files-wrap = रैप करें
files-wrap-tip = लंबी लाइनें रैप करें
files-too-large = यह फ़ाइल दिखाने के लिए बहुत बड़ी है ({ $size })। टेक्स्ट 1 MB तक और इमेज 5 MB तक की हो सकती है।
files-not-text = यह टेक्स्ट फ़ाइल नहीं है (यह बाइनरी है या इसकी एन्कोडिंग UTF-8 नहीं है), इसलिए इसे नहीं दिखाया गया है।
files-empty-file = यह फ़ाइल खाली है।
files-encoding-auto = ऑटोमैटिक
files-view-only = सिर्फ़ देखना
files-view-only-tip = सिर्फ़ वही फ़ाइलें एडिट और सेव की जा सकती हैं जो UTF-8 के रूप में सही पढ़ी जाती हैं
files-crlf-view-only = इस फ़ाइल में CRLF लाइन ब्रेक हैं।
files-loading = लोड हो रहा है…
files-line-too-long = एक लाइन बहुत लंबी है, इसलिए टेक्स्ट नहीं दिखाया जा रहा। एन्कोडिंग गलत हो, तो ऊपर के फ़ील्ड में दूसरी चुनें।
files-not-text-in-encoding = फ़ाइल को टेक्स्ट के रूप में नहीं पढ़ा जा सकता, इसलिए नहीं दिखाई जा रही। ऊपर के फ़ील्ड में दूसरी एन्कोडिंग चुनकर देखें।

## Saving a file

files-not-saved = फ़ाइल सेव नहीं हो सकी।
files-conflict = आपके एडिट शुरू करने के बाद यह फ़ाइल बदल गई है (हो सकता है कि इसे Claude ने बदला हो)। ओवरराइट करने पर वे बदलाव खो जाएँगे।
files-conflict-refused = फ़ाइल सेव नहीं की गई। आपके एडिट शुरू करने के बाद यह बदल गई है (हो सकता है कि इसे Claude ने बदला हो)। ओवरराइट करने पर वे बदलाव खो जाएँगे।
files-overwrite = ओवरराइट करें
files-discard-and-reload = एडिट खारिज करके फिर से लोड करें
files-discard-and-reload-question = अपने एडिट खारिज करके फ़ाइल का मौजूदा रूप लोड करें?
files-discard-question = जो बदलाव सेव नहीं हुए हैं, उन्हें खारिज करके एडिट करना बंद करें?
files-leave-title = साइट छोड़ें?
files-leave-detail = हो सकता है कि आपके किए गए बदलाव सेव न हों।
files-leave = छोड़ें
files-view-not-kept = फ़ाइलें दिखाने का तरीका सेव नहीं हो सका। { $error }

## A picture

files-image-loading = इमेज लोड हो रही है…
files-image-format = इस फ़ॉर्मैट की इमेज नहीं दिखाई जा सकतीं ({ $type })।
files-image-unreadable = इमेज का डेटा नहीं पढ़ा जा सका।
files-image-not-decoded = इमेज को डिकोड नहीं किया जा सका। { $error }
files-image-not-read = इसे इमेज के रूप में नहीं पढ़ा जा सका, इसलिए इसे नहीं दिखाया गया है।
files-image-too-large = यह इमेज दिखाने के लिए बहुत बड़ी है ({ $size })। इमेज 5 MB तक की हो सकती है।
files-image-previous = पिछली इमेज (←)
files-image-next = अगली इमेज (→)
files-image-scale = ज़ूम
files-image-fit = फ़िट करें
files-image-fit-tip = वापस उस आकार पर लाएँ जिसमें पूरी इमेज दिखती है

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = सेशन पर वापस जाएँ
files-panel-width-not-kept = पैनल की चौड़ाई सेव नहीं हो सकी। { $error }
files-session-not-found = यह सेशन नहीं मिला। यह खत्म हो गया है या { $name } का gasho-daemon कनेक्ट नहीं है।
files-session-not-found-unnamed = यह सेशन नहीं मिला। यह खत्म हो गया है या इस वर्किंग सर्वर का gasho-daemon कनेक्ट नहीं है।

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = टर्मिनल
files-terminal-end = शेल खत्म करें
files-terminal-opening = खुल रहा है…
files-terminal-reopen = फिर से खोलें
files-terminal-reconnecting = Gasho सर्वर से फिर से कनेक्ट हो रहा है…
files-terminal-exited = शेल खत्म हो गया है।
files-terminal-exited-code = शेल खत्म हो गया है (एग्ज़िट कोड { $code })।
files-terminal-exited-error = टर्मिनल खत्म हो गया है: { $error }
files-terminal-not-opened = टर्मिनल नहीं खोला जा सका।
files-terminal-hub-old = इस gasho-hub में टर्मिनल की सुविधा नहीं है। gasho-hub अपडेट करें।
files-terminal-not-permitted = { $plugin } को टर्मिनल खोलने की अनुमति नहीं है (gasho-plugin.json में permissions)।
files-terminal-server-unknown = इस वर्किंग सर्वर के बारे में जानकारी नहीं है।
files-terminal-daemon-old = इस वर्किंग सर्वर का gasho-daemon पुराना है, इसलिए टर्मिनल नहीं खोला जा सकता। gasho-daemon अपडेट करें।
files-terminal-no-session = यह सेशन वर्किंग सर्वर पर नहीं है।
