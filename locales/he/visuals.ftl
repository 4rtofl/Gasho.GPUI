# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } שנ׳
visuals-minutes-seconds = { $minutes } דק׳ { $seconds } שנ׳
visuals-minutes = { $minutes } דק׳
visuals-hours-minutes = { $hours } שע׳ { $minutes } דק׳
visuals-hours = { $hours } שע׳

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = הצגת הטבלה
visuals-hide-table = הסתרת הטבלה
visuals-copy-json = העתקת JSON
visuals-json-copied = הועתק
# Before where the numbers of a figure come from, such as a command.
visuals-source = מקור:{ " " }
# While the agent is still writing it. { $name }: the kind of chart, such as Bar Chart.
visuals-being-made = מכין תרשים…
visuals-being-made-named = מכין תרשים… ({ $name })
visuals-not-drawn = ציור התרשים נכשל
visuals-not-drawn-named = ציור התרשים נכשל ({ $name })
# Under the first reasons why it could not be drawn: how many more there are.
visuals-more-reasons = ועוד { $count }
# Opens what the agent wrote, as code.
visuals-show-block = הצגת הבלוק המקורי

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = אין נתונים
visuals-too-little-data = אין מספיק נתונים
visuals-total = סך הכול
# After a number, where the agent did not say what is counted.
visuals-unit = פריטים
# The titles of charts the agent gave none.
visuals-trend = מגמה
visuals-traffic = תנועה
visuals-earnings = הכנסות
# Before the name of the range shown, such as 30d.
visuals-last-range = לאורך{ " " }
# { $share }: a percentage.
visuals-share-of-total = { $share } מסך הכול
# A point of a line that has no name, by its number: of an earnings chart, and of a number tile.
visuals-point = נקודה { $number }
visuals-nth = נקודה { $number }
# Beside a change.
visuals-since-previous-period = לעומת התקופה הקודמת
# The columns of tables. Those of a funnel are also in its tooltip.
visuals-item = פריט
visuals-value = ערך
visuals-previous-value = ערך קודם
visuals-period = תקופה
visuals-share = חלק
visuals-date = תאריך
visuals-interval = מקטע
visuals-stage = שלב
visuals-count = כמות
# A share: of the stage before, and of the first stage.
visuals-of-previous-stage = מהשלב הקודם
visuals-of-first-stage = מהשלב הראשון
visuals-revenue-source = מקור
visuals-amount = סכום
# A change in %.
visuals-since-previous = לעומת הקודמת
# The prices of a stock over a day, and how many shares were traded.
visuals-open = פתיחה
visuals-high = גבוה
visuals-low = נמוך
visuals-close = סגירה
visuals-volume = מחזור
# In a funnel: after the percentage that went through it all, before the two stages the most were lost between, and the
# change to the stage after.
visuals-conversion = המרה כוללת
visuals-biggest-drop = הירידה הגדולה ביותר:{ " " }
visuals-to-next-stage = לשלב הבא

## A chart of the prices of a stock

