# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = פתיחה במציג
viewer-close = סגירה (Esc)
viewer-open-elsewhere = פתיחה באפליקציה אחרת
viewer-open-elsewhere-tip = שמירה במכשיר הזה לקריאה בלבד, ופתיחה באפליקציית ברירת המחדל של מערכת ההפעלה
viewer-opening = פותח…
viewer-opened = הקובץ הועבר לאפליקציה אחרת. אם הוא לא נפתח, יש לפתוח ישירות את הקובץ שנשמר: { $file }
viewer-not-opened = פתיחת הקובץ באפליקציה אחרת נכשלה: { $error }
viewer-folder-not-made = יצירת תיקייה לשמירה נכשלה: { $error }
viewer-save = שמירה
viewer-save-tip = שמירה במכשיר הזה
viewer-save-tip-busy = קובץ אחר נשמר עכשיו. אפשר יהיה לשמור את הקובץ הזה כשהשמירה תסתיים.
viewer-saving = שומר…
viewer-kind = קובץ { $extension }
viewer-kind-unknown = קובץ
viewer-loading = טוען…
viewer-empty = הקובץ ריק.
viewer-offline = שרת העבודה לא מחובר, ולכן לא ניתן לקרוא את הקובץ. יש לפתוח אותו שוב אחרי שהשרת יתחבר.
viewer-too-large = הקובץ גדול מ-50 MB, ולכן התוכן שלו לא מוצג. לחיצה על "שמירה" תשמור אותו במכשיר הזה.
viewer-text-too-large = הקובץ גדול מדי, ולכן התוכן שלו לא מוצג. המגבלה לטקסט היא 1 MB.
viewer-not-shown = לא ניתן להציג תוכן של קבצים בפורמט הזה.
viewer-not-shown-large = לא ניתן להציג תוכן של קבצים בפורמט הזה. (המגבלה לקובצי טקסט היא 1 MB.)
viewer-not-text = לא ניתן להציג את התוכן, כי אי אפשר לקרוא אותו כטקסט UTF-8. קידוד הקובץ שונה, או שהוא לא טקסט.
viewer-reader-stopped = פתיחת הקובץ נכשלה. התהליך שקורא את התוכן נעצר באמצע.
viewer-timed-out = פתיחת הקובץ נכשלה. קריאת התוכן לא הסתיימה תוך 30 שניות, ולכן היא הופסקה.
viewer-given-up = קריאת הקובץ הופסקה.

## A 3D model

viewer-model-broken = פתיחת הקובץ נכשלה, כי הוא פגום.
viewer-model-empty = אי אפשר להציג, כי אין בקובץ משטחים תלת־ממדיים.
viewer-model-too-fine = אי אפשר להציג, כי המודל מפורט מדי.
viewer-model-too-complex = אי אפשר להציג, כי המודל מורכב מדי.
viewer-model-version = אי אפשר להציג קובצי glTF { $version }. רק גרסה 2 נתמכת.
viewer-model-needs = אי אפשר להציג, כי הקובץ משתמש ב-{ $name }, שאינו נתמך.
viewer-model-elsewhere = אי אפשר להציג, כי חלק מהתוכן נמצא בקובץ אחר.
viewer-model-size = עומק { $depth } × רוחב { $width } × גובה { $height }
viewer-model-size-meters = עומק { $depth } × רוחב { $width } × גובה { $height } מ׳
viewer-model-size-tip = הקובץ אינו מציין את יחידת האורך ואת הכיוון שלמעלה. רוב תוכנות ההדפסה התלת־ממדית קוראות את האורכים ב-mm. המודל מוצג כשהציר { $up } פונה למעלה.
viewer-model-size-meters-tip = האורכים נקראים במטרים, כפי שקובע glTF. יש תוכנות שמייצאות אותם ב-mm בלי להמיר.
viewer-model-triangles = משולשים: { $count }
viewer-model-pictures-missing = טקסטורות שאי אפשר לקרוא מוצגות בצבעים אחידים.
viewer-model-front = חזית
viewer-model-front-tip = תצוגה מלפנים, עם המודל כולו
viewer-model-top = מלמעלה
viewer-model-top-tip = תצוגה מלמעלה, עם המודל כולו
viewer-model-side = צד
viewer-model-side-tip = תצוגה מימין, עם המודל כולו
viewer-model-flat-tip = המודל שטוח, ולכן אי אפשר לראות אותו מהצד הזה

