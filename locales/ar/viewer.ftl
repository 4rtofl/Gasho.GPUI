# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = فتح في العارض
viewer-close = إغلاق (Esc)
viewer-open-elsewhere = فتح في تطبيق آخر
viewer-open-elsewhere-tip = حفظه على هذا الجهاز للقراءة فقط، وفتحه في التطبيق الافتراضي لنظام التشغيل
viewer-opening = جارٍ الفتح…
viewer-opened = تم تسليم الملف إلى تطبيق آخر. إن لم يُفتح، فافتح الملف المحفوظ بنفسك: { $file }
viewer-not-opened = تعذّر فتح الملف في تطبيق آخر: { $error }
viewer-folder-not-made = تعذّر إنشاء مجلد للحفظ فيه: { $error }
viewer-save = حفظ
viewer-save-tip = حفظ على هذا الجهاز
viewer-save-tip-busy = يجري حفظ ملف آخر. يمكنك حفظ هذا الملف بعد انتهائه.
viewer-saving = جارٍ الحفظ…
viewer-kind = ملف { $extension }
viewer-kind-unknown = ملف
viewer-loading = جارٍ التحميل…
viewer-empty = هذا الملف فارغ.
viewer-offline = خادم العمل غير متصل، ولذلك لا يمكن قراءة الملف. افتحه مجددًا بعد عودة الاتصال.
viewer-too-large = حجم هذا الملف أكبر من 50 MB، ولذلك لا يُعرض محتواه. اضغط على "حفظ" لحفظه على هذا الجهاز.
viewer-text-too-large = هذا الملف كبير جدًا، ولذلك لا يُعرض محتواه. الحد للنصوص هو 1 MB.
viewer-not-shown = لا يمكن عرض محتوى الملفات بهذا التنسيق.
viewer-not-shown-large = لا يمكن عرض محتوى الملفات بهذا التنسيق. (الحد للملفات النصية هو 1 MB.)
viewer-not-text = لا يمكن عرض المحتوى لأنه لا يُقرأ كنص UTF-8. ترميز الملف مختلف، أو أنه ليس نصًا.
viewer-reader-stopped = تعذّر فتح الملف. توقّفت العملية التي تقرأ محتواه قبل أن تنتهي.
viewer-timed-out = تعذّر فتح الملف. لم تنتهِ قراءة محتواه خلال 30 ثانية، ولذلك أُوقفت القراءة.
viewer-given-up = أُوقفت قراءة الملف.

## A 3D model

viewer-model-broken = تعذّر فتح الملف لأنه تالف.
viewer-model-empty = لا يمكن عرضه لأن الملف لا يحتوي على أسطح ثلاثية الأبعاد.
viewer-model-too-fine = لا يمكن عرضه لأن النموذج مفصّل أكثر من اللازم.
viewer-model-too-complex = لا يمكن عرضه لأن النموذج معقّد أكثر من اللازم.
viewer-model-version = لا يمكن عرض ملفات glTF { $version }. الإصدار 2 وحده مدعوم.
viewer-model-needs = لا يمكن عرضه لأن الملف يستخدم { $name }، وهو غير مدعوم.
viewer-model-elsewhere = لا يمكن عرضه لأن جزءًا من المحتوى موجود في ملف آخر.
viewer-model-size = العمق { $depth } × العرض { $width } × الارتفاع { $height }
viewer-model-size-meters = العمق { $depth } × العرض { $width } × الارتفاع { $height } م
viewer-model-size-tip = لا يذكر هذا الملف وحدة الأطوال ولا اتجاه الأعلى. تقرؤها معظم برامج الطباعة ثلاثية الأبعاد بوحدة mm. يُعرض النموذج بحيث يتجه المحور { $up } إلى الأعلى.
viewer-model-size-meters-tip = تُقرأ الأطوال بالمتر كما يحدد glTF. تصدّرها بعض البرامج بوحدة mm دون تحويل.
viewer-model-triangles = المثلثات: { $count }
viewer-model-pictures-missing = تُعرض الأنسجة التي لا يمكن قراءتها بألوان بسيطة.
viewer-model-front = الأمام
viewer-model-front-tip = العرض من الأمام مع إظهار النموذج كاملًا
viewer-model-top = الأعلى
viewer-model-top-tip = العرض من الأعلى مع إظهار النموذج كاملًا
viewer-model-side = الجانب
viewer-model-side-tip = العرض من اليمين مع إظهار النموذج كاملًا
viewer-model-flat-tip = النموذج مسطّح، ولذلك لا يظهر من هذه الجهة

