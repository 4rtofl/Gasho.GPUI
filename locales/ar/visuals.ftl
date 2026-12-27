# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } ث
visuals-minutes-seconds = { $minutes } د { $seconds } ث
visuals-minutes = { $minutes } د
visuals-hours-minutes = { $hours } س { $minutes } د
visuals-hours = { $hours } س

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = عرض الجدول
visuals-hide-table = إخفاء الجدول
visuals-copy-json = نسخ JSON
visuals-json-copied = تم النسخ
# Before where the numbers of a figure come from, such as a command.
visuals-source = المصدر:{ " " }
# While the agent is still writing it. { $name }: the kind of chart, such as Bar Chart.
visuals-being-made = جارٍ إعداد الرسم البياني…
visuals-being-made-named = جارٍ إعداد الرسم البياني… ({ $name })
visuals-not-drawn = تعذّر عرض الرسم البياني
visuals-not-drawn-named = تعذّر عرض الرسم البياني ({ $name })
# Under the first reasons why it could not be drawn: how many more there are.
visuals-more-reasons = أسباب أخرى: { $count }
# Opens what the agent wrote, as code.
visuals-show-block = عرض الكتلة الأصلية

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = لا توجد بيانات
visuals-too-little-data = البيانات غير كافية
visuals-total = الإجمالي
# After a number, where the agent did not say what is counted.
visuals-unit = عنصر
# The titles of charts the agent gave none.
visuals-trend = الاتجاه
visuals-traffic = الزيارات
visuals-earnings = الإيرادات
# Before the name of the range shown, such as 30d.
visuals-last-range = آخر{ " " }
# { $share }: a percentage.
visuals-share-of-total = { $share } من الإجمالي
# A point of a line that has no name, by its number: of an earnings chart, and of a number tile.
visuals-point = النقطة { $number }
visuals-nth = النقطة { $number }
# Beside a change.
visuals-since-previous-period = مقارنةً بالفترة السابقة
# The columns of tables. Those of a funnel are also in its tooltip.
visuals-item = العنصر
visuals-value = القيمة
visuals-previous-value = القيمة السابقة
visuals-period = الفترة
visuals-share = النسبة
visuals-date = التاريخ
visuals-interval = الفترة الزمنية
visuals-stage = المرحلة
visuals-count = العدد
# A share: of the stage before, and of the first stage.
visuals-of-previous-stage = من السابقة
visuals-of-first-stage = من الأولى
visuals-revenue-source = المصدر
visuals-amount = المبلغ
# A change in %.
visuals-since-previous = مقارنةً بالسابق
# The prices of a stock over a day, and how many shares were traded.
visuals-open = الافتتاح
visuals-high = الأعلى
visuals-low = الأدنى
visuals-close = الإغلاق
visuals-volume = حجم التداول
# In a funnel: after the percentage that went through it all, before the two stages the most were lost between, and the
# change to the stage after.
visuals-conversion = معدل التحويل الإجمالي
visuals-biggest-drop = أكبر انخفاض:{ " " }
visuals-to-next-stage = إلى المرحلة التالية

## A chart of the prices of a stock

