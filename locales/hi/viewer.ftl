# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = व्यूअर में खोलें
viewer-close = बंद करें (Esc)
viewer-open-elsewhere = दूसरे ऐप में खोलें
viewer-open-elsewhere-tip = इस डिवाइस पर सिर्फ़ पढ़ने के लिए सेव करें और OS के डिफ़ॉल्ट ऐप में खोलें
viewer-opening = खुल रहा है…
viewer-opened = फ़ाइल दूसरे ऐप को दे दी गई है। अगर न खुले, तो सेव की गई फ़ाइल खुद खोलें: { $file }
viewer-not-opened = फ़ाइल दूसरे ऐप में नहीं खोली जा सकी: { $error }
viewer-folder-not-made = सेव करने के लिए फ़ोल्डर नहीं बनाया जा सका: { $error }
viewer-save = सेव करें
viewer-save-tip = इस डिवाइस पर सेव करें
viewer-save-tip-busy = दूसरी फ़ाइल सेव हो रही है। उसके पूरा होने पर इसे सेव किया जा सकता है।
viewer-saving = सेव हो रहा है…
viewer-kind = { $extension } फ़ाइल
viewer-kind-unknown = फ़ाइल
viewer-loading = लोड हो रहा है…
viewer-empty = यह फ़ाइल खाली है।
viewer-offline = वर्किंग सर्वर ऑफ़लाइन है, इसलिए फ़ाइल नहीं पढ़ी जा सकती। कनेक्ट होने पर इसे फिर से खोलें।
viewer-too-large = यह फ़ाइल 50 MB से बड़ी है, इसलिए इसका कॉन्टेंट नहीं दिखाया जा रहा। इस डिवाइस पर सेव करने के लिए “सेव करें” दबाएँ।
viewer-text-too-large = यह फ़ाइल बहुत बड़ी है, इसलिए इसका कॉन्टेंट नहीं दिखाया जा रहा। टेक्स्ट 1 MB तक का हो सकता है।
viewer-not-shown = इस फ़ॉर्मैट की फ़ाइलों का कॉन्टेंट नहीं दिखाया जा सकता।
viewer-not-shown-large = इस फ़ॉर्मैट की फ़ाइलों का कॉन्टेंट नहीं दिखाया जा सकता। (टेक्स्ट फ़ाइल 1 MB तक की हो सकती है।)
viewer-not-text = कॉन्टेंट नहीं दिखाया जा सकता, क्योंकि इसे UTF-8 टेक्स्ट के रूप में नहीं पढ़ा जा सकता। फ़ाइल की एन्कोडिंग अलग है या यह टेक्स्ट नहीं है।
viewer-reader-stopped = फ़ाइल नहीं खोली जा सकी। कॉन्टेंट पढ़ने वाली प्रोसेस बीच में रुक गई।
viewer-timed-out = फ़ाइल नहीं खोली जा सकी। 30 सेकंड में भी कॉन्टेंट पूरा नहीं पढ़ा गया, इसलिए पढ़ना रोक दिया गया।
viewer-given-up = फ़ाइल पढ़ना रोक दिया गया।

## A 3D model