viewer-font-name = { "\u200F" }{ $name } ({ $english })
viewer-font-no-name = الاسم غير مذكور
viewer-font-weight = الوزن
viewer-font-weights = { "\u2066" }{ $min }–{ $max }{ "\u2069" } (المعروض: { $shown })
viewer-font-style = { "\u200F" }{ $style } ({ $weight })
viewer-font-maker = من تصميم
viewer-font-makers = { "\u200F" }{ $designer }، { $manufacturer }
viewer-font-license = الترخيص
viewer-font-not-said = غير مذكور
viewer-font-field = اكتب نصًا للمعاينة
viewer-font-absent = غير موجود في هذا الخط: { $kinds }.
viewer-font-separator = ،{ " " }
viewer-font-letters = الحروف اللاتينية
viewer-font-digits = الأرقام
viewer-font-hiragana = الهيراغانا
viewer-font-kanji = الكانجي
viewer-font-missing = □ يشير إلى حرف غير موجود في هذا الخط.
viewer-font-colored = لا يمكن عرض الحروف المرسومة بالألوان أو كصور بشكل صحيح.
viewer-font-broken = تعذّر فتح الملف. الملف تالف، أو أنه ليس ملف خط.
viewer-font-only-images = لا يمكن عرض الخطوط التي حروفها صور.
viewer-font-too-detailed = لا يمكن عرض هذا الخط لأن أشكال حروفه شديدة التفصيل.
viewer-font-text-too-long = لا يمكن عرض نص بهذا الطول لأن أشكال حروف الخط كثيرة التفاصيل. جرّب نصًا أقصر.

viewer-book-broken = تعذّر فتح الملف. الملف تالف، أو أنه ليس ملف EPUB.
viewer-book-drm = لا يمكن فتح هذا الكتاب الإلكتروني لأنه محمي بنظام DRM الذي يمنع النسخ.
viewer-book-no-chapter = لا يمكن عرض النص، لأن ملف هذا الفصل لا يُقرأ.
viewer-book-empty-chapter = لا يوجد في هذا الفصل نص لعرضه.
viewer-book-broken-chapter = ملف هذا الفصل تالف، ولذلك يُعرض ما أمكنت قراءته فقط.
viewer-book-long-chapter = هذا الفصل طويل، ولذلك يُعرض الجزء الأول منه فقط.
viewer-book-many-pictures = بعض الصور غير معروضة، لأن صور هذا الفصل كثيرة أو يستغرق رسمها وقتًا طويلًا.
viewer-book-no-picture = صورة لا يمكن عرضها
viewer-book-no-picture-named = صورة لا يمكن عرضها: { $name }
viewer-book-chapter = الفصل { $number }
viewer-book-contents = المحتويات
viewer-book-text = النص
viewer-book-previous = الفصل السابق
viewer-book-next = الفصل التالي
viewer-book-smaller = تصغير النص
viewer-book-larger = تكبير النص

