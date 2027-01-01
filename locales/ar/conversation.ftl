# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

# On the line the calls of tools in a row are folded into.
conversation-tools = { $count ->
    [one] استدعاء واحد لأداة
    [two] استدعاءان للأدوات
    [few] { $count } استدعاءات للأدوات
    [many] { $count } استدعاءً للأدوات
   *[other] { $count } استدعاء للأدوات
}
conversation-tool-input = المدخلات
# Over what a tool gave back, and how long it is.
conversation-tool-result = { $count ->
    [one] النتيجة (حرف واحد)
    [two] النتيجة (حرفان)
    [few] النتيجة ({ $count } أحرف)
    [many] النتيجة ({ $count } حرفًا)
   *[other] النتيجة ({ $count } حرف)
}
conversation-tool-error = { $count ->
    [one] خطأ (حرف واحد)
    [two] خطأ (حرفان)
    [few] خطأ ({ $count } أحرف)
    [many] خطأ ({ $count } حرفًا)
   *[other] خطأ ({ $count } حرف)
}
# Over what a tool gave back where its length is not said: it has not come yet, or a skill began.
conversation-tool-result-label = النتيجة
conversation-tool-no-result = (لا شيء بعد)
conversation-tool-no-output = (لا مخرجات)
# At the end of a call's line, when it failed.
conversation-tool-failed = خطأ
# At the end of the line the calls are folded into: how many failed.
conversation-tools-failed = { $count ->
    [one] خطأ واحد
    [two] خطآن
    [few] { $count } أخطاء
    [many] { $count } خطأً
   *[other] { $count } خطأ
}
# Over what a subagent was told, and what it did.
conversation-subagent = وكيل فرعي
# The button over a block of code, and what it says once pressed.
conversation-copy = نسخ
conversation-copied = تم النسخ

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = خادم العمل «{ $server }» غير متصل. يُحمَّل الباقي عند عودة الاتصال.
conversation-not-loaded = تعذّر تحميل المحادثة: { $error }
conversation-empty = لا توجد رسائل بعد
conversation-loading-older = جارٍ تحميل الرسائل الأقدم…

## Lines of the conversation

# In place of what cannot be read.
conversation-unreadable = لا يمكن عرض هذا السطر
conversation-interrupted = تمت المقاطعة
# Claude Code put a summary in place of the conversation before it.
conversation-summarized = تم تلخيص المحادثة
# On a link that is not opened.
conversation-link-disabled = عُطّل الرابط حفاظًا على الأمان

## What the person sent

# Over the list of the messages sent.
conversation-sent = الرسائل التي أرسلتها
# In place of an image that was sent.
conversation-image = صورة
# Under a message, or a shell command, that waits or is on its way.
conversation-pending-command = بانتظار التشغيل (عند انتهاء العمل)
conversation-pending-running = قيد التشغيل…
conversation-pending-message = بانتظار الإرسال (عند انتهاء العمل)
conversation-pending-step = بانتظار الإرسال (بعد الخطوة الحالية)

## Files and images

# On a file or an image, by its name or its path.
conversation-press-to-show = { $name } (انقر للعرض)
conversation-press-to-save = { $name } (انقر للحفظ)
conversation-press-to-enlarge = { $name } (انقر للتكبير)
conversation-files-offline = خادم العمل غير متصل، ولذلك لا يمكن حفظ الملفات.
conversation-media-offline = خادم العمل غير متصل، ولذلك لا يمكن عرض الصور ومقاطع الفيديو.
conversation-media-files-offline = خادم العمل غير متصل، ولذلك لا يمكن عرض الصور ومقاطع الفيديو ولا حفظ الملفات.
# Why the files Claude sent did not come. { $error }: what the tool said, or conversation-no-reason.
conversation-files-not-sent = تعذّر الإرسال: { $error }
conversation-no-reason = (لم يُسجَّل أي سبب)
# An image that is a link in the text. { $name }: what it shows, or its address.
conversation-image-named = صورة: { $name }
# In an image's place, { $name } in bold. { $type }: image/heic, or conversation-type-unknown.
conversation-image-unsupported = { $name }: لا يمكن عرض هذا التنسيق ({ $type })
conversation-image-missing = { $name }: لا يمكن العرض (ربما حُذف الملف أو نُقل)
conversation-type-unknown = نوع غير معروف

## An image over the whole window

conversation-viewer-previous = السابق (→)
conversation-viewer-next = التالي (←)
conversation-viewer-unsupported = لا يمكن عرض هذا التنسيق ({ $type })
conversation-viewer-missing = لا يمكن العرض (ربما حُذف الملف أو نُقل)
conversation-viewer-unreadable = تعذّرت قراءة الصورة. ربما لم يعد الملف موجودًا، أو أن خادم العمل غير متصل.
# On how large the image is shown, such as 80%.
conversation-viewer-scale = التكبير
conversation-viewer-fit = ملاءمة
conversation-viewer-fit-tip = ملاءمة الصورة كاملةً ضمن العرض

## The sessions an orchestrator handed work to (src/ui/trial/subtasks.rs).

# Over the list of those at work, in the orchestrator's conversation.
conversation-subtasks = الأعمال الموكَلة
# The buttons of one of them: its conversation in the panel beside, and its work stopped.
conversation-subtask-open = فتح
conversation-subtask-stop = إيقاف
conversation-subtask-stopping = جارٍ الإيقاف…
conversation-subtask-stop-tip = مقاطعة هذا العمل. تبقى محادثته، ويمكنك فتحها لاحقًا
# Why one goes on, where nothing more is told.
conversation-subtask-not-stopped = تعذّر الإيقاف
# In the panel: opens its conversation over the whole window.
conversation-subtask-full = فتح بملء الشاشة
# On the line of where they were handed out.
conversation-subtasks-given = { $count ->
    [one] تم توكيل عمل واحد
    [two] تم توكيل عملين
    [few] تم توكيل { $count } أعمال
    [many] تم توكيل { $count } عملًا
   *[other] تم توكيل { $count } عمل
}
# How each goes, at the end of its row.
conversation-subtask-working = قيد العمل
conversation-subtask-done = تم
conversation-subtask-stopped = تم الإيقاف
# It failed, or was stopped.
conversation-subtask-unfinished = لم يكتمل
conversation-subtask-not-started = تعذّر البدء: { $error }
conversation-subtasks-used = الوكلاء المكلَّفون
conversation-subtasks-more = { $count ->
    [one] وكيل واحد آخر
    [two] وكيلان آخران
    [few] { $count } وكلاء آخرين
    [many] { $count } وكيلًا آخر
   *[other] { $count } وكيل آخر
}