viewer-model-broken = फ़ाइल खराब है, इसलिए नहीं खोली जा सकी।
viewer-model-empty = फ़ाइल में कोई 3D सतह नहीं है, इसलिए नहीं दिखाई जा सकती।
viewer-model-too-fine = मॉडल बहुत बारीक है, इसलिए नहीं दिखाया जा सकता।
viewer-model-too-complex = मॉडल बहुत जटिल है, इसलिए नहीं दिखाया जा सकता।
viewer-model-version = glTF { $version } फ़ाइलें नहीं दिखाई जा सकतीं। केवल वर्शन 2 समर्थित है।
viewer-model-needs = फ़ाइल { $name } का उपयोग करती है, जो समर्थित नहीं है, इसलिए नहीं दिखाई जा सकती।
viewer-model-elsewhere = सामग्री का कुछ हिस्सा दूसरी फ़ाइल में है, इसलिए नहीं दिखाई जा सकती।
viewer-model-size = गहराई { $depth } × चौड़ाई { $width } × ऊँचाई { $height }
viewer-model-size-meters = गहराई { $depth } × चौड़ाई { $width } × ऊँचाई { $height } m
viewer-model-size-tip = इस फ़ाइल में न लंबाई की इकाई दी गई है, न ऊपर की दिशा। ज़्यादातर 3D प्रिंटिंग सॉफ़्टवेयर इसे mm मानते हैं। मॉडल { $up } अक्ष को ऊपर रखकर दिखाया गया है।
viewer-model-size-meters-tip = glTF के नियम के अनुसार लंबाई मीटर में पढ़ी जाती है। कुछ सॉफ़्टवेयर इसे बदले बिना mm में एक्सपोर्ट करते हैं।
viewer-model-triangles = त्रिभुज: { $count }
viewer-model-pictures-missing = जो टेक्सचर पढ़े नहीं जा सकते, वे सादे रंगों में दिखाए जाते हैं।
viewer-model-front = सामने
viewer-model-front-tip = सामने से देखें, पूरा मॉडल दिखे
viewer-model-top = ऊपर
viewer-model-top-tip = ऊपर से देखें, पूरा मॉडल दिखे
viewer-model-side = बगल
viewer-model-side-tip = दाईं ओर से देखें, पूरा मॉडल दिखे
viewer-model-flat-tip = मॉडल सपाट है, इसलिए इस ओर से नहीं दिखता

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = नाम नहीं दिया गया
viewer-font-weight = मोटाई
viewer-font-weights = { $min }–{ $max } ({ $shown } में दिखाया गया)
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = निर्माता
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = लाइसेंस
viewer-font-not-said = नहीं दिया गया
viewer-font-field = नमूने का टेक्स्ट लिखें
viewer-font-absent = इस फ़ॉन्ट में नहीं हैं: { $kinds }।
viewer-font-separator = { ", " }
viewer-font-letters = लैटिन अक्षर
viewer-font-digits = अंक
viewer-font-hiragana = हिरागाना
viewer-font-kanji = कांजी
viewer-font-missing = □ का मतलब है कि वह अक्षर इस फ़ॉन्ट में नहीं है।
viewer-font-colored = रंगों से या इमेज के रूप में बने अक्षर सही नहीं दिखाए जा सकते।
viewer-font-broken = फ़ाइल नहीं खोली जा सकी। यह खराब है या फ़ॉन्ट फ़ाइल नहीं है।
viewer-font-only-images = जिन फ़ॉन्ट के अक्षर इमेज के रूप में हैं, उन्हें नहीं दिखाया जा सकता।
viewer-font-too-detailed = इस फ़ॉन्ट के अक्षरों की बनावट बहुत ज़्यादा बारीक है, इसलिए इसे नहीं दिखाया जा सकता।
viewer-font-text-too-long = फ़ॉन्ट के अक्षरों की बनावट बारीक है, इसलिए इतना लंबा टेक्स्ट नहीं दिखाया जा सकता। छोटा टेक्स्ट लिखकर देखें।

viewer-book-broken = फ़ाइल नहीं खोली जा सकी। यह खराब है या EPUB फ़ाइल नहीं है।
viewer-book-drm = यह ई-बुक नहीं खोली जा सकती, क्योंकि यह DRM से सुरक्षित है, जो कॉपी करने से रोकता है।
viewer-book-no-chapter = टेक्स्ट नहीं दिखाया जा सकता, क्योंकि इस अध्याय की फ़ाइल नहीं पढ़ी जा सकती।
viewer-book-empty-chapter = इस अध्याय में दिखाने के लिए कोई टेक्स्ट नहीं है।
viewer-book-broken-chapter = इस अध्याय की फ़ाइल खराब है, इसलिए सिर्फ़ उतना हिस्सा दिखाया गया है जितना पढ़ा जा सका।
viewer-book-long-chapter = यह अध्याय लंबा है, इसलिए सिर्फ़ पहला हिस्सा दिखाया गया है।
viewer-book-many-pictures = कुछ इमेज नहीं दिखाई गई हैं, क्योंकि इस अध्याय में बहुत सी इमेज हैं या उन्हें बनाने में ज़्यादा समय लगता है।
viewer-book-no-picture = इमेज नहीं दिखाई जा सकती
viewer-book-no-picture-named = इमेज नहीं दिखाई जा सकती: { $name }
viewer-book-chapter = अध्याय { $number }
viewer-book-contents = विषय सूची
viewer-book-text = टेक्स्ट
viewer-book-previous = पिछला अध्याय
viewer-book-next = अगला अध्याय
viewer-book-smaller = टेक्स्ट छोटा करें
viewer-book-larger = टेक्स्ट बड़ा करें