# Beside the price, while there is none.
visuals-candles-no-price = لا توجد بيانات
# { $date }: the day of the last price. The next one is put right after it.
visuals-candles-as-of = حتى { $date }
visuals-candles-volume = { " " }· حجم التداول { $volume }
visuals-candles-waiting = بانتظار البيانات
visuals-candles-no-readout = لا توجد بيانات OHLCV
visuals-candles-loading = جارٍ تحميل البيانات…
visuals-candles-error = لا يمكن عرض الرسم البياني
# The range of all of it, beside 1M and 3M.
visuals-candles-all = الكل
# Under the chart, side by side: what the mouse does.
visuals-candles-zoom = مرّر للتكبير
visuals-candles-pan = اسحب للتنقل
visuals-candles-reset = انقر مرتين لإعادة الضبط
visuals-candles-reset-zoom = إعادة ضبط التكبير

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = الإجمالي { $total }
# { $range } and { $others }: names the agent gave, such as 30d.
visuals-table-range = يعرض الجدول الفترة «{ $range }» (الفترات الأخرى: { $others })
visuals-table-latest = أحدث النقاط فقط: { $shown } من { $count }
visuals-table-range-latest = يعرض الجدول الفترة «{ $range }» (الفترات الأخرى: { $others })، وأحدث النقاط فقط: { $shown } من { $count }
visuals-table-days = { $from } – { $to }: الإجمالي { $total }، مع نشاط في { $count ->
    [one] يوم واحد
    [two] يومين
    [few] { $count } أيام
    [many] { $count } يومًا
   *[other] { $count } يوم
} (يعرض الجدول أعلى الأيام، وعددها { $top })
visuals-table-tab = يعرض الجدول «{ $range }»
visuals-table-earnings = { $period }: الإجمالي { $total }
visuals-table-earnings-previous = { $period }: الإجمالي { $total } (الفترة السابقة: { $previous })
# Bars of a chart of the prices of a stock.
visuals-table-bars = يعرض الجدول أحدث الشموع: { $shown } من { $count }

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = البحث في الصفوف…
visuals-rows-count = { $count ->
    [one] صف واحد
    [two] صفان
    [few] { $count } صفوف
    [many] { $count } صفًا
   *[other] { $count } صف
}
visuals-rows-selected = المحدد: { $count }
visuals-rows-clear-selection = إلغاء التحديد
# On a narrow screen: the choices of the menu of what the rows are sorted by.
visuals-rows-default-order = الفرز: الترتيب الافتراضي
visuals-rows-sort-by = الفرز: { $column }
# A heading; one of the next two is under it.
visuals-rows-no-results = لا توجد نتائج
visuals-rows-empty = لا يوجد شيء هنا بعد.
visuals-rows-no-matches = لا توجد صفوف تطابق «{ $query }».
visuals-rows-clear-search = مسح البحث
visuals-rows-showing = عرض { $shown } من { $total }
visuals-rows-show-more = عرض المزيد ({ $count })

## What is wrong with a chart (src/reply_visual/check.rs)