viewer-font-name = { "\u200F" }{ $name } ({ $english })
viewer-font-no-name = לא צוין שם
viewer-font-weight = משקל
viewer-font-weights = { "\u2066" }{ $min }–{ $max }{ "\u2069" } (מוצג: { $shown })
viewer-font-style = { "\u200F" }{ $style } ({ $weight })
viewer-font-maker = עיצוב
viewer-font-makers = { "\u200F" }{ $designer }, { $manufacturer }
viewer-font-license = רישיון
viewer-font-not-said = לא צוין
viewer-font-field = טקסט לתצוגה מקדימה
viewer-font-absent = לא קיימים בגופן הזה: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = אותיות לטיניות
viewer-font-digits = ספרות
viewer-font-hiragana = הירגאנה
viewer-font-kanji = קאנג'י
viewer-font-missing = □ מסמן תו שלא קיים בגופן הזה.
viewer-font-colored = אי אפשר להציג כראוי תווים שמצוירים בצבע או כתמונות.
viewer-font-broken = פתיחת הקובץ נכשלה. הוא פגום, או שהוא לא קובץ גופן.
viewer-font-only-images = אי אפשר להציג גופנים שהתווים שלהם הם תמונות.
viewer-font-too-detailed = אי אפשר להציג את הגופן, כי צורות התווים שלו מפורטות מדי.
viewer-font-text-too-long = אי אפשר להציג טקסט ארוך כל כך, כי צורות התווים של הגופן מפורטות. אפשר לנסות טקסט קצר יותר.

viewer-book-broken = פתיחת הקובץ נכשלה. הוא פגום, או שהוא לא קובץ EPUB.
viewer-book-drm = אי אפשר לפתוח את הספר האלקטרוני הזה, כי הוא מוגן ב-DRM, שמונע העתקה.
viewer-book-no-chapter = אי אפשר להציג את הטקסט, כי אי אפשר לקרוא את הקובץ של הפרק הזה.
viewer-book-empty-chapter = אין בפרק הזה טקסט להצגה.
viewer-book-broken-chapter = הקובץ של הפרק הזה פגום, ולכן מוצג רק החלק שהיה אפשר לקרוא.
viewer-book-long-chapter = הפרק הזה ארוך, ולכן מוצג רק החלק הראשון שלו.
viewer-book-many-pictures = חלק מהתמונות לא מוצגות, כי יש בפרק הזה הרבה תמונות או שהציור שלהן נמשך יותר מדי זמן.
viewer-book-no-picture = אי אפשר להציג את התמונה
viewer-book-no-picture-named = אי אפשר להציג את התמונה: { $name }
viewer-book-chapter = פרק { $number }
viewer-book-contents = תוכן העניינים
viewer-book-text = טקסט
viewer-book-previous = הפרק הקודם
viewer-book-next = הפרק הבא
viewer-book-smaller = הקטנת הטקסט
viewer-book-larger = הגדלת הטקסט