viewer-json-search = البحث في الأسماء والقيم
viewer-json-not-found = لم يُعثر على شيء
viewer-json-previous = السابق
viewer-json-next = التالي
viewer-json-copy-path = نسخ المسار
viewer-json-copy-value = نسخ القيمة
viewer-json-copied = تم النسخ
viewer-json-line-broken = تتعذر قراءته كـ JSON
viewer-json-broken = صياغة JSON خاطئة في السطر { $line }. يُعرض الملف كنص.
viewer-json-broken-large = صياغة JSON خاطئة في السطر { $line }. لا يمكن عرض غير الملفات التي لا تتجاوز 1 ميغابايت كنص.
viewer-json-too-many = يحتوي هذا الملف على أكثر من 600,000 عنصر، لذا لا يُعرض محتواه.
viewer-json-too-large = هذا الملف كبير جدًا، لذا لا يُعرض محتواه. يمكن أن يصل حجم JSON إلى 10 ميغابايت.
viewer-diagram-name = مخطط Mermaid
viewer-diagram-reading = جارٍ رسم المخطط…
viewer-diagram-scale = نسبة التكبير
viewer-diagram-fit = ملاءمة
viewer-diagram-fit-tip = العودة إلى الحجم الذي يظهر به المخطط كاملًا
viewer-diagram-large = تكبير
viewer-diagram-large-tip = عرض على كامل النافذة
viewer-diagram-save = حفظ كصورة
viewer-diagram-save-tip = حفظ المخطط على هذا الجهاز كصورة PNG
viewer-diagram-saved = تم الحفظ: { $file }
viewer-diagram-not-saved = تعذّر الحفظ: { $error }
viewer-diagram-no-picture = تعذّر تحويله إلى صورة
viewer-diagram-no-dialog = تعذّر فتح نافذة الحفظ: { $error }
viewer-diagram-not-painted = تعذّر رسم المخطط.
viewer-diagram-too-large = هذا المخطط كبير جدًا، لذا لا يمكن رسمه. يُعرض كنص.
viewer-diagram-too-long = استغرق رسم المخطط وقتًا طويلًا، ولذلك أُوقف. يُعرض كنص.
viewer-diagram-failed = تعذّر رسم المخطط. يُعرض كنص.
viewer-mermaid-no-kind = لا يمكن رسم المخطط، لأنه لا يبدأ بنوعه، مثل flowchart. يُعرض كنص.
viewer-mermaid-other-kind = لا يمكن رسم سوى المخططات الانسيابية ومخططات التسلسل. يُعرض هذا المخطط ({ $kind }) كنص.
viewer-mermaid-not-yet = لا يمكن رسم المخطط، لأنه يستخدم صياغة غير مدعومة بعد. يُعرض كنص.
viewer-mermaid-broken = صياغة Mermaid خاطئة. يُعرض كنص.
viewer-mermaid-broken-at = صياغة Mermaid خاطئة في السطر { $line }. يُعرض كنص.
viewer-mermaid-too-large = هذا الملف كبير جدًا، لذا لا يُعرض محتواه. يمكن أن يصل حجم مخطط Mermaid إلى 1 ميغابايت.
viewer-notebook-not-one = هذا ليس Jupyter Notebook صالحًا. يُعرض الملف كنص.
viewer-notebook-not-one-large = هذا ليس Jupyter Notebook صالحًا. لا يمكن عرض غير الملفات التي لا تتجاوز 1 ميغابايت كنص.
viewer-notebook-old = هذا الـ Jupyter Notebook بتنسيق قديم (nbformat 3 أو أقدم)، ولذلك لا يمكن عرضه كخلايا. يُعرض الملف كنص.
viewer-notebook-old-large = هذا الـ Jupyter Notebook بتنسيق قديم (nbformat 3 أو أقدم)، ولذلك لا يمكن عرضه كخلايا. لا يمكن عرض غير الملفات التي لا تتجاوز 1 ميغابايت كنص.
viewer-notebook-empty = لا توجد خلايا في هذا الدفتر.
viewer-notebook-more-cells = { $count ->
    [one] هذا الدفتر كبير، ولذلك لا تُعرض خلية واحدة متبقية.
    [two] هذا الدفتر كبير، ولذلك لا تُعرض خليتان متبقيتان.
    [few] هذا الدفتر كبير، ولذلك لا تُعرض { $count } خلايا متبقية.
    [many] هذا الدفتر كبير، ولذلك لا تُعرض { $count } خلية متبقية.
   *[other] هذا الدفتر كبير، ولذلك لا تُعرض { $count } خلية متبقية.
}
viewer-notebook-large-cell = هذه الخلية كبيرة جدًا، ولذلك لا تُعرض.
viewer-notebook-more-results = { $count ->
    [one] النتائج كثيرة جدًا، ولذلك لا تُعرض نتيجة واحدة متبقية.
    [two] النتائج كثيرة جدًا، ولذلك لا تُعرض نتيجتان متبقيتان.
    [few] النتائج كثيرة جدًا، ولذلك لا تُعرض { $count } نتائج متبقية.
    [many] النتائج كثيرة جدًا، ولذلك لا تُعرض { $count } نتيجة متبقية.
   *[other] النتائج كثيرة جدًا، ولذلك لا تُعرض { $count } نتيجة متبقية.
}
viewer-notebook-more-lines = { $count ->
    [one] النص طويل جدًا، ولذلك لا يُعرض سطر واحد متبقٍ.
    [two] النص طويل جدًا، ولذلك لا يُعرض سطران متبقيان.
    [few] النص طويل جدًا، ولذلك لا تُعرض { $count } أسطر متبقية.
    [many] النص طويل جدًا، ولذلك لا يُعرض { $count } سطرًا متبقيًا.
   *[other] النص طويل جدًا، ولذلك لا يُعرض { $count } سطر متبقٍ.
}
viewer-notebook-html-cell = محتوى هذه الخلية بتنسيق HTML، ولذلك لا يمكن عرضه هنا.
viewer-notebook-html-cell-pictures = محتوى هذه الخلية بتنسيق HTML، ولذلك تُعرض صوره فقط هنا.
viewer-notebook-html-attachment = محتوى هذا المرفق بتنسيق HTML، ولذلك لا يمكن عرضه هنا.
viewer-notebook-html-attachment-pictures = محتوى هذا المرفق بتنسيق HTML، ولذلك تُعرض صوره فقط هنا.
viewer-notebook-html-result = محتوى هذه النتيجة بتنسيق HTML، ولذلك لا يمكن عرضه هنا.
viewer-notebook-html-result-pictures = محتوى هذه النتيجة بتنسيق HTML، ولذلك تُعرض صوره فقط هنا.
viewer-notebook-attachment-not-shown = لا يمكن عرض محتوى هذا المرفق ({ $type }) هنا.
viewer-notebook-result-not-shown = لا يمكن عرض محتوى هذه النتيجة ({ $type }) هنا.
viewer-notebook-picture-too-large = هذه الصورة كبيرة جدًا، ولذلك لا يمكن عرضها.
viewer-notebook-picture-not-read = تعذّر عرض الصورة.
viewer-frames-play = تشغيل
viewer-frames-stop = إيقاف
viewer-frame-previous = الإطار السابق
viewer-frame-next = الإطار التالي

