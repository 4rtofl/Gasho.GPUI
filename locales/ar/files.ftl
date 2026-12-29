# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = الملفات
files-new = ملف جديد
files-new-tip = إنشاء ملف جديد في هذا المجلد
files-edit = تحرير
files-edit-tip = تحرير هذا الملف
files-edit-read-only = لا يمكن الكتابة في هذا الملف (للقراءة فقط)
# Discards the unsaved edits, once asked.
files-stop-editing = إلغاء
files-save-tip = حفظ (Ctrl+S، { "\u2066⌘S\u2069" })

## A new file

files-new-name = اسم الملف الجديد (يُنشأ في هذا المجلد)
files-create = إنشاء
files-creating = جارٍ الإنشاء…
files-not-created = تعذّر إنشاء الملف.
# Under the name, while it cannot be a file’s.
files-name-missing = أدخل اسمًا للملف.
files-name-spaces = لا يمكن أن يبدأ اسم الملف أو ينتهي بمسافة.
files-name-not-allowed = لا يمكن استخدام هذا الاسم.
files-name-slash = لا يمكن أن يحتوي الاسم على /. لإنشاء الملف في مجلد آخر، افتح ذلك المجلد أولًا.
files-name-control = لا يمكن أن يحتوي اسم الملف على فواصل أسطر أو أحرف تحكم.
files-name-long = اسم الملف طويل جدًا.

## The files of a folder

files-empty-folder = هذا المجلد فارغ.
files-truncated = { $count ->
    [one] يُعرض أول عنصر فقط حسب الاسم.
    [two] يُعرض أول عنصرين فقط حسب الاسم.
    [few] يُعرض أول { $count } عناصر فقط حسب الاسم.
    [many] يُعرض أول { $count } عنصرًا فقط حسب الاسم.
   *[other] يُعرض أول { $count } عنصر فقط حسب الاسم.
}
# { $time }: a time of day.
files-read-at = تم التحميل في { $time }
# At the right of a file’s name, why it cannot be opened.
files-outside = خارج المجلد
files-outside-tip = لا يمكن فتح الروابط التي تشير إلى خارج مجلد الجلسة.
files-broken-link = رابط معطّل
files-cannot-open = لا يمكن فتحه
# At the right of a file’s name: it is being edited.
files-unsaved = غير محفوظ

## A file

# { $time }: how long ago, such as 5 minutes ago.
files-changed = آخر تحديث { $time }
files-lines = { $count ->
    [one] سطر واحد
    [two] سطران
    [few] { $count } أسطر
    [many] { $count } سطرًا
   *[other] { $count } سطر
}
files-crlf = فواصل الأسطر في هذا الملف هي CRLF، وتبقى CRLF عند حفظه.
files-read-only = للقراءة فقط
files-unsaved-changes = تغييرات غير محفوظة
# { $time }: a time of day.
files-saved = تم الحفظ ({ $time })
# Two buttons side by side: the file as it is to look, and as it is written.
files-view = معاينة
files-source = نص
files-wrap = التفاف
files-wrap-tip = التفاف الأسطر الطويلة
files-too-large = هذا الملف أكبر من أن يُعرض ({ $size }). الحد الأقصى للنصوص 1 ميغابايت، وللصور 5 ميغابايت.
files-not-text = هذا ليس ملفًا نصيًا (فهو ثنائي، أو ترميزه ليس UTF-8)، لذا لا يُعرض.
files-empty-file = هذا الملف فارغ.

## The encoding a file is read in (src/ui/files_panel/encoding.rs)

# In the field where the encoding a file is read in is picked, beside names such as Shift_JIS: Gasho tells it itself.
files-encoding-auto = تلقائي
# Of a file whose text is not UTF-8.
files-view-only = للعرض فقط
files-view-only-tip = لا يمكن التحرير والحفظ إلا للملفات التي تُقرأ بشكل صحيح بترميز UTF-8
# Over "CRLF", for a file that is only looked at.
files-crlf-view-only = فواصل الأسطر في هذا الملف هي CRLF.
# In place of the text, while it is read in the one picked.
files-loading = جارٍ التحميل…
# "The field above" is where the encoding is picked.
files-line-too-long = أحد الأسطر طويل جدًا، لذا لا يُعرض النص. إذا كان الترميز غير صحيح، فاختر ترميزًا آخر من الحقل أعلاه.
files-not-text-in-encoding = تتعذّر قراءة هذا الملف كنص، لذا لا يُعرض. جرّب اختيار ترميز آخر من الحقل أعلاه.