viewer-json-search = नाम और मान खोजें
viewer-json-not-found = नहीं मिला
viewer-json-previous = पिछला
viewer-json-next = अगला
viewer-json-copy-path = पाथ कॉपी करें
viewer-json-copy-value = मान कॉपी करें
viewer-json-copied = कॉपी हो गया
viewer-json-line-broken = JSON के रूप में पढ़ा नहीं जा सकता
viewer-json-broken = लाइन { $line } पर JSON का सिंटैक्स गलत है। फ़ाइल टेक्स्ट के रूप में दिखाई जा रही है।
viewer-json-broken-large = लाइन { $line } पर JSON का सिंटैक्स गलत है। केवल 1 MB तक की फ़ाइलें टेक्स्ट के रूप में दिखाई जा सकती हैं।
viewer-json-too-many = इस फ़ाइल में 600,000 से ज़्यादा आइटम हैं, इसलिए इसकी सामग्री नहीं दिखाई जाती।
viewer-json-too-large = यह फ़ाइल बहुत बड़ी है, इसलिए इसकी सामग्री नहीं दिखाई जाती। JSON 10 MB तक का हो सकता है।
viewer-notebook-not-one = यह सही Jupyter Notebook नहीं है। फ़ाइल टेक्स्ट के रूप में दिखाई जा रही है।
viewer-notebook-not-one-large = यह सही Jupyter Notebook नहीं है। केवल 1 MB तक की फ़ाइलें टेक्स्ट के रूप में दिखाई जा सकती हैं।
viewer-notebook-old = यह Jupyter Notebook पुराने फ़ॉर्मैट (nbformat 3 या उससे पहले) में है, इसलिए इसे सेल में बाँटकर नहीं दिखाया जा सकता। फ़ाइल टेक्स्ट के रूप में दिखाई जा रही है।
viewer-notebook-old-large = यह Jupyter Notebook पुराने फ़ॉर्मैट (nbformat 3 या उससे पहले) में है, इसलिए इसे सेल में बाँटकर नहीं दिखाया जा सकता। केवल 1 MB तक की फ़ाइलें टेक्स्ट के रूप में दिखाई जा सकती हैं।
viewer-notebook-empty = इस नोटबुक में कोई सेल नहीं है।
viewer-notebook-more-cells = { $count ->
    [one] नोटबुक बड़ी है, इसलिए बाकी { $count } सेल नहीं दिखाए जा रहे।
   *[other] नोटबुक बड़ी है, इसलिए बाकी { $count } सेल नहीं दिखाए जा रहे।
}
viewer-notebook-large-cell = यह सेल बहुत बड़ा है, इसलिए नहीं दिखाया जा रहा।
viewer-notebook-more-results = { $count ->
    [one] नतीजे बहुत ज़्यादा हैं, इसलिए बाकी { $count } नहीं दिखाए जा रहे।
   *[other] नतीजे बहुत ज़्यादा हैं, इसलिए बाकी { $count } नहीं दिखाए जा रहे।
}
viewer-notebook-more-lines = { $count ->
    [one] टेक्स्ट बहुत लंबा है, इसलिए बाकी { $count } लाइन नहीं दिखाई जा रही।
   *[other] टेक्स्ट बहुत लंबा है, इसलिए बाकी { $count } लाइनें नहीं दिखाई जा रहीं।
}
viewer-notebook-html-cell = यह सेल HTML है, इसलिए यहाँ नहीं दिखाया जा सकता।
viewer-notebook-html-cell-pictures = यह सेल HTML है, इसलिए यहाँ सिर्फ़ इसकी इमेज दिखाई जा रही हैं।
viewer-notebook-html-attachment = यह अटैचमेंट HTML है, इसलिए यहाँ नहीं दिखाया जा सकता।
viewer-notebook-html-attachment-pictures = यह अटैचमेंट HTML है, इसलिए यहाँ सिर्फ़ इसकी इमेज दिखाई जा रही हैं।
viewer-notebook-html-result = यह नतीजा HTML है, इसलिए यहाँ नहीं दिखाया जा सकता।
viewer-notebook-html-result-pictures = यह नतीजा HTML है, इसलिए यहाँ सिर्फ़ इसकी इमेज दिखाई जा रही हैं।
viewer-notebook-attachment-not-shown = यह अटैचमेंट ({ $type }) यहाँ नहीं दिखाया जा सकता।
viewer-notebook-result-not-shown = यह नतीजा ({ $type }) यहाँ नहीं दिखाया जा सकता।
viewer-notebook-picture-too-large = यह इमेज दिखाने के लिए बहुत बड़ी है।
viewer-notebook-picture-not-read = इमेज नहीं दिखाई जा सकी।
viewer-frames-play = चलाएँ
viewer-frames-stop = रोकें
viewer-frame-previous = पिछला फ़्रेम
viewer-frame-next = अगला फ़्रेम