viewer-play = تشغيل
viewer-pause = إيقاف مؤقت
viewer-sound-not-played = لا يمكن تشغيل الصوت. { $why }
viewer-sound-broken = لا يمكن تشغيل هذا الصوت. الملف تالف، أو أن تنسيقه غير مدعوم.
viewer-sound-timed-out = لم تنتهِ قراءة الصوت خلال 30 ثانية، ولذلك أُوقفت القراءة.
viewer-sound-reader-stopped = توقفت العملية التي تقرأ الصوت قبل أن تنتهي.
viewer-sound-no-device = لم يُعثر على جهاز لإخراج الصوت.
viewer-sound-device-busy = يستخدم تطبيق آخر جهاز إخراج الصوت.
viewer-sound-device-failed = تعذّر استخدام جهاز إخراج الصوت ({ $error }).
viewer-sound-no-library = لا توجد على هذا الجهاز المكتبة اللازمة لتشغيل الصوت (libasound.so.2).
viewer-archive-facts = الملفات: { $count } · { $size } بعد فك الضغط
viewer-archive-cut = عدد الملفات كبير جدًا، ولذلك تُعرض الصفوف من 1 إلى { $count } فقط.
viewer-archive-empty = لا توجد أي ملفات في هذا الأرشيف.
viewer-archive-password = لا يمكن فتحه لأنه محمي بكلمة مرور.
viewer-archive-unsupported = لا يمكن فتحه لأنه مضغوط بطريقة غير مدعومة.
viewer-archive-too-much-memory = لا يمكن فتحه لأنه يحتاج إلى ذاكرة كبيرة جدًا.
viewer-archive-split = لا يمكن فتحه لأنه جزء واحد من أرشيف مقسّم.
viewer-archive-broken = تعذّر فتح الملف. لا يُقرأ كأرشيف، وقد يكون تالفًا.
viewer-archive-broken-file = تعذّر استخراج الملف من الأرشيف. قد يكون تالفًا.
viewer-archive-no-file = لا يمكن فتحه لأنه رابط أو عنصر آخر بلا محتوى خاص به.