# Beside the price, while there is none.
visuals-candles-no-price = אין נתונים
# { $date }: the day of the last price. The next one is put right after it.
visuals-candles-as-of = נכון ל-{ $date }
visuals-candles-volume = { " " }· מחזור { $volume }
visuals-candles-waiting = ממתין לנתונים
visuals-candles-no-readout = אין נתוני OHLCV
visuals-candles-loading = טוען נתונים…
visuals-candles-error = לא ניתן לצייר את התרשים
# The range of all of it, beside 1M and 3M.
visuals-candles-all = הכול
# Under the chart, side by side: what the mouse does.
visuals-candles-zoom = גלילה להגדלה
visuals-candles-pan = גרירה להזזה
visuals-candles-reset = לחיצה כפולה לאיפוס
visuals-candles-reset-zoom = איפוס ההגדלה

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = סך הכול { $total }
# { $range } and { $others }: names the agent gave, such as 30d.
visuals-table-range = הטבלה מציגה את הטווח "{ $range }" (טווחים אחרים: { $others })
visuals-table-latest = רק { $shown } הנקודות האחרונות מתוך { $count }
visuals-table-range-latest = הטבלה מציגה את הטווח "{ $range }" (טווחים אחרים: { $others }), רק { $shown } הנקודות האחרונות מתוך { $count }
visuals-table-days = { $from } – { $to }: סך הכול { $total }, פעילות { $count ->
    [one] ביום אחד
    [two] ביומיים
   *[other] ב-{ $count } ימים
} (הטבלה מציגה את { $top } הימים הפעילים ביותר)
visuals-table-tab = הטבלה מציגה את "{ $range }"
visuals-table-earnings = { $period }: סך הכול { $total }
visuals-table-earnings-previous = { $period }: סך הכול { $total } (התקופה הקודמת: { $previous })
# Bars of a chart of the prices of a stock.
visuals-table-bars = הטבלה מציגה את { $shown } הנרות האחרונים מתוך { $count }

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = חיפוש שורות…
visuals-rows-count = { $count ->
    [one] שורה אחת
    [two] 2 שורות
   *[other] { $count } שורות
}
visuals-rows-selected = { $count ->
    [one] נבחרה שורה אחת
    [two] נבחרו 2 שורות
   *[other] נבחרו { $count } שורות
}
visuals-rows-clear-selection = ניקוי
# On a narrow screen: the choices of the menu of what the rows are sorted by.
visuals-rows-default-order = מיון: סדר ברירת המחדל
visuals-rows-sort-by = מיון: { $column }
# A heading; one of the next two is under it.
visuals-rows-no-results = אין תוצאות
visuals-rows-empty = אין כאן עדיין דבר.
visuals-rows-no-matches = אין שורות שתואמות ל-"{ $query }".
visuals-rows-clear-search = ניקוי החיפוש
visuals-rows-showing = מוצגות { $shown } מתוך { $total }
visuals-rows-show-more = הצגת עוד { $count }

## What is wrong with a chart (src/reply_visual/check.rs)