# After where it is in what the agent wrote, such as stats[0].label. The agent wrote it as JSON: “label”, “trend” and
# such are the names in it, and are not translated.
visuals-check-text-missing = يلزم وجود سلسلة نصية.
visuals-check-text = يجب أن يكون سلسلة نصية غير فارغة.
visuals-check-number-missing = يلزم وجود عدد.
visuals-check-number = يجب أن يكون عددًا.
visuals-check-number-quoted = هذا العدد مكتوب كسلسلة نصية. أزل علامتي الاقتباس.
visuals-check-number-from-zero = يجب أن يكون عددًا لا يقل عن 0.
visuals-check-amount = يجب ألا يقل عن 0.
visuals-check-negative = لا يمكن استخدام قيم سالبة.
visuals-check-text-or-number = يجب أن يكون سلسلة نصية أو عددًا.
visuals-check-flag = يجب أن يكون true أو false.
visuals-check-list-missing = يلزم وجود مصفوفة.
visuals-check-list = يجب أن يكون مصفوفة.
visuals-check-list-short = { $count ->
    [one] يلزم عنصر واحد على الأقل.
    [two] يلزم عنصران على الأقل.
    [few] تلزم { $count } عناصر على الأقل.
    [many] يلزم { $count } عنصرًا على الأقل.
   *[other] يلزم { $count } عنصر على الأقل.
}
visuals-check-numbers = يجب أن يكون مصفوفة أعداد.
visuals-check-texts = يجب أن يكون مصفوفة سلاسل نصية.
visuals-check-object = يجب أن يكون كائنًا.
# { $shape }: what it is to look like, in JSON, or as YYYY-MM-DD.
visuals-check-shape = يجب أن يُكتب بالشكل { $shape }.
# { $values }: the values it can have, each in quotation marks.
visuals-check-one-of = يجب أن يكون إحدى هذه القيم: { $values }.
# How numbers are written: their unit, currency and decimal places.
visuals-check-unit = يجب أن يكون سلسلة نصية لا تزيد على 8 أحرف.
visuals-check-currency = يجب أن يكون رمز ISO 4217 من ثلاثة أحرف، مثل JPY أو USD.
visuals-check-currency-unused = لا تُستخدم العملة، لأن قيمة style ليست currency.
visuals-check-digits = يجب أن يكون عددًا صحيحًا من 0 إلى 6.
# Days
visuals-check-sorted = تم الفرز حسب التاريخ.
visuals-check-same-date = { $count ->
    [one] تكرر تاريخ واحد، فاستُخدمت آخر قيمة له.
    [two] تكرر تاريخان، فاستُخدمت آخر قيمة لكل منهما.
    [few] تكررت { $count } تواريخ، فاستُخدمت آخر قيمة لكل منها.
    [many] تكرر { $count } تاريخًا، فاستُخدمت آخر قيمة لكل منها.
   *[other] تكرر { $count } تاريخ، فاستُخدمت آخر قيمة لكل منها.
}
# The small line of a number tile, and the names of its points.
visuals-check-trend-short = لا يُرسم الخط الصغير، لأن عدد القيم أقل من { $count }.
visuals-check-trend-labels = يجب أن يكون عدد عناصره مساويًا لعدد عناصر trend.
visuals-check-trend-missing = يلزم وجود مصفوفة أعداد للاتجاه.
# Numbers where less is better.
visuals-check-bad-metric = يبدو أن «{ $name }» مقياس يسوء كلما ارتفع. إذا كان كذلك، فاضبط { "\u2066" }"goodWhen": "down"{ "\u2069" }.
visuals-check-bad-amount = يبدو أن «{ $name }» كمية تسوء كلما زادت. إذا كانت كذلك، فاضبط { "\u2066" }"goodWhen": "down"{ "\u2069" }.
visuals-check-bad-money = يبدو أن «{ $name }» مبلغ مالي يسوء كلما زاد. إذا كان كذلك، فاضبط { "\u2066" }"goodWhen": "down"{ "\u2069" }.
# Too many of something to tell apart
visuals-check-too-many = الحد الأقصى 8، حتى لا يتكرر أي لون. اجمع العناصر الصغيرة تحت «أخرى».
visuals-check-many-stats = العدد { $count }. من الأسهل قراءة 5 أو أكثر في جدول.
visuals-check-many-series = يصعب التمييز بالألوان بين أكثر من 5 سلاسل.
visuals-check-many-channels = يصعب التمييز بالألوان بين أكثر من 5 مصادر.
visuals-check-many-bars = عدد العناصر { $count }. إذا زاد على 24، تُحذف بعض التسميات أسفل الرسم البياني.
visuals-check-many-slices = عدد العناصر { $count }. يصعب التمييز بين الزوايا عند وجود 6 عناصر أو أكثر، لذا يُفضَّل bar-chart.
visuals-check-many-ranges = لا تتسع الشاشة الضيقة لأزرار 5 فترات أو أكثر.
visuals-check-many-points = عدد النقاط { $count }. الحد الأقصى { $most }.
# Bars, slices and stages
visuals-check-key-twice = المفتاح «{ $key }» مستخدم مرتين.
visuals-check-no-value = يُرسم على أنه 0، لعدم وجود قيمة.
visuals-check-no-series = هذا المفتاح غير موجود في series، لذا لا يُرسم.
visuals-check-negative-bars = { $count ->
    [one] توجد قيمة سالبة واحدة.
    [two] توجد قيمتان سالبتان.
    [few] توجد { $count } قيم سالبة.
    [many] توجد { $count } قيمة سالبة.
   *[other] توجد { $count } قيمة سالبة.
} يرسم مخطط الأعمدة القيم السالبة على أنها 0، لذا وضّح الزيادة والنقصان في نص أو جدول.
visuals-check-negative-as-zero = تُرسم القيم السالبة على أنها 0.
visuals-check-one-slice = يوجد عنصر واحد فقط. لإظهار النسبة، اجعل الباقي عنصرًا أيضًا.
visuals-check-total-zero = لا يمكن الرسم، لأن الإجمالي 0.
# { $stage }: the name of the stage before.
visuals-check-more-than-before = هذه القيمة أكبر من المرحلة السابقة ({ $stage })، فتصبح نسبة الانخفاض سالبة. إذا لم تتناقص القيم في كل مرحلة، يُفضَّل bar-chart.
# Lines over time
visuals-check-ranges = يجب أن يُكتب بالشكل { "\u2066" }{ "{" } "<range>": [{ "{" } "date", "value" { "}" }] { "}" }{ "\u2069" }.
visuals-check-no-range = الفترة «{ $range }» غير موجودة في ranges، لذا تُعرض الفترة الأولى.
visuals-check-point = يجب أن يُكتب بالشكل { "\u2066" }{ "{" } "label", "values": { "{" } "<id>": number { "}" } { "}" }{ "\u2069" }.
# A calendar of days
visuals-check-heatmap-unit = تسهل قراءة التلميحات عندما يذكر unit ما يُحسب، مثل «إيداع» أو «جلسة».
visuals-check-heatmap-long = تُرسم بيانات آخر 53 أسبوعًا فقط.
visuals-check-heatmap-short = لا يظهر أي نمط في أقل من أسبوعين. يُفضَّل bar-chart.
# The prices of a stock
visuals-check-candle = السعر الأعلى أقل من سعر الافتتاح أو الإغلاق، أو السعر الأدنى أعلى من أحدهما.
visuals-check-more-candles = { $count ->
    [one] تتعارض الأسعار في شمعة أخرى أيضًا.
    [two] تتعارض الأسعار في شمعتين أخريين أيضًا.
    [few] تتعارض الأسعار في { $count } شموع أخرى أيضًا.
    [many] تتعارض الأسعار في { $count } شمعة أخرى أيضًا.
   *[other] تتعارض الأسعار في { $count } شمعة أخرى أيضًا.
}
# Tables
visuals-check-many-columns = الحد الأقصى لعدد الأعمدة { $count }.
visuals-check-many-rows = الحد الأقصى لعدد الصفوف { $count }.
visuals-check-many-cells = عدد الخلايا { $count }. الحد الأقصى { $most }.
visuals-check-format-unused = لا يُستخدم format، لأن هذا ليس عمود number أو sparkline.
visuals-check-good-when-unused = لا يُستخدم goodWhen، لأن هذا ليس عمود delta.
visuals-check-no-column = هذا المفتاح غير موجود في columns، لذا لا يُعرض.
visuals-check-no-sort-column = المفتاح «{ $key }» غير موجود في columns، لذا لا تُفرز الصفوف.
visuals-check-sort-sparkline = لا يمكن الفرز حسب عمود sparkline.
# The whole of it. { $names }: the components there are, such as stat-card and bar-chart.
visuals-check-json-too-large = يتجاوز حجم JSON { $size } كيلوبايت. قلّل عدد النقاط أو اجمعها.
visuals-check-json = لا يمكن قراءته بصيغة JSON: { $error }
visuals-check-json-trailing-comma = لا يمكن قراءته بصيغة JSON. أزل «,» بعد العنصر الأخير.
visuals-check-json-comment = لا يمكن قراءته بصيغة JSON. لا يمكن أن يحتوي JSON على تعليقات.
visuals-check-json-object = يجب أن يكون كائن JSON ({ "{" } … { "}" }).
visuals-check-no-component = يلزم ذكر اسم المكوّن ({ $names }).
visuals-check-unknown-component = لا يوجد مكوّن باسم «{ $component }» ({ $names }).
# { $component }: the name of the component, which is not for replies.
visuals-check-live-line-chart = { $component }: لا يمكن استخدامه في الرد، لأنه يحتاج إلى مصدر يرسل البيانات باستمرار (سيُصمَّم على حدة في المرحلة 3). للبيانات السابقة، استخدم interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: هذا المكوّن مخصص للسحب إلى الأسفل من أجل التحديث، لا لعرض البيانات.
visuals-check-version = إصدار الصيغة هو 1.
visuals-check-title = مع وجود title، يتضح ما يعرضه الرسم البياني دون قراءة النص.
visuals-check-source = مع ذكر مصدر الأعداد في source، يمكن للقارئ التحقق منها.
visuals-check-key-unused = لا يستخدم هذا المكوّن هذا المفتاح، لذا يُتجاهل.