## Of a mail

# Under the box, after the mail's own size.
viewer-mail-facts = { $count ->
    [one] مرفق واحد
    [two] مرفقان
    [few] { $count } مرفقات
    [many] { $count } مرفقًا
   *[other] { $count } مرفق
}
viewer-mail-no-subject = (بلا موضوع)
# Before what they are of, in a narrow column.
viewer-mail-from = من
viewer-mail-to = إلى
viewer-mail-cc = Cc
viewer-mail-date = التاريخ
# The name given to an attachment that has none, also as it is saved. { $extension }: such as .png, or empty.
viewer-mail-unnamed = مرفق { $number }{ $extension }
# In place of the text, as the two after it.
viewer-mail-no-body = لا يوجد نص في هذه الرسالة.
viewer-mail-only-rtf = لا يمكن عرض نص هذه الرسالة لأنه بتنسيق غير مدعوم (RTF).
viewer-mail-sealed = لا يمكن عرض نص هذه الرسالة لأنه مشفّر أو موقّع رقميًا (S/MIME أو PGP).
# Under the text.
viewer-mail-cut = النص طويل، ولذلك يُعرض أول 1 MB منه فقط.
viewer-mail-broken = تعذّر فتح الملف. لا يُقرأ كرسالة بريد إلكتروني، وقد يكون تالفًا.
# Of an attachment, as those below.
viewer-mail-broken-file = تعذّر استخراج الملف من الرسالة. قد يكون تالفًا.
viewer-mail-no-contents = محتوى هذا الملف غير موجود في الرسالة.
viewer-mail-embedded = لا يمكن استخراجه لأنه شكل أو جدول مضمّن في النص.

## Of a file held by another, as by an archive or a mail