# After where it is in what the agent wrote, such as stats[0].label. The agent wrote it as JSON: “label”, “trend” and
# such are the names in it, and are not translated.
visuals-check-text-missing = נדרשת מחרוזת.
visuals-check-text = הערך צריך להיות מחרוזת לא ריקה.
visuals-check-number-missing = נדרש מספר.
visuals-check-number = הערך צריך להיות מספר.
visuals-check-number-quoted = המספר הזה כתוב כמחרוזת. יש להסיר את המירכאות.
visuals-check-number-from-zero = הערך צריך להיות מספר, 0 או יותר.
visuals-check-amount = הערך צריך להיות 0 או יותר.
visuals-check-negative = לא ניתן להשתמש בערכים שליליים.
visuals-check-text-or-number = הערך צריך להיות מחרוזת או מספר.
visuals-check-flag = הערך צריך להיות true או false.
visuals-check-list-missing = נדרש מערך.
visuals-check-list = הערך צריך להיות מערך.
visuals-check-list-short = { $count ->
    [one] נדרש לפחות פריט אחד.
    [two] נדרשים לפחות 2 פריטים.
   *[other] נדרשים לפחות { $count } פריטים.
}
visuals-check-numbers = הערך צריך להיות מערך של מספרים.
visuals-check-texts = הערך צריך להיות מערך של מחרוזות.
visuals-check-object = הערך צריך להיות אובייקט.
# { $shape }: what it is to look like, in JSON, or as YYYY-MM-DD.
visuals-check-shape = יש לכתוב בצורה { $shape }.
# { $values }: the values it can have, each in quotation marks.
visuals-check-one-of = הערך צריך להיות אחד מאלה: { $values }.
# How numbers are written: their unit, currency and decimal places.
visuals-check-unit = הערך צריך להיות מחרוזת של עד 8 תווים.
visuals-check-currency = הערך צריך להיות קוד ISO 4217 בן שלוש אותיות, כמו JPY או USD.
visuals-check-currency-unused = המטבע לא בשימוש, כי style אינו currency.
visuals-check-digits = הערך צריך להיות מספר שלם בין 0 ל-6.
# Days
visuals-check-sorted = מוין לפי תאריך.
visuals-check-same-date = { $count ->
    [one] תאריך אחד הופיע יותר מפעם אחת, ולכן נשמרה ההופעה האחרונה שלו.
    [two] 2 תאריכים הופיעו יותר מפעם אחת, ולכן נשמרה ההופעה האחרונה של כל אחד.
   *[other] { $count } תאריכים הופיעו יותר מפעם אחת, ולכן נשמרה ההופעה האחרונה של כל אחד.
}
# The small line of a number tile, and the names of its points.
visuals-check-trend-short = הקו הקטן לא מצויר, כי יש פחות מ-{ $count } מספרים.
visuals-check-trend-labels = מספר הפריטים צריך להיות זהה לזה של trend.
visuals-check-trend-missing = נדרש מערך מספרים עבור המגמה.
# Numbers where less is better.
visuals-check-bad-metric = "{ $name }" נראה כמו מדד שעלייה בו היא לרעה. אם כן, יש להגדיר { "\u2066" }"goodWhen": "down"{ "\u2069" }.
visuals-check-bad-amount = "{ $name }" נראה כמו כמות שעלייה בה היא לרעה. אם כן, יש להגדיר { "\u2066" }"goodWhen": "down"{ "\u2069" }.
visuals-check-bad-money = "{ $name }" נראה כמו סכום כסף שעלייה בו היא לרעה. אם כן, יש להגדיר { "\u2066" }"goodWhen": "down"{ "\u2069" }.
# Too many of something to tell apart
visuals-check-too-many = אפשר עד 8, כדי שאף צבע לא יחזור על עצמו. כדאי לאחד את הקטנים תחת "אחר".
visuals-check-many-stats = יש { $count } פריטים. כשיש 5 או יותר, קל יותר לקרוא אותם בטבלה.
visuals-check-many-series = קשה להבחין לפי צבע בין יותר מ-5 סדרות.
visuals-check-many-channels = קשה להבחין לפי צבע בין יותר מ-5 מקורות.
visuals-check-many-bars = יש { $count } פריטים. כשיש יותר מ-24, חלק מהתוויות שמתחת לתרשים לא מוצגות.
visuals-check-many-slices = יש { $count } פריטים. כשיש 6 או יותר, קשה להבחין בין הזוויות, ולכן עדיף bar-chart.
visuals-check-many-ranges = כשיש 5 טווחים או יותר, הלחצנים שלהם לא נכנסים במסך צר.
visuals-check-many-points = יש { $count } נקודות. המקסימום הוא { $most }.
# Bars, slices and stages
visuals-check-key-twice = המפתח "{ $key }" מופיע פעמיים.
visuals-check-no-value = מצויר כ-0, כי אין ערך.
visuals-check-no-series = המפתח הזה לא נמצא ב-series, ולכן הוא לא מצויר.
visuals-check-negative-bars = { $count ->
    [one] יש ערך שלילי אחד.
    [two] יש 2 ערכים שליליים.
   *[other] יש { $count } ערכים שליליים.
} בתרשים עמודות הם מצוירים כ-0, ולכן עדיף להציג עליות וירידות בטקסט או בטבלה.
visuals-check-negative-as-zero = ערכים שליליים מצוירים כ-0.
visuals-check-one-slice = יש רק פריט אחד. כדי להציג חלק מתוך השלם, יש להוסיף גם את השאר כפריט.
visuals-check-total-zero = לא ניתן לצייר, כי הסכום הכולל הוא 0.
# { $stage }: the name of the stage before.
visuals-check-more-than-before = הערך גדול מזה של השלב הקודם ({ $stage }), ולכן שיעור הנשירה שלילי. אם אין ירידה בכל שלב, עדיף bar-chart.
# Lines over time
visuals-check-ranges = יש לכתוב בצורה { "\u2066" }{ "{" } "<range>": [{ "{" } "date", "value" { "}" }] { "}" }{ "\u2069" }.
visuals-check-no-range = "{ $range }" לא נמצא ב-ranges, ולכן מוצג הטווח הראשון.
visuals-check-point = יש לכתוב בצורה { "\u2066" }{ "{" } "label", "values": { "{" } "<id>": number { "}" } { "}" }{ "\u2069" }.
# A calendar of days
visuals-check-heatmap-unit = קל יותר להבין את ההסברים הצפים כש-unit מציין מה נספר, כמו "commits" או "סשנים".
visuals-check-heatmap-long = מצוירים רק 53 השבועות האחרונים.
visuals-check-heatmap-short = בפחות משבועיים לא רואים דפוס. עדיף bar-chart.
# The prices of a stock
visuals-check-candle = המחיר הגבוה נמוך ממחיר הפתיחה או הסגירה, או שהמחיר הנמוך גבוה מאחד מהם.
visuals-check-more-candles = { $count ->
    [one] גם המחירים של עוד נר אחד לא תואמים.
    [two] גם המחירים של עוד 2 נרות לא תואמים.
   *[other] גם המחירים של עוד { $count } נרות לא תואמים.
}
# Tables
visuals-check-many-columns = אפשר עד { $count } עמודות.
visuals-check-many-rows = אפשר עד { $count } שורות.
visuals-check-many-cells = יש { $count } תאים. המקסימום הוא { $most }.
visuals-check-format-unused = השדה format לא בשימוש, כי זו לא עמודה מסוג number או sparkline.
visuals-check-good-when-unused = השדה goodWhen לא בשימוש, כי זו לא עמודה מסוג delta.
visuals-check-no-column = המפתח הזה לא נמצא ב-columns, ולכן הוא לא מוצג.
visuals-check-no-sort-column = "{ $key }" לא נמצא ב-columns, ולכן השורות לא ממוינות.
visuals-check-sort-sparkline = לא ניתן למיין לפי עמודה מסוג sparkline.
# The whole of it. { $names }: the components there are, such as stat-card and bar-chart.
visuals-check-json-too-large = ה-JSON גדול מ-{ $size } KB. יש להפחית נקודות או לקבץ אותן.
visuals-check-json = לא ניתן לקרוא כ-JSON: { $error }
visuals-check-json-trailing-comma = לא ניתן לקרוא כ-JSON. יש להסיר את הפסיק שאחרי הפריט האחרון.
visuals-check-json-comment = לא ניתן לקרוא כ-JSON. אי אפשר לכתוב הערות ב-JSON.
visuals-check-json-object = הערך צריך להיות אובייקט JSON ({ "{" } … { "}" }).
visuals-check-no-component = נדרש שם של רכיב ({ $names }).
visuals-check-unknown-component = אין רכיב בשם "{ $component }" ({ $names }).
# { $component }: the name of the component, which is not for replies.
visuals-check-live-line-chart = { $component }: לא ניתן להשתמש ברכיב הזה בתשובה, כי הוא צריך מקור ששולח נתונים כל הזמן (יתוכנן בנפרד, בשלב 3). לנתוני עבר יש להשתמש ב-interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: הרכיב הזה מיועד לרענון במשיכה כלפי מטה, ולא להצגת נתונים.
visuals-check-version = גרסת הפורמט היא 1.
visuals-check-title = עם כותרת (title) ברור מה התרשים מציג גם בלי לקרוא את הטקסט.
visuals-check-source = כשמצוין המקור (source) של המספרים, אפשר לבדוק אותם.
visuals-check-key-unused = הרכיב הזה לא משתמש בשדה הזה, ולכן המערכת מתעלמת ממנו.