viewer-json-search = חיפוש בשמות ובערכים
viewer-json-not-found = לא נמצא
viewer-json-previous = הקודם
viewer-json-next = הבא
viewer-json-copy-path = העתקת הנתיב
viewer-json-copy-value = העתקת הערך
viewer-json-copied = הועתק
viewer-json-line-broken = לא ניתן לקרוא כ-JSON
viewer-json-broken = תחביר ה-JSON שגוי בשורה { $line }. הקובץ מוצג כטקסט.
viewer-json-broken-large = תחביר ה-JSON שגוי בשורה { $line }. רק קבצים של עד 1 MB ניתנים להצגה כטקסט.
viewer-json-too-many = בקובץ יש יותר מ-600,000 פריטים, ולכן התוכן שלו לא מוצג.
viewer-json-too-large = הקובץ גדול מדי, ולכן התוכן שלו לא מוצג. גודל JSON יכול להיות עד 10 MB.
viewer-diagram-name = תרשים Mermaid
viewer-diagram-reading = מצייר את התרשים…
viewer-diagram-scale = גודל התצוגה
viewer-diagram-fit = התאמה
viewer-diagram-fit-tip = חזרה לגודל שבו רואים את כל התרשים
viewer-diagram-large = הגדלה
viewer-diagram-large-tip = הצגה בכל החלון
viewer-diagram-save = שמירה כתמונה
viewer-diagram-save-tip = שמירת התרשים במכשיר הזה כתמונת PNG
viewer-diagram-saved = נשמר: { $file }
viewer-diagram-not-saved = השמירה נכשלה: { $error }
viewer-diagram-no-picture = ההמרה לתמונה נכשלה
viewer-diagram-no-dialog = פתיחת חלון השמירה נכשלה: { $error }
viewer-diagram-not-painted = ציור התרשים נכשל.
viewer-diagram-too-large = התרשים גדול מדי, ולכן אי אפשר לצייר אותו. הוא מוצג כטקסט.
viewer-diagram-too-long = ציור התרשים נמשך זמן רב מדי, ולכן הוא הופסק. התרשים מוצג כטקסט.
viewer-diagram-failed = ציור התרשים נכשל. התרשים מוצג כטקסט.
viewer-mermaid-no-kind = אי אפשר לצייר את התרשים, כי הוא לא מתחיל בסוג שלו, כמו flowchart. הוא מוצג כטקסט.
viewer-mermaid-other-kind = אפשר לצייר רק תרשימי זרימה ותרשימי רצף. התרשים הזה ({ $kind }) מוצג כטקסט.
viewer-mermaid-not-yet = אי אפשר לצייר את התרשים, כי יש בו תחביר שעדיין לא נתמך. הוא מוצג כטקסט.
viewer-mermaid-broken = תחביר ה-Mermaid שגוי. התרשים מוצג כטקסט.
viewer-mermaid-broken-at = תחביר ה-Mermaid שגוי בשורה { $line }. התרשים מוצג כטקסט.
viewer-mermaid-too-large = הקובץ גדול מדי, ולכן התוכן שלו לא מוצג. גודל תרשים Mermaid יכול להיות עד 1 MB.
viewer-notebook-not-one = זה לא Jupyter Notebook תקין. הקובץ מוצג כטקסט.
viewer-notebook-not-one-large = זה לא Jupyter Notebook תקין. רק קבצים של עד 1 MB ניתנים להצגה כטקסט.
viewer-notebook-old = ה-Jupyter Notebook הזה בפורמט ישן (nbformat 3 או מוקדם יותר), ולכן לא ניתן להציג אותו כתאים. הקובץ מוצג כטקסט.
viewer-notebook-old-large = ה-Jupyter Notebook הזה בפורמט ישן (nbformat 3 או מוקדם יותר), ולכן לא ניתן להציג אותו כתאים. רק קבצים של עד 1 MB ניתנים להצגה כטקסט.
viewer-notebook-empty = אין תאים במחברת הזו.
viewer-notebook-more-cells = { $count ->
    [one] המחברת גדולה, ולכן תא אחד נוסף לא מוצג.
    [two] המחברת גדולה, ולכן שני תאים נוספים לא מוצגים.
   *[other] המחברת גדולה, ולכן { $count } תאים נוספים לא מוצגים.
}
viewer-notebook-large-cell = התא הזה גדול מדי, ולכן הוא לא מוצג.
viewer-notebook-more-results = { $count ->
    [one] יש יותר מדי תוצאות, ולכן תוצאה אחת נוספת לא מוצגת.
    [two] יש יותר מדי תוצאות, ולכן שתי תוצאות נוספות לא מוצגות.
   *[other] יש יותר מדי תוצאות, ולכן { $count } תוצאות נוספות לא מוצגות.
}
viewer-notebook-more-lines = { $count ->
    [one] הטקסט ארוך מדי, ולכן שורה אחת נוספת לא מוצגת.
    [two] הטקסט ארוך מדי, ולכן שתי שורות נוספות לא מוצגות.
   *[other] הטקסט ארוך מדי, ולכן { $count } שורות נוספות לא מוצגות.
}
viewer-notebook-html-cell = התא הזה בפורמט HTML, ולכן לא ניתן להציג את התוכן כאן.
viewer-notebook-html-cell-pictures = התא הזה בפורמט HTML, ולכן מוצגות כאן רק התמונות.
viewer-notebook-html-attachment = הקובץ המצורף הזה בפורמט HTML, ולכן לא ניתן להציג את התוכן כאן.
viewer-notebook-html-attachment-pictures = הקובץ המצורף הזה בפורמט HTML, ולכן מוצגות כאן רק התמונות.
viewer-notebook-html-result = התוצאה הזו בפורמט HTML, ולכן לא ניתן להציג את התוכן כאן.
viewer-notebook-html-result-pictures = התוצאה הזו בפורמט HTML, ולכן מוצגות כאן רק התמונות.
viewer-notebook-attachment-not-shown = לא ניתן להציג כאן את הקובץ המצורף הזה ({ $type }).
viewer-notebook-result-not-shown = לא ניתן להציג כאן את התוצאה הזו ({ $type }).
viewer-notebook-picture-too-large = התמונה גדולה מדי, ולכן לא ניתן להציג אותה.
viewer-notebook-picture-not-read = הצגת התמונה נכשלה.
viewer-frames-play = הפעלה
viewer-frames-stop = עצירה
viewer-frame-previous = הפריים הקודם
viewer-frame-next = הפריים הבא