viewer-image-broken = تعذّر عرض الصورة. قد تكون تالفة.
viewer-image-too-large = الصورة كبيرة جدًا، ولذلك لا تُعرض.
viewer-inner-save-timed-out = لم ينتهِ الحفظ خلال 10 دقائق، ولذلك أُوقف.
viewer-inner-save-stopped = توقفت العملية التي تستخرج الملف قبل أن تنتهي.
viewer-video-press = { $name } (اضغط للتشغيل)
viewer-full-screen = ملء الشاشة
viewer-full-screen-leave = الخروج من ملء الشاشة
viewer-video-broken = لا يمكن تشغيل هذا الفيديو. الملف تالف، أو أن تنسيقه غير مدعوم.
viewer-video-no-picture = لا يحتوي هذا الملف على فيديو.
viewer-video-codec = لا يمكن تشغيل هذا الفيديو. فيديو { $what } غير مدعوم.
viewer-video-codec-in-webm = لا يمكن تشغيل هذا الفيديو. فيديو { $what } داخل ملف webm غير مدعوم.
viewer-video-h264-not-here = لا يمكن تشغيل هذا الفيديو. لا يمكن تشغيل فيديو H.264 على نظام التشغيل هذا. قد يتمكن تطبيق آخر من فتحه.
viewer-video-h264-no-media-foundation = لا يمكن تشغيل هذا الفيديو. لا يحتوي نظام Windows هذا على الميزة التي تشغّل فيديو H.264 (Media Foundation).
viewer-video-h264-refused = لا يمكن تشغيل هذا الفيديو. لا يستطيع macOS تشغيل فيديو H.264 هذا ({ $what }).
viewer-video-timed-out = لم تنتهِ قراءة الفيديو خلال 30 ثانية، ولذلك أُوقفت القراءة.
viewer-video-reader-stopped = توقفت العملية التي تقرأ الفيديو قبل أن تنتهي.
viewer-video-silent = لا يمكن تشغيل الصوت. { $why }
viewer-video-sound-codec = لا يوجد صوت. صوت { $what } غير مدعوم.
viewer-video-sound-unknown = لا يوجد صوت. تنسيق الصوت هذا غير مدعوم.
viewer-video-sound-aac = لا يوجد صوت. هذا النوع من صوت AAC غير مدعوم.
viewer-video-sound-aac-channels = لا يوجد صوت. صوت AAC بـ 3 قنوات أو أكثر غير مدعوم.
viewer-video-sound-not-aac = لا يوجد صوت. لا يُدعم أي صوت غير AAC.
viewer-video-sound-opus = لا يوجد صوت. صوت Opus هذا غير مدعوم.
viewer-video-sound-opus-channels = لا يوجد صوت. صوت Opus بـ 3 قنوات أو أكثر غير مدعوم.
viewer-video-sound-vorbis = لا يوجد صوت. صوت Vorbis هذا غير مدعوم.
viewer-video-sound-in-webm = لا يوجد صوت. لا يُدعم أي صوت غير Opus وVorbis.
viewer-part-whole = لم يسمح خادم Gasho بقراءة الملف من منتصفه
viewer-part-changed = تغيّر الملف أثناء القراءة
viewer-pdf-broken = تعذّر فتح الملف. لا يُقرأ كملف PDF، وقد يكون تالفًا.
viewer-pdf-locked = لا يمكن فتحه لأنه محمي بكلمة مرور.
viewer-pdf-unknown-lock = لا يمكن فتح ملف PDF هذا لأن طريقة تشفيره غير مدعومة.
viewer-page-not-shown = لا يمكن عرض هذه الصفحة. { $why }
viewer-page-not-shown-zoomed = لا يمكن عرض هذه الصفحة بمستوى التكبير هذا. { $why }
viewer-page-timed-out = لم ينتهِ رسم الصفحة خلال 30 ثانية، ولذلك أُوقف.
viewer-page-stopped = توقفت العملية التي ترسم الصفحة قبل أن تنتهي.
viewer-page-drawing = جارٍ رسم الصفحة…
viewer-page-not-shown-short = تعذّر الرسم
viewer-page-drawing-short = جارٍ الرسم…
viewer-word-broken = تعذّر فتح الملف. لا يُقرأ كملف Word، وقد يكون تالفًا أو بتنسيق آخر.
viewer-word-no-text = تعذّر فتح الملف. لا يمكن قراءة أي نص منه. قد يكون تالفًا أو لا يحتوي إلا على صور.
viewer-word-95 = تعذّر فتح الملف. لا يمكن قراءة نص الملفات المُنشأة في Word 95 باليابانية وبعض اللغات الأخرى.
viewer-word-doc-note = هذا الملف بتنسيق Word قديم، ولذلك يُعرض نصه وجداوله فقط. يختلف مظهره عن الأصل.
viewer-powerpoint-broken = تعذّر فتح الملف. لا يُقرأ كملف PowerPoint، وقد يكون تالفًا أو بتنسيق آخر.
viewer-powerpoint-empty = لا توجد أي شريحة.
viewer-powerpoint-ppt-note = هذا الملف بتنسيق PowerPoint قديم، ولذلك يُعرض نص شرائحه فقط. يختلف مظهره عن الأصل.
viewer-chart-not-shown = تعذّر عرض هذا المخطط.
viewer-chart-title = عنوان المخطط
viewer-chart-axis-title = عنوان المحور
viewer-chart-series = سلسلة { $number }
viewer-chart-hundreds = مئات
viewer-chart-thousands = آلاف
viewer-chart-ten-thousands = عشرات الآلاف
viewer-chart-hundred-thousands = مئات الآلاف
viewer-chart-millions = ملايين
viewer-chart-ten-millions = عشرات الملايين
viewer-chart-hundred-millions = مئات الملايين
viewer-chart-billions = مليارات
viewer-chart-trillions = تريليونات
viewer-zoom = مستوى التكبير
viewer-zoom-in = تكبير
viewer-zoom-out = تصغير
viewer-zoom-width = ملاءمة العرض
viewer-zoom-width-tip = ملاءمة عرض الصفحات مع عرض الإطار
viewer-zoom-whole = ملاءمة الشريحة
viewer-zoom-whole-tip = ملاءمة الشريحة كلها داخل الإطار
viewer-slide-previous = الشريحة السابقة
viewer-slide-next = الشريحة التالية
viewer-excel-locked = لا يمكن فتحه لأنه محمي، بكلمة مرور مثلًا.
viewer-excel-broken = تعذّر فتح الملف. الملف تالف، أو أنه ليس ملف Excel.
viewer-excel-too-wide = لا يمكن عرضه لأن الخلايا تشغل نطاقًا كبيرًا جدًا. اضغط على "فتح في تطبيق آخر" لفتحه في Excel أو تطبيق مشابه.
viewer-sheet-empty = لا توجد في هذه الورقة خلايا لعرضها.
viewer-sheet-not-read = تعذّرت قراءة هذه الورقة. اضغط على "فتح في تطبيق آخر" لعرضها.
viewer-sheet-timed-out = لم تنتهِ قراءة هذه الورقة خلال 30 ثانية، ولذلك أُوقفت القراءة. اضغط على "فتح في تطبيق آخر" لعرضها.
viewer-table-cut = الجدول كبير، ولذلك تُعرض الصفوف من 1 إلى { $count } فقط.
viewer-table-cut-in-row = الجدول كبير، ولذلك تُعرض الصفوف من 1 إلى { $count } فقط، والأخير منها جزئيًا.
viewer-table-cell = الصف { $row } · { $column }

viewer-database-not-sqlite = تعذّر فتح الملف. إنه مشفّر، أو ليس قاعدة بيانات SQLite.
viewer-database-broken = تعذّر فتح الملف. إنه تالف، ولذلك لا يمكن قراءته.
viewer-database-no-tables = لا توجد جداول في قاعدة البيانات هذه.
viewer-database-table-unread = تعذّرت قراءة صفوف هذا الجدول.
viewer-database-wal = قاعدة البيانات هذه في وضع WAL. قد لا تظهر بعد الصفوف المكتوبة للتو.
viewer-database-rows = { $count ->
    [one] صف واحد
    [two] صفان
    [few] { $count } صفوف
    [many] { $count } صفًا
   *[other] { $count } صف
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ صف
    [two] { $count }+ صف
    [few] { $count }+ صفوف
    [many] { $count }+ صفًا
   *[other] { $count }+ صف
}
viewer-database-rows-cut = بعض الصفوف غير معروضة لأنها تحتوي على قيم كبيرة.
viewer-database-rows-unread = تعذّرت قراءة بعض الصفوف.
viewer-database-cell-unread = تتعذّر القراءة
viewer-database-cell-text = نص، { $size }
viewer-database-cell-binary = بيانات ثنائية، { $size }