## Saving a file

files-not-saved = تعذّر حفظ الملف.
# The connection was lost while a file was being created or saved.
files-conflict = تغيّر هذا الملف بعد أن بدأت تحريره (ربما غيّره Claude). إذا استبدلته، فستُفقد تلك التغييرات.
# The same, as it is said after it was not saved for that.
files-conflict-refused = لم يُحفظ الملف. لقد تغيّر بعد أن بدأت تحريره (ربما غيّره Claude). إذا استبدلته، فستُفقد تلك التغييرات.
files-overwrite = استبدال الملف
files-discard-and-reload = تجاهل التعديلات وإعادة التحميل
# Questions, which OK and Cancel answer.
files-discard-and-reload-question = هل تريد تجاهل تعديلاتك وتحميل الملف كما هو الآن؟
files-discard-question = هل تريد تجاهل التغييرات غير المحفوظة وإنهاء التحرير؟
# What Chromium asks before a page with something unsaved is left.
files-leave-title = هل تريد مغادرة الموقع؟
files-leave-detail = قد لا تُحفظ التغييرات التي أجريتها.
files-leave = مغادرة
# Whether it is shown as text, and whether its lines wrap.
files-view-not-kept = تعذّر حفظ طريقة عرض الملفات. { $error }

## A picture

files-image-loading = جارٍ تحميل الصورة…
# { $type }: such as image/heic.
files-image-format = لا يمكن عرض الصور بهذا التنسيق ({ $type }).
files-image-unreadable = تعذّرت قراءة بيانات الصورة.
files-image-not-decoded = تعذّر فك ترميز الصورة. { $error }
files-image-not-read = تعذّرت قراءة هذا الملف كصورة، لذا لا يُعرض.
files-image-too-large = هذه الصورة أكبر من أن تُعرض ({ $size }). الحد الأقصى للصور 5 ميغابايت.
files-image-previous = الصورة السابقة (→)
files-image-next = الصورة التالية (←)
# On a percentage, such as 50%.
files-image-scale = نسبة التكبير
files-image-fit = ملاءمة
files-image-fit-tip = العودة إلى الحجم الذي تظهر به الصورة كاملة

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = العودة إلى الجلسة
files-panel-width-not-kept = تعذّر حفظ عرض اللوحة. { $error }
# { $name }: a working server.
files-session-not-found = لم يُعثر على هذه الجلسة. إما أنها انتهت، أو أن gasho-daemon على { $name } غير متصل.
files-session-not-found-unnamed = لم يُعثر على هذه الجلسة. إما أنها انتهت، أو أن gasho-daemon على خادم العمل هذا غير متصل.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = الطرفية
files-terminal-end = إنهاء shell
files-terminal-opening = جارٍ الفتح…
files-terminal-reopen = إعادة الفتح
files-terminal-reconnecting = جارٍ إعادة الاتصال بخادم Gasho…
files-terminal-exited = انتهى shell.
# { $code }: a number, such as 130.
files-terminal-exited-code = انتهى shell (رمز الخروج { $code }).
files-terminal-exited-error = انتهت الطرفية: { $error }
files-terminal-not-opened = تعذّر فتح الطرفية.
# Why it cannot be opened. { $plugin }: the name of a plugin.
files-terminal-hub-old = لا يدعم إصدار gasho-hub هذا الطرفية. حدّث gasho-hub.
files-terminal-not-permitted = ليس لدى { $plugin } إذن بفتح طرفية (permissions في gasho-plugin.json).
files-terminal-server-unknown = خادم العمل هذا غير معروف.
files-terminal-daemon-old = إصدار gasho-daemon على خادم العمل هذا قديم ولا يتيح فتح الطرفية. حدّث gasho-daemon.
files-terminal-no-session = هذه الجلسة غير موجودة على خادم العمل.
