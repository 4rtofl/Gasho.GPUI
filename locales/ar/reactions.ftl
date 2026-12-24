# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = الأتمتة
# Over the automations; those they ran are under reactions-history.
reactions-automations-list = كل عمليات الأتمتة
reactions-automations-none = لا توجد عمليات أتمتة. لإنشاء واحدة، اطلبها في جلسة، مثل «عند مراجعة PR، شغّل { "\u2066/auto-review-triage\u2069" }.»
reactions-with-chrome = مع Chrome
reactions-with-chrome-tip = يتوفر Claude in Chrome في الجلسات التي تبدؤها
reactions-draft = مسودة (لم يُحدَّد بعد ما الذي تفعله ومتى)
# { $conditions }: the conditions below, with common-comma between them.
reactions-conditions = الشروط: { $conditions }
reactions-folder-undecided = لم يُحدَّد بعد
# The text sent to the session it starts.
reactions-prompt = التوجيه
reactions-working-server = خادم العمل
reactions-last-run = آخر تشغيل
reactions-never-ran = لا يوجد بعد

## The list of the Reactions

reactions-new = { "\u200F" }Reaction جديد
# The groups, and the badges of the automations: 停止中 is one paused.
reactions-group-draft = مسودات
reactions-enabled = نشط
reactions-paused = متوقف مؤقتًا
reactions-none-yet = لا توجد Reactions بعد
reactions-none-yet-how = اختر رمزًا تعبيريًا واسمًا لإنشاء Reaction، ثم حدّد في محادثته ما الذي يفعله ومتى.
# { $names }: working servers, with reactions-side-by-side between them.
reactions-older-daemon = إصدار gasho-daemon قديم على { $names }، لذا لا تظهر هنا عمليات الأتمتة الموجودة هناك. حدّث gasho-daemon لتظهر على شكل Reactions.

## A Reaction and its conversation

reactions-not-found = لم يُعثر على هذا الـ Reaction. إما أنه حُذف، أو أن خادم العمل الخاص به غير متصل.
reactions-chat-preparing = جارٍ تجهيز المحادثة…
reactions-chat-failed = تعذّر تجهيز المحادثة.
reactions-offline = { $server } غير متصل. يمكنك متابعة المحادثة بعد عودة الاتصال.
reactions-intro-draft = حدّد في هذه المحادثة ما الذي يفعله ومتى. اكتب مثلًا «عند ورود مراجعة تطلب تغييرات على PR في 4rtofl/Gasho.Epic، شغّل { "\u2066/auto-review-triage\u2069" } في الـ worktree الخاص به.»
reactions-intro = في هذه المحادثة، يمكنك تغيير الحدث والشروط والتوجيه، أو الإيقاف المؤقت. وتُنشر هنا نتيجة كل تشغيل.
reactions-pause = إيقاف مؤقت
reactions-resume = استئناف
reactions-resume-undecided = يمكنك تفعيله بعد تحديد ما الذي يفعله ومتى
reactions-run-now = تشغيل الآن
reactions-run-undecided = يمكنك تشغيله بعد تحديد ما الذي يفعله ومتى
reactions-run-needs-pr = يعمل هذا الـ Reaction في worktree فرع الـ PR، لذا لا يمكن تشغيله الآن دون PR
reactions-run-needs-session = يعمل هذا الـ Reaction في مجلد الجلسة التي توقفت، لذا لا يمكن تشغيله الآن دون جلسة متوقفة
reactions-edit = تغيير الاسم والرمز التعبيري
# Beside 削除する and やめる, in little room.
reactions-delete-note = تُحذف محادثته أيضًا.

## Its dialog

reactions-new-note = اختر الرمز التعبيري والاسم اللذين يظهران في الشريط الجانبي والقائمة. بعد الإنشاء، حدّد في محادثته ما الذي يفعله ومتى.
reactions-edit-note = غيّر الرمز التعبيري والاسم اللذين يظهران في الشريط الجانبي والقائمة.
reactions-emoji = الرمز التعبيري للأيقونة
reactions-no-emoji = بلا رمز تعبيري (الأحرف الأولى من الاسم)
reactions-create = إنشاء
reactions-creating = جارٍ الإنشاء…
reactions-name-empty = أدخل اسمًا.
reactions-name-long = الحد الأقصى لطول الاسم { $max } حرفًا.
reactions-name-taken = يوجد Reaction آخر بهذا الاسم على خادم العمل هذا.
reactions-not-created = تعذّر الإنشاء.
reactions-not-run = تعذّر التشغيل.

## What starts it (src/automation.rs)