viewer-play = चलाएँ
viewer-pause = रोकें
viewer-sound-not-played = आवाज़ नहीं चलाई जा सकती। { $why }
viewer-sound-broken = यह आवाज़ नहीं चलाई जा सकती। फ़ाइल खराब है या इसका फ़ॉर्मैट समर्थित नहीं है।
viewer-sound-timed-out = 30 सेकंड में भी आवाज़ पूरी नहीं पढ़ी गई, इसलिए पढ़ना रोक दिया गया।
viewer-sound-reader-stopped = आवाज़ पढ़ने वाली प्रोसेस बीच में रुक गई।
viewer-sound-no-device = आवाज़ सुनाने वाला कोई डिवाइस नहीं मिला।
viewer-sound-device-busy = कोई दूसरा ऐप आवाज़ वाले डिवाइस का इस्तेमाल कर रहा है।
viewer-sound-device-failed = आवाज़ वाले डिवाइस का इस्तेमाल नहीं हो सका ({ $error })।
viewer-sound-no-library = इस डिवाइस में आवाज़ चलाने की लाइब्रेरी (libasound.so.2) नहीं है।
viewer-archive-facts = फ़ाइलें: { $count } · अनपैक करने पर { $size }
viewer-archive-cut = फ़ाइलें बहुत ज़्यादा हैं, इसलिए सिर्फ़ पंक्ति 1–{ $count } दिखाई जा रही हैं।
viewer-archive-empty = इसमें कोई फ़ाइल नहीं है।
viewer-archive-password = यह पासवर्ड से सुरक्षित है, इसलिए नहीं खोली जा सकती।
viewer-archive-unsupported = यह ऐसे तरीके से कंप्रेस की गई है जो समर्थित नहीं है, इसलिए नहीं खोली जा सकती।
viewer-archive-too-much-memory = इसे खोलने में बहुत ज़्यादा मेमोरी लगेगी, इसलिए नहीं खोली जा सकती।
viewer-archive-split = यह बाँटे गए आर्काइव का एक हिस्सा है, इसलिए नहीं खोली जा सकती।
viewer-archive-broken = फ़ाइल नहीं खोली जा सकी। इसे आर्काइव के रूप में नहीं पढ़ा जा सकता, शायद यह खराब है।
viewer-archive-broken-file = आर्काइव से फ़ाइल नहीं निकाली जा सकी। शायद यह खराब है।
viewer-archive-no-file = यह लिंक या ऐसी चीज़ है जिसका अपना कॉन्टेंट नहीं है, इसलिए नहीं खोली जा सकती।
viewer-mail-facts = अटैचमेंट: { $count }
viewer-mail-no-subject = (कोई विषय नहीं)
viewer-mail-from = प्रेषक
viewer-mail-to = प्राप्तकर्ता
viewer-mail-cc = Cc
viewer-mail-date = तारीख
viewer-mail-unnamed = अटैचमेंट { $number }{ $extension }
viewer-mail-no-body = इस ईमेल में कोई टेक्स्ट नहीं है।
viewer-mail-only-rtf = टेक्स्ट ऐसे फ़ॉर्मैट (RTF) में है जो समर्थित नहीं है, इसलिए नहीं दिखाया जा सकता।
viewer-mail-sealed = टेक्स्ट एन्क्रिप्ट किया हुआ या डिजिटल हस्ताक्षर वाला (S/MIME या PGP) है, इसलिए नहीं दिखाया जा सकता।
viewer-mail-cut = टेक्स्ट लंबा है, इसलिए सिर्फ़ पहला 1 MB दिखाया जा रहा है।
viewer-mail-broken = फ़ाइल नहीं खोली जा सकी। इसे ईमेल के रूप में नहीं पढ़ा जा सकता, शायद यह खराब है।
viewer-mail-broken-file = ईमेल से फ़ाइल नहीं निकाली जा सकी। शायद यह खराब है।
viewer-mail-no-contents = इस फ़ाइल का कॉन्टेंट ईमेल में नहीं है।
viewer-mail-embedded = यह टेक्स्ट में जड़ा चित्र या टेबल है, इसलिए नहीं निकाला जा सकता।
viewer-image-broken = इमेज नहीं दिखाई जा सकी। शायद यह खराब है।
viewer-image-too-large = इमेज बहुत बड़ी है, इसलिए नहीं दिखाई जा रही।
viewer-inner-save-timed-out = 10 मिनट में भी काम पूरा नहीं हुआ, इसलिए रोक दिया गया।
viewer-inner-save-stopped = फ़ाइल निकालने की प्रोसेस बीच में रुक गई।
viewer-video-press = { $name } (चलाने के लिए दबाएँ)
viewer-full-screen = पूरी स्क्रीन
viewer-full-screen-leave = पूरी स्क्रीन से बाहर निकलें
viewer-video-broken = यह वीडियो नहीं चलाया जा सकता। फ़ाइल खराब है या इसका फ़ॉर्मैट समर्थित नहीं है।
viewer-video-no-picture = इस फ़ाइल में कोई वीडियो नहीं है।
viewer-video-codec = यह वीडियो नहीं चलाया जा सकता। { $what } वीडियो समर्थित नहीं है।
viewer-video-codec-in-webm = यह वीडियो नहीं चलाया जा सकता। webm फ़ाइल के अंदर का { $what } वीडियो समर्थित नहीं है।
viewer-video-h264-not-here = यह वीडियो नहीं चलाया जा सकता। इस OS पर H.264 वीडियो नहीं चलाया जा सकता। शायद कोई दूसरा ऐप इसे खोल सके।
viewer-video-h264-no-media-foundation = यह वीडियो नहीं चलाया जा सकता। इस Windows में H.264 वीडियो चलाने वाली सुविधा (Media Foundation) नहीं है।
viewer-video-h264-refused = यह वीडियो नहीं चलाया जा सकता। macOS इसका H.264 वीडियो नहीं चला सकता ({ $what })।
viewer-video-timed-out = 30 सेकंड में भी वीडियो पूरा नहीं पढ़ा गया, इसलिए पढ़ना रोक दिया गया।
viewer-video-reader-stopped = वीडियो पढ़ने वाली प्रोसेस बीच में रुक गई।
viewer-video-silent = आवाज़ नहीं चलाई जा सकती। { $why }
viewer-video-sound-codec = आवाज़ नहीं है। { $what } ऑडियो समर्थित नहीं है।
viewer-video-sound-unknown = आवाज़ नहीं है। इस फ़ॉर्मैट का ऑडियो समर्थित नहीं है।
viewer-video-sound-aac = आवाज़ नहीं है। इस तरह का AAC ऑडियो समर्थित नहीं है।
viewer-video-sound-aac-channels = आवाज़ नहीं है। 3 या उससे ज़्यादा चैनल वाला AAC ऑडियो समर्थित नहीं है।
viewer-video-sound-not-aac = आवाज़ नहीं है। AAC के अलावा कोई ऑडियो समर्थित नहीं है।
viewer-video-sound-opus = आवाज़ नहीं है। यह Opus ऑडियो समर्थित नहीं है।
viewer-video-sound-opus-channels = आवाज़ नहीं है। 3 या उससे ज़्यादा चैनल वाला Opus ऑडियो समर्थित नहीं है।
viewer-video-sound-vorbis = आवाज़ नहीं है। यह Vorbis ऑडियो समर्थित नहीं है।
viewer-video-sound-in-webm = आवाज़ नहीं है। Opus और Vorbis के अलावा कोई ऑडियो समर्थित नहीं है।
viewer-part-whole = Gasho सर्वर ने फ़ाइल को बीच से नहीं पढ़ने दिया
viewer-part-changed = पढ़ते समय फ़ाइल बदल गई
viewer-pdf-broken = फ़ाइल नहीं खोली जा सकी। इसे PDF के रूप में नहीं पढ़ा जा सकता, शायद यह खराब है।
viewer-pdf-locked = यह पासवर्ड से सुरक्षित है, इसलिए नहीं खोली जा सकती।
viewer-pdf-unknown-lock = इस PDF के एन्क्रिप्शन का तरीका समर्थित नहीं है, इसलिए नहीं खोली जा सकती।
viewer-page-not-shown = यह पेज नहीं दिखाया जा सकता। { $why }
viewer-page-not-shown-zoomed = यह पेज इस ज़ूम पर नहीं दिखाया जा सकता। { $why }
viewer-page-timed-out = 30 सेकंड में भी पेज पूरा नहीं बना, इसलिए रोक दिया गया।
viewer-page-stopped = पेज बनाने की प्रोसेस बीच में रुक गई।
viewer-page-drawing = पेज बनाया जा रहा है…
viewer-page-not-shown-short = नहीं बन सका
viewer-page-drawing-short = बन रहा है…
viewer-word-broken = फ़ाइल नहीं खोली जा सकी। इसे Word फ़ाइल के रूप में नहीं पढ़ा जा सकता, शायद यह खराब है या किसी और फ़ॉर्मैट में है।
viewer-word-no-text = फ़ाइल नहीं खोली जा सकी। इसमें से कोई टेक्स्ट नहीं पढ़ा जा सकता। शायद यह खराब है या इसमें सिर्फ़ चित्र हैं।
viewer-word-95 = फ़ाइल नहीं खोली जा सकी। Word 95 में जापानी और कुछ दूसरी भाषाओं में बनी फ़ाइलों का टेक्स्ट नहीं पढ़ा जा सकता।
viewer-word-doc-note = यह पुराने फ़ॉर्मैट की Word फ़ाइल है, इसलिए सिर्फ़ टेक्स्ट और टेबल दिखाए जा रहे हैं। असली फ़ाइल अलग दिखती है।
viewer-powerpoint-broken = फ़ाइल नहीं खोली जा सकी। इसे PowerPoint फ़ाइल के रूप में नहीं पढ़ा जा सकता, शायद यह खराब है या किसी और फ़ॉर्मैट में है।
viewer-powerpoint-empty = इस फ़ाइल में कोई स्लाइड नहीं है।
viewer-powerpoint-ppt-note = यह पुराने फ़ॉर्मैट की PowerPoint फ़ाइल है, इसलिए सिर्फ़ स्लाइड का टेक्स्ट दिखाया जा रहा है। असली फ़ाइल अलग दिखती है।
viewer-chart-not-shown = यह चार्ट नहीं दिखाया जा सकता।
viewer-chart-title = चार्ट का शीर्षक
viewer-chart-axis-title = अक्ष का शीर्षक
viewer-chart-series = सीरीज़ { $number }
viewer-chart-hundreds = सैकड़ा
viewer-chart-thousands = हज़ार
viewer-chart-ten-thousands = दस हज़ार
viewer-chart-hundred-thousands = लाख
viewer-chart-millions = मिलियन
viewer-chart-ten-millions = करोड़
viewer-chart-hundred-millions = दस करोड़
viewer-chart-billions = बिलियन
viewer-chart-trillions = ट्रिलियन
viewer-zoom = ज़ूम
viewer-zoom-in = ज़ूम इन करें
viewer-zoom-out = ज़ूम आउट करें
viewer-zoom-width = चौड़ाई में फ़िट करें
viewer-zoom-width-tip = पेज की चौड़ाई को फ़्रेम की चौड़ाई के बराबर करें
viewer-zoom-whole = पूरी स्लाइड
viewer-zoom-whole-tip = पूरी स्लाइड को फ़्रेम में फ़िट करें
viewer-slide-previous = पिछली स्लाइड
viewer-slide-next = अगली स्लाइड
viewer-excel-locked = यह पासवर्ड वगैरह से सुरक्षित है, इसलिए नहीं खोली जा सकती।
viewer-excel-broken = फ़ाइल नहीं खोली जा सकी। यह खराब है या Excel फ़ाइल नहीं है।
viewer-excel-too-wide = सेल की रेंज बहुत बड़ी है, इसलिए नहीं दिखाई जा सकती। Excel जैसे ऐप में खोलने के लिए “दूसरे ऐप में खोलें” दबाएँ।
viewer-sheet-empty = इस शीट में दिखाने के लिए कोई सेल नहीं है।
viewer-sheet-not-read = यह शीट नहीं पढ़ी जा सकी। इसे देखने के लिए “दूसरे ऐप में खोलें” दबाएँ।
viewer-sheet-timed-out = 30 सेकंड में भी यह शीट पूरी नहीं पढ़ी गई, इसलिए पढ़ना रोक दिया गया। इसे देखने के लिए “दूसरे ऐप में खोलें” दबाएँ।
viewer-table-cut = टेबल बड़ी है, इसलिए सिर्फ़ पंक्ति 1–{ $count } दिखाई जा रही हैं।
viewer-table-cut-in-row = टेबल बड़ी है, इसलिए सिर्फ़ पंक्ति 1–{ $count } दिखाई जा रही हैं, आखिरी पंक्ति अधूरी है।
viewer-table-cell = पंक्ति { $row } · { $column }

