# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } से॰
visuals-minutes-seconds = { $minutes } मि॰ { $seconds } से॰
visuals-minutes = { $minutes } मि॰
visuals-hours-minutes = { $hours } घं॰ { $minutes } मि॰
visuals-hours = { $hours } घं॰

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = टेबल दिखाएँ
visuals-hide-table = टेबल छिपाएँ
visuals-copy-json = JSON कॉपी करें
visuals-json-copied = कॉपी हो गया
visuals-source = स्रोत:{ " " }
visuals-being-made = चार्ट तैयार हो रहा है…
visuals-being-made-named = चार्ट तैयार हो रहा है… ({ $name })
visuals-not-drawn = चार्ट नहीं बनाया जा सका
visuals-not-drawn-named = चार्ट नहीं बनाया जा सका ({ $name })
visuals-more-reasons = { $count } और
visuals-show-block = मूल ब्लॉक दिखाएँ

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = कोई डेटा नहीं
visuals-too-little-data = पर्याप्त डेटा नहीं है
visuals-total = कुल
visuals-unit = आइटम
visuals-trend = ट्रेंड
visuals-traffic = ट्रैफ़िक
visuals-earnings = कमाई
visuals-last-range = पिछले{ " " }
visuals-share-of-total = कुल का { $share }
visuals-point = पॉइंट { $number }
visuals-nth = पॉइंट { $number }
visuals-since-previous-period = पिछली अवधि की तुलना में
visuals-item = आइटम
visuals-value = वैल्यू
visuals-previous-value = पिछली वैल्यू
visuals-period = अवधि
visuals-share = हिस्सा
visuals-date = तारीख
visuals-interval = अंतराल
visuals-stage = चरण
visuals-count = संख्या
visuals-of-previous-stage = पिछले चरण का
visuals-of-first-stage = पहले चरण का
visuals-revenue-source = स्रोत
visuals-amount = रकम
visuals-since-previous = पिछली अवधि से
visuals-open = ओपन
visuals-high = हाई
visuals-low = लो
visuals-close = क्लोज़
visuals-volume = वॉल्यूम
visuals-conversion = कुल कन्वर्ज़न
visuals-biggest-drop = सबसे बड़ी गिरावट:{ " " }
visuals-to-next-stage = अगले चरण तक

## A chart of the prices of a stock