# { $repo }: such as 4rtofl/Gasho.Epic.
reactions-when-review = عند مراجعة PR في { $repo }
reactions-when-checks = عند انتهاء CI لـ PR في { $repo }
reactions-when-comment-issue = عند إضافة تعليق إلى issue في { $repo }
reactions-when-comment-pr = عند إضافة تعليق إلى PR في { $repo }
reactions-when-comment = عند إضافة تعليق إلى issue أو PR في { $repo }
reactions-when-review-request = عند طلب مراجعة PR في { $repo }
# { $time }: such as 09:00. { $days }: of time-weekdays, with reactions-side-by-side between them.
reactions-when-days = كل { $days } في { $time }
reactions-when-every-day = كل يوم في { $time }
# Of the sessions in a folder.
reactions-when-stopped-question = عند توقف جلسة لطرح سؤال
reactions-when-stopped-ended = عند انتهاء جولة في جلسة
reactions-when-stopped-either = عند توقف جلسة لطرح سؤال أو عند انتهاء جولة فيها
# How it stops is one this app does not know.
reactions-when-stopped = عند توقف جلسة
reactions-when-unknown = مشغّل لا يستطيع هذا الإصدار من Gasho قراءته
# Between days of the week, or working servers: { $before } is one or more of them, and { $next } the next.
reactions-side-by-side = { $before } و{ $next }
reactions-worktree-of-pr = الـ worktree الخاص بفرع الـ PR
reactions-folder-of-stopped = مجلد الجلسة التي توقفت

## The conditions on it, listed after reactions-conditions

# { $author }, { $reviewer }: logins on GitHub.
reactions-if-reviewed-by = المراجعة من { $author }
reactions-if-approved = نتيجة المراجعة موافقة
reactions-if-changes-requested = نتيجة المراجعة طلب تغييرات
reactions-if-commented = نتيجة المراجعة تعليق
# A verdict this app has no words for, as GitHub names it.
reactions-if-verdict = نتيجة المراجعة { $state }
reactions-if-body = النص يحتوي على «{ $body }»
reactions-if-success = نجحت الفحوصات
reactions-if-failure = فشلت الفحوصات
reactions-if-result = نتيجة الفحوصات { $state }
reactions-if-comment-by = التعليق من { $author }
# Also in an event, with the next two: of whom the review was requested, and whose PR it is.
reactions-requested-of = الطلب موجّه إلى { $reviewer }
reactions-requested-of-me = الطلب موجّه إليك
reactions-pr-of = { "\u200F" }PR من { $author }
# { $folder }: its path.
reactions-if-session-in = الجلسة ضمن { $folder }
# Of the question the session asks, or of its last reply.
reactions-if-question = السؤال يحتوي على «{ $body }»
reactions-if-last-reply = الرد الأخير يحتوي على «{ $body }»
reactions-if-question-or-reply = السؤال أو الرد الأخير يحتوي على «{ $body }»

## The event that ran it

reactions-event-review = مراجعة
reactions-event-checks = انتهاء CI
reactions-event-comment = تعليق
reactions-event-review-request = طلب مراجعة
reactions-event-question = سؤال من جلسة
reactions-event-turn-ended = انتهاء جولة
reactions-event-stopped = توقف جلسة
reactions-event-schedule = الموعد: { $time }
# By ▷.
reactions-event-manual = تشغيل يدوي
# { $kind }: one of the first four above. { $what }: the number and title of what it was on, such as #12 Fix it.
reactions-event = { "\u200F" }{ $kind }: { $what }
# { $detail }: who, and the verdict or the result, with common-dot between them.
reactions-event-detail = { "\u200F" }{ $event } ({ $detail })
reactions-verdict-approved = موافقة
reactions-verdict-changes-requested = طلب تغييرات
reactions-verdict-commented = تعليق
reactions-result-success = نجاح
reactions-result-failure = فشل

## What came of a run

reactions-skipped-no-worktree = تم التخطي لعدم وجود worktree
reactions-skipped-daily-limit = تم التخطي لبلوغ الحد اليومي
reactions-not-started = تعذّر البدء
reactions-running = قيد التشغيل
reactions-no-reply = لا يوجد نص للرد
reactions-open-session = فتح الجلسة
reactions-session-ended = انتهت الجلسة

## The records of the runs

reactions-history = السجل
reactions-history-note = ما فعلته الـ Reactions في كل مرة عملت فيها
reactions-filter-automations = تصفية عمليات الأتمتة حسب الاسم أو الحدث
reactions-filter = تصفية الـ Reactions حسب الاسم أو الحدث
reactions-runs = { $count ->
    [one] مرة واحدة
    [two] مرتان
    [few] { $count } مرات
    [many] { $count } مرة
   *[other] { $count } مرة
}
reactions-no-runs = لا يوجد سجل بعد.
reactions-runs-shown = عرض { $shown } من { $total }
reactions-runs-more = عرض المزيد ({ $count })
# The headings of the columns; the name is under 自動処理, or Reaction as it is.
reactions-column-time = الوقت
reactions-column-automation = الأتمتة
reactions-column-event = الحدث
reactions-column-result = النتيجة
reactions-sort-none = الفرز: الترتيب الافتراضي
reactions-sort-time = الفرز: الوقت
reactions-sort-automation = الفرز: الأتمتة
reactions-sort-reaction = الفرز: Reaction
reactions-name-deleted = { $name } (محذوف)
reactions-history-not-loaded = تعذّر تحميل السجل.
# { $server }: the working server whose records could not be read, and { $why } such as the text above.
reactions-history-failed = { "\u200F" }{ $server }: { $why }

## A post in its conversation

# Before the event, on its line.
reactions-post-event = الحدث:{ " " }
reactions-post-skipped = تم التخطي
reactions-post-done = تم
reactions-post-working = قيد العمل…
reactions-post-no-reply = لا يوجد نص للرد.