viewer-play = הפעלה
viewer-pause = השהיה
viewer-sound-not-played = אי אפשר להפעיל את הצליל. { $why }
viewer-sound-broken = אי אפשר להפעיל את הצליל הזה. הקובץ פגום, או שהפורמט שלו לא נתמך.
viewer-sound-timed-out = קריאת הצליל לא הסתיימה תוך 30 שניות, ולכן היא הופסקה.
viewer-sound-reader-stopped = התהליך שקורא את הצליל נעצר באמצע.
viewer-sound-no-device = לא נמצא התקן להשמעת צליל.
viewer-sound-device-busy = אפליקציה אחרת משתמשת בהתקן השמעת הצליל.
viewer-sound-device-failed = השימוש בהתקן השמעת הצליל נכשל ({ $error }).
viewer-sound-no-library = במכשיר הזה חסרה הספרייה להשמעת צליל (libasound.so.2).
viewer-archive-facts = קבצים: { $count } · { $size } אחרי חילוץ
viewer-archive-cut = יש יותר מדי קבצים, ולכן מוצגות רק שורות 1 עד { $count }.
viewer-archive-empty = אין קבצים בארכיון הזה.
viewer-archive-password = אי אפשר לפתוח, כי הקובץ מוגן בסיסמה.
viewer-archive-unsupported = אי אפשר לפתוח, כי הקובץ דחוס בשיטה שאינה נתמכת.
viewer-archive-too-much-memory = אי אפשר לפתוח, כי זה ידרוש יותר מדי זיכרון.
viewer-archive-split = אי אפשר לפתוח, כי זה רק חלק אחד מארכיון מפוצל.
viewer-archive-broken = פתיחת הקובץ נכשלה. אי אפשר לקרוא אותו כארכיון, וייתכן שהוא פגום.
viewer-archive-broken-file = חילוץ הקובץ מהארכיון נכשל. ייתכן שהוא פגום.
viewer-archive-no-file = אי אפשר לפתוח, כי זה קישור או פריט אחר בלי תוכן משלו.

## Of a mail

# Under the box, after the mail's own size.
viewer-mail-facts = { $count ->
    [one] קובץ מצורף אחד
    [two] 2 קבצים מצורפים
   *[other] { $count } קבצים מצורפים
}
viewer-mail-no-subject = (ללא נושא)
# Before what they are of, in a narrow column.
viewer-mail-from = מאת
viewer-mail-to = אל
viewer-mail-cc = Cc
viewer-mail-date = תאריך
# The name given to an attachment that has none, also as it is saved. { $extension }: such as .png, or empty.
viewer-mail-unnamed = קובץ מצורף { $number }{ $extension }
# In place of the text, as the two after it.
viewer-mail-no-body = אין טקסט בהודעה הזאת.
viewer-mail-only-rtf = אי אפשר להציג את הטקסט של ההודעה, כי הוא בפורמט שאינו נתמך (RTF).
viewer-mail-sealed = אי אפשר להציג את הטקסט של ההודעה, כי הוא מוצפן או חתום דיגיטלית (S/MIME או PGP).
# Under the text.
viewer-mail-cut = הטקסט ארוך, ולכן מוצג רק 1 MB הראשון.
viewer-mail-broken = פתיחת הקובץ נכשלה. אי אפשר לקרוא אותו כהודעת דוא"ל, וייתכן שהוא פגום.
# Of an attachment, as those below.
viewer-mail-broken-file = חילוץ הקובץ מההודעה נכשל. ייתכן שהוא פגום.
viewer-mail-no-contents = התוכן של הקובץ הזה לא נמצא בהודעה.
viewer-mail-embedded = אי אפשר לחלץ, כי זה איור או טבלה שמוטמעים בטקסט.