visuals-candles-no-price = कोई डेटा नहीं
visuals-candles-as-of = { $date } तक
visuals-candles-volume = { " " }· वॉल्यूम { $volume }
visuals-candles-waiting = डेटा का इंतज़ार है
visuals-candles-no-readout = OHLCV डेटा नहीं है
visuals-candles-loading = डेटा लोड हो रहा है…
visuals-candles-error = चार्ट नहीं बनाया जा सकता
visuals-candles-all = सभी
visuals-candles-zoom = ज़ूम के लिए स्क्रोल करें
visuals-candles-pan = खिसकाने के लिए ड्रैग करें
visuals-candles-reset = रीसेट के लिए डबल-क्लिक करें
visuals-candles-reset-zoom = ज़ूम रीसेट करें

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = कुल { $total }
visuals-table-range = टेबल में अवधि “{ $range }” दिखाई गई है (अन्य: { $others })
visuals-table-latest = { $count } में से सिर्फ़ सबसे नए { $shown } पॉइंट
visuals-table-range-latest = टेबल में अवधि “{ $range }” दिखाई गई है (अन्य: { $others }), { $count } में से सिर्फ़ सबसे नए { $shown } पॉइंट
visuals-table-days = { $from } – { $to }: कुल { $total }, { $count } दिन सक्रिय (टेबल में सबसे ज़्यादा वाले { $top } दिन हैं)
visuals-table-tab = टेबल में “{ $range }” दिखाया गया है
visuals-table-earnings = { $period }: कुल { $total }
visuals-table-earnings-previous = { $period }: कुल { $total } (पिछली अवधि: { $previous })
visuals-table-bars = टेबल में { $count } में से सबसे नए { $shown } बार दिखाए गए हैं

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = पंक्तियाँ खोजें…
visuals-rows-count = { $count ->
    [one] { $count } पंक्ति
   *[other] { $count } पंक्तियाँ
}
visuals-rows-selected = { $count ->
    [one] { $count } चुनी गई
   *[other] { $count } चुनी गईं
}
visuals-rows-clear-selection = चयन हटाएँ
visuals-rows-default-order = क्रम: डिफ़ॉल्ट
visuals-rows-sort-by = क्रम: { $column }
visuals-rows-no-results = कोई नतीजा नहीं
visuals-rows-empty = यहाँ अभी कुछ नहीं है।
visuals-rows-no-matches = “{ $query }” से मेल खाती कोई पंक्ति नहीं है।
visuals-rows-clear-search = खोज हटाएँ
visuals-rows-showing = { $total } में से { $shown } दिखाई जा रही हैं
visuals-rows-show-more = { $count } और दिखाएँ

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = स्ट्रिंग ज़रूरी है।
visuals-check-text = यह ऐसी स्ट्रिंग होनी चाहिए जो खाली न हो।
visuals-check-number-missing = संख्या ज़रूरी है।
visuals-check-number = यह संख्या होनी चाहिए।
visuals-check-number-quoted = यह संख्या स्ट्रिंग के रूप में लिखी गई है। कोटेशन मार्क हटाएँ।
visuals-check-number-from-zero = यह 0 या उससे बड़ी संख्या होनी चाहिए।
visuals-check-amount = यह 0 या उससे ज़्यादा होना चाहिए।
visuals-check-negative = इसमें नेगेटिव वैल्यू नहीं हो सकतीं।
visuals-check-text-or-number = यह स्ट्रिंग या संख्या होनी चाहिए।
visuals-check-flag = यह true या false होना चाहिए।
visuals-check-list-missing = ऐरे ज़रूरी है।
visuals-check-list = यह ऐरे होना चाहिए।
visuals-check-list-short = कम से कम { $count } आइटम चाहिए।
visuals-check-numbers = यह संख्याओं का ऐरे होना चाहिए।
visuals-check-texts = यह स्ट्रिंग का ऐरे होना चाहिए।
visuals-check-object = यह ऑब्जेक्ट होना चाहिए।
visuals-check-shape = इसे { $shape } के रूप में लिखा जाना चाहिए।
visuals-check-one-of = यह इनमें से एक होना चाहिए: { $values }।
visuals-check-unit = यह ज़्यादा से ज़्यादा 8 कैरेक्टर की स्ट्रिंग होनी चाहिए।
visuals-check-currency = यह ISO 4217 का तीन अक्षरों वाला कोड होना चाहिए, जैसे JPY या USD।
visuals-check-currency-unused = currency इस्तेमाल नहीं होगी, क्योंकि style की वैल्यू currency नहीं है।
visuals-check-digits = यह 0–6 के बीच की पूर्ण संख्या होनी चाहिए।
visuals-check-sorted = तारीख के क्रम में लगाया गया।
visuals-check-same-date = { $count ->
    [one] { $count } तारीख दोहराई गई थी, इसलिए बाद वाली रखी गई।
   *[other] { $count } तारीखें दोहराई गई थीं, इसलिए बाद वाली रखी गईं।
}
visuals-check-trend-short = छोटी लाइन नहीं बनेगी, क्योंकि संख्याएँ { $count } से कम हैं।
visuals-check-trend-labels = इसमें उतने ही आइटम होने चाहिए जितने trend में हैं।
visuals-check-trend-missing = ट्रेंड के लिए संख्याओं का ऐरे ज़रूरी है।
visuals-check-bad-metric = “{ $name }” ऐसा मेट्रिक लगता है जिसका बढ़ना बुरा है। अगर ऐसा है, तो "goodWhen": "down" सेट करें।
visuals-check-bad-amount = “{ $name }” ऐसी मात्रा लगती है जिसका बढ़ना बुरा है। अगर ऐसा है, तो "goodWhen": "down" सेट करें।
visuals-check-bad-money = “{ $name }” ऐसी रकम लगती है जिसका बढ़ना बुरा है। अगर ऐसा है, तो "goodWhen": "down" सेट करें।
visuals-check-too-many = ज़्यादा से ज़्यादा 8 हो सकते हैं, ताकि कोई रंग दोबारा इस्तेमाल न हो। छोटे आइटम को “अन्य” में एक साथ रखें।
visuals-check-many-stats = यहाँ { $count } हैं। 5 या उससे ज़्यादा होने पर टेबल में पढ़ना आसान होता है।
visuals-check-many-series = 5 से ज़्यादा सीरीज़ को रंग से पहचानना मुश्किल होता है।
visuals-check-many-channels = 5 से ज़्यादा स्रोतों को रंग से पहचानना मुश्किल होता है।
visuals-check-many-bars = यहाँ { $count } आइटम हैं। 24 से ज़्यादा होने पर चार्ट के नीचे के कुछ लेबल नहीं दिखते।
visuals-check-many-slices = यहाँ { $count } आइटम हैं। 6 या उससे ज़्यादा होने पर कोणों से फ़र्क करना मुश्किल होता है, इसलिए bar-chart बेहतर है।
visuals-check-many-ranges = 5 या उससे ज़्यादा अवधियों के बटन छोटी स्क्रीन पर नहीं आते।
visuals-check-many-points = यहाँ { $count } पॉइंट हैं। ज़्यादा से ज़्यादा { $most } हो सकते हैं।
visuals-check-key-twice = key “{ $key }” दो बार इस्तेमाल हुई है।
visuals-check-no-value = इसे 0 मानकर बनाया गया है, क्योंकि कोई वैल्यू नहीं है।
visuals-check-no-series = यह key series में नहीं है, इसलिए इसे नहीं बनाया गया।
visuals-check-negative-bars = { $count ->
    [one] यहाँ { $count } नेगेटिव वैल्यू है।
   *[other] यहाँ { $count } नेगेटिव वैल्यू हैं।
} बार चार्ट में ये 0 के रूप में दिखती हैं, इसलिए बढ़त और गिरावट को टेक्स्ट या टेबल में दिखाएँ।
visuals-check-negative-as-zero = नेगेटिव वैल्यू 0 के रूप में दिखती हैं।
visuals-check-one-slice = सिर्फ़ 1 आइटम है। हिस्सा दिखाने के लिए, बाकी को भी एक आइटम बनाएँ।
visuals-check-total-zero = इसे नहीं बनाया जा सकता, क्योंकि कुल 0 है।
visuals-check-more-than-before = यह पिछले चरण ({ $stage }) से ज़्यादा है, इसलिए घटने का हिस्सा नेगेटिव हो जाता है। अगर हर चरण में संख्या नहीं घटती, तो bar-chart बेहतर है।
visuals-check-ranges = इसे { "{" } "<अवधि>": [{ "{" } "date", "value" { "}" }] { "}" } के रूप में लिखा जाना चाहिए।
visuals-check-no-range = “{ $range }” ranges में नहीं है, इसलिए पहली अवधि दिखाई गई है।
visuals-check-point = इसे { "{" } "label", "values": { "{" } "<id>": संख्या { "}" } { "}" } के रूप में लिखा जाना चाहिए।
visuals-check-heatmap-unit = अगर unit में लिखा हो कि क्या गिना गया है, जैसे “कमिट” या “सेशन”, तो टूलटिप पढ़ना आसान होता है।
visuals-check-heatmap-long = सिर्फ़ सबसे नए 53 हफ़्ते बनाए जाते हैं।
visuals-check-heatmap-short = 2 हफ़्ते से कम में कोई पैटर्न नहीं दिखता। bar-chart बेहतर है।
visuals-check-candle = हाई, ओपन या क्लोज़ से कम है, या लो इनमें से किसी से ज़्यादा है।
visuals-check-more-candles = { $count } और बार में भी कीमतें आपस में मेल नहीं खातीं।
visuals-check-many-columns = ज़्यादा से ज़्यादा { $count } कॉलम हो सकते हैं।
visuals-check-many-rows = ज़्यादा से ज़्यादा { $count } पंक्तियाँ हो सकती हैं।
visuals-check-many-cells = यहाँ { $count } सेल हैं। ज़्यादा से ज़्यादा { $most } हो सकते हैं।
visuals-check-format-unused = format इस्तेमाल नहीं होगा, क्योंकि यह number या sparkline कॉलम नहीं है।
visuals-check-good-when-unused = goodWhen इस्तेमाल नहीं होगा, क्योंकि यह delta कॉलम नहीं है।
visuals-check-no-column = यह key columns में नहीं है, इसलिए इसे नहीं दिखाया गया।
visuals-check-no-sort-column = “{ $key }” columns में नहीं है, इसलिए पंक्तियाँ क्रम में नहीं लगाई गईं।
visuals-check-sort-sparkline = sparkline कॉलम के हिसाब से क्रम नहीं लगाया जा सकता।
visuals-check-json-too-large = JSON { $size } KB से बड़ा है। पॉइंट कम करें या उन्हें ग्रुप करें।
visuals-check-json = इसे JSON के रूप में नहीं पढ़ा जा सकता: { $error }
visuals-check-json-trailing-comma = इसे JSON के रूप में नहीं पढ़ा जा सकता। आखिरी आइटम के बाद का “,” हटाएँ।
visuals-check-json-comment = इसे JSON के रूप में नहीं पढ़ा जा सकता। JSON में कमेंट नहीं हो सकते।
visuals-check-json-object = यह JSON ऑब्जेक्ट ({ "{" } … { "}" }) होना चाहिए।
visuals-check-no-component = कंपोनेंट का नाम ज़रूरी है ({ $names })।
visuals-check-unknown-component = “{ $component }” नाम का कोई कंपोनेंट नहीं है ({ $names })।
visuals-check-live-line-chart = { $component }: इसे जवाब में इस्तेमाल नहीं किया जा सकता, क्योंकि इसे लगातार डेटा भेजने वाला स्रोत चाहिए (इसका डिज़ाइन चरण 3 में अलग से होगा)। पुराने डेटा के लिए interactive-area-chart इस्तेमाल करें।
visuals-check-pull-to-refresh = { $component }: यह नीचे खींचकर रीफ़्रेश करने के लिए है, डेटा दिखाने के लिए नहीं।
visuals-check-version = फ़ॉर्मैट का वर्शन 1 है।
visuals-check-title = शीर्षक (title) होने पर टेक्स्ट पढ़े बिना ही पता चल जाता है कि चार्ट क्या दिखाता है।
visuals-check-source = संख्याओं का स्रोत (source) होने पर पढ़ने वाले उनकी जाँच कर सकते हैं।
visuals-check-key-unused = यह कंपोनेंट इसका इस्तेमाल नहीं करता, इसलिए इसे अनदेखा किया गया।