viewer-database-not-sqlite = फ़ाइल नहीं खोली जा सकी। यह एन्क्रिप्ट की हुई है, या SQLite डेटाबेस नहीं है।
viewer-database-broken = फ़ाइल नहीं खोली जा सकी। यह खराब है, इसलिए पढ़ी नहीं जा सकती।
viewer-database-no-tables = इस डेटाबेस में कोई टेबल नहीं है।
viewer-database-table-unread = इस टेबल की पंक्तियाँ नहीं पढ़ी जा सकीं।
viewer-database-wal = यह डेटाबेस WAL मोड में है। अभी-अभी लिखी गई पंक्तियाँ शायद अभी न दिखें।
viewer-database-rows = { $count ->
    [one] { $count } पंक्ति
   *[other] { $count } पंक्तियाँ
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ पंक्ति
   *[other] { $count }+ पंक्तियाँ
}
viewer-database-rows-cut = कुछ पंक्तियाँ नहीं दिखाई गईं, क्योंकि उनमें बड़े मान हैं।
viewer-database-rows-unread = कुछ पंक्तियाँ नहीं पढ़ी जा सकीं।
viewer-database-cell-unread = पढ़ा नहीं जा सकता
viewer-database-cell-text = टेक्स्ट, { $size }
viewer-database-cell-binary = बाइनरी, { $size }