## Of a file held by another, as by an archive or a mail

viewer-image-broken = הצגת התמונה נכשלה. ייתכן שהיא פגומה.
viewer-image-too-large = התמונה גדולה מדי, ולכן היא לא מוצגת.
viewer-inner-save-timed-out = השמירה לא הסתיימה תוך 10 דקות, ולכן היא הופסקה.
viewer-inner-save-stopped = התהליך שמחלץ את הקובץ נעצר באמצע.
viewer-video-press = { $name } (לחיצה להפעלה)
viewer-full-screen = מסך מלא
viewer-full-screen-leave = יציאה ממסך מלא
viewer-video-broken = אי אפשר להפעיל את הסרטון הזה. הקובץ פגום, או שהפורמט שלו לא נתמך.
viewer-video-no-picture = אין וידאו בקובץ הזה.
viewer-video-codec = אי אפשר להפעיל את הסרטון הזה. וידאו { $what } לא נתמך.
viewer-video-codec-in-webm = אי אפשר להפעיל את הסרטון הזה. וידאו { $what } בתוך קובץ webm לא נתמך.
viewer-video-h264-not-here = אי אפשר להפעיל את הסרטון הזה. אי אפשר להפעיל וידאו H.264 במערכת ההפעלה הזאת. ייתכן שאפליקציה אחרת תוכל לפתוח אותו.
viewer-video-h264-no-media-foundation = אי אפשר להפעיל את הסרטון הזה. ב-Windows הזה חסרה התכונה שמפעילה וידאו H.264 (Media Foundation).
viewer-video-h264-refused = אי אפשר להפעיל את הסרטון הזה. macOS לא יכול להפעיל את וידאו ה-H.264 שבקובץ ({ $what }).
viewer-video-timed-out = קריאת הסרטון לא הסתיימה תוך 30 שניות, ולכן היא הופסקה.
viewer-video-reader-stopped = התהליך שקורא את הסרטון נעצר באמצע.
viewer-video-silent = אי אפשר להפעיל את הצליל. { $why }
viewer-video-sound-codec = אין צליל. שמע { $what } לא נתמך.
viewer-video-sound-unknown = אין צליל. שמע בפורמט הזה לא נתמך.
viewer-video-sound-aac = אין צליל. סוג זה של שמע AAC לא נתמך.
viewer-video-sound-aac-channels = אין צליל. שמע AAC עם 3 ערוצים או יותר לא נתמך.
viewer-video-sound-not-aac = אין צליל. רק שמע AAC נתמך.
viewer-video-sound-opus = אין צליל. שמע ה-Opus הזה לא נתמך.
viewer-video-sound-opus-channels = אין צליל. שמע Opus עם 3 ערוצים או יותר לא נתמך.
viewer-video-sound-vorbis = אין צליל. שמע ה-Vorbis הזה לא נתמך.
viewer-video-sound-in-webm = אין צליל. רק שמע Opus ו-Vorbis נתמך.
viewer-part-whole = שרת Gasho לא איפשר לקרוא את הקובץ מאמצעו
viewer-part-changed = הקובץ השתנה בזמן הקריאה
viewer-pdf-broken = פתיחת הקובץ נכשלה. אי אפשר לקרוא אותו כ-PDF, וייתכן שהוא פגום.
viewer-pdf-locked = אי אפשר לפתוח, כי הקובץ מוגן בסיסמה.
viewer-pdf-unknown-lock = אי אפשר לפתוח את ה-PDF הזה, כי שיטת ההצפנה שלו אינה נתמכת.
viewer-page-not-shown = אי אפשר להציג את הדף הזה. { $why }
viewer-page-not-shown-zoomed = אי אפשר להציג את הדף הזה ברמת הזום הזו. { $why }
viewer-page-timed-out = ציור הדף לא הסתיים תוך 30 שניות, ולכן הוא הופסק.
viewer-page-stopped = התהליך שמצייר את הדף נעצר באמצע.
viewer-page-drawing = הדף מצויר…
viewer-page-not-shown-short = לא ניתן לצייר
viewer-page-drawing-short = מצייר…
viewer-word-broken = פתיחת הקובץ נכשלה. אי אפשר לקרוא אותו כקובץ Word, וייתכן שהוא פגום או בפורמט אחר.
viewer-word-no-text = פתיחת הקובץ נכשלה. אי אפשר לקרוא ממנו טקסט. ייתכן שהוא פגום, או שיש בו רק תמונות.
viewer-word-95 = פתיחת הקובץ נכשלה. אי אפשר לקרוא את הטקסט בקבצים שנוצרו ב-Word 95 ביפנית ובכמה שפות אחרות.
viewer-word-doc-note = הקובץ בפורמט Word ישן, ולכן מוצגים רק הטקסט והטבלאות שלו. המקור נראה אחרת.
viewer-powerpoint-broken = פתיחת הקובץ נכשלה. אי אפשר לקרוא אותו כקובץ PowerPoint, וייתכן שהוא פגום או בפורמט אחר.
viewer-powerpoint-empty = אין בקובץ אף שקופית.
viewer-powerpoint-ppt-note = הקובץ בפורמט PowerPoint ישן, ולכן מוצג רק הטקסט של השקופיות. המקור נראה אחרת.
viewer-chart-not-shown = אי אפשר להציג את התרשים הזה.
viewer-chart-title = כותרת תרשים
viewer-chart-axis-title = כותרת ציר
viewer-chart-series = סדרה { $number }
viewer-chart-hundreds = מאות
viewer-chart-thousands = אלפים
viewer-chart-ten-thousands = עשרות אלפים
viewer-chart-hundred-thousands = מאות אלפים
viewer-chart-millions = מיליונים
viewer-chart-ten-millions = עשרות מיליונים
viewer-chart-hundred-millions = מאות מיליונים
viewer-chart-billions = מיליארדים
viewer-chart-trillions = טריליונים
viewer-zoom = רמת זום
viewer-zoom-in = הגדלה
viewer-zoom-out = הקטנה
viewer-zoom-width = התאמה לרוחב
viewer-zoom-width-tip = התאמת רוחב הדפים לרוחב המסגרת
viewer-zoom-whole = התאמת השקופית
viewer-zoom-whole-tip = התאמת כל השקופית למסגרת
viewer-slide-previous = השקופית הקודמת
viewer-slide-next = השקופית הבאה
viewer-excel-locked = אי אפשר לפתוח, כי הקובץ מוגן, למשל בסיסמה.
viewer-excel-broken = פתיחת הקובץ נכשלה. הוא פגום, או שהוא לא קובץ Excel.
viewer-excel-too-wide = אי אפשר להציג, כי התאים תופסים טווח גדול מדי. לחיצה על "פתיחה באפליקציה אחרת" תפתח אותו ב-Excel או באפליקציה דומה.
viewer-sheet-empty = אין בגיליון הזה תאים להצגה.
viewer-sheet-not-read = קריאת הגיליון הזה נכשלה. לחיצה על "פתיחה באפליקציה אחרת" תפתח אותו.
viewer-sheet-timed-out = קריאת הגיליון הזה לא הסתיימה תוך 30 שניות, ולכן היא הופסקה. לחיצה על "פתיחה באפליקציה אחרת" תפתח אותו.
viewer-table-cut = הטבלה גדולה, ולכן מוצגות רק שורות 1 עד { $count }.
viewer-table-cut-in-row = הטבלה גדולה, ולכן מוצגות רק שורות 1 עד { $count }, והאחרונה מוצגת חלקית.
viewer-table-cell = שורה { $row } · { $column }

viewer-database-not-sqlite = לא ניתן היה לפתוח את הקובץ. הוא מוצפן, או שאינו מסד נתונים של SQLite.
viewer-database-broken = לא ניתן היה לפתוח את הקובץ. הוא פגום, ולכן לא ניתן לקרוא אותו.
viewer-database-no-tables = אין טבלאות במסד הנתונים הזה.
viewer-database-table-unread = לא ניתן היה לקרוא את השורות של הטבלה הזו.
viewer-database-wal = מסד הנתונים הזה במצב WAL. ייתכן ששורות שנכתבו זה עתה עדיין לא יופיעו.
viewer-database-rows = { $count ->
    [one] שורה אחת
    [two] שתי שורות
   *[other] { $count } שורות
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ שורות
    [two] { $count }+ שורות
   *[other] { $count }+ שורות
}
viewer-database-rows-cut = חלק מהשורות אינן מוצגות, כי יש בהן ערכים גדולים.
viewer-database-rows-unread = לא ניתן היה לקרוא חלק מהשורות.
viewer-database-cell-unread = לא ניתן לקריאה
viewer-database-cell-text = טקסט, { $size }
viewer-database-cell-binary = בינארי, { $size }
