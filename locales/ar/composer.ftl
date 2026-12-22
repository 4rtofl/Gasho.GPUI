# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = افتراضي ({ $model })
composer-model-default-note = نموذج Claude Code الافتراضي (الموصى به)
# { $ago }: how long ago, such as 3 hours ago.
composer-model-default-note-checked = نموذج Claude Code الافتراضي (الموصى به) (تم التحقق { $ago })
composer-model-opus-note = للأعمال المعقدة والمهام اليومية
composer-model-fable-note = لأصعب المشكلات
composer-model-sonnet-note = كفء في المهام البسيطة
composer-model-haiku-note = أسرع الإجابات عن الأسئلة القصيرة
composer-model-now = النموذج الحالي
composer-model-now-note = النموذج الذي تستخدمه هذه الجلسة الآن
composer-model-api-note = نموذج اتصال API (لا يمكن تبديله)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = نماذج أخرى
# A badge on what the session uses now, and on a tool it has on.
composer-now = الآن
composer-tool-on-now = مفعّل الآن
composer-switches-on-send = يتم التبديل عند الإرسال
# { $names }: the model and the effort level picked, or one of them.
composer-switches-on-send-to = يتم التبديل إلى { $names } عند الإرسال
composer-effort-low = الأولوية للسرعة
composer-effort-medium = قياسي
composer-effort-high = يفكّر بتأنٍّ
composer-effort-xhigh = يفكّر بتأنٍّ أكبر
composer-effort-max = يفكّر بأقصى قدر من التأنّي
composer-effort-and-ultracode = Effort وUltracode
composer-tools-heading = الأدوات
composer-tools-both = Ultracode وFast
composer-ultracode-note = يستخدم عدة وكلاء في كل مهمة (في هذه الجلسة فقط)
composer-fast-note = يسرّع الإخراج (في هذه الجلسة فقط، ويستهلك رصيد الاستخدام)

## The message box

composer-placeholder = اكتب توجيهًا للوكيل…
composer-chat-placeholder = اكتب رسالة…
# In place of the text field, in a session that Gasho did not start.
composer-read-only = لا يمكن الكتابة إلى هذه الجلسة من Gasho
# A badge: what is written is a shell command.
composer-shell = أمر shell
# The send button, under the pointer.
composer-send = إرسال
composer-send-run = تشغيل
composer-send-schedule = جدولة
composer-send-stop = إيقاف (Esc)
composer-session-starting = بانتظار بدء الجلسة…
composer-session-ended = انتهت هذه الجلسة

## The line under the message box

# { $keys }: the keys that do it, drawn as keys.
composer-hint-send = { $keys } للإرسال
composer-hint-run = { $keys } لتشغيل أمر shell
composer-hint-break = { $keys } لسطر جديد
composer-hint-not-started-here = لم تبدأ هذه الجلسة من Gasho، ولذلك لا يمكن الإرسال إليها
composer-not-sent = تعذّر الإرسال. أُعيد ما كتبته إلى مربع الرسالة.
composer-too-long = رسالتك طويلة جدًا
composer-waiting-to-send = { $count ->
    [one] رسالة واحدة بانتظار الإرسال. ستُرسل عند انتهاء العمل.
    [two] رسالتان بانتظار الإرسال. ستُرسلان بالترتيب عند انتهاء العمل.
    [few] { $count } رسائل بانتظار الإرسال. ستُرسل بالترتيب عند انتهاء العمل.
    [many] { $count } رسالة بانتظار الإرسال. ستُرسل بالترتيب عند انتهاء العمل.
   *[other] { $count } رسالة بانتظار الإرسال. ستُرسل بالترتيب عند انتهاء العمل.
}
composer-question-not-arrived = لم يصل هذا السؤال إلى Gasho، فأجب عنه في الطرفية أو في التطبيق الرسمي. (يحدث ذلك عند إعادة تشغيل gasho-daemon أو انتهاء مهلة السؤال قبل الإجابة، أو إذا كانت الجلسة قد بدأت قبل التحديث.)
composer-waiting-elsewhere = بانتظارك. أجب في الطرفية أو في التطبيق الرسمي.
# After a note that a message may not have been sent: two buttons.
composer-unsent-put-back = إعادة إلى مربع الرسالة
composer-unsent-put-back-of = إعادة إلى مربع الرسالة (المتبقي: { $count })
composer-unsent-dismiss = إغلاق

## Attachments (src/attachment.rs)

composer-attach = إرفاق ملفات
# The ＋ button, under the pointer.
composer-plus-tip = إرفاق ملفات والمزيد
composer-drop = أفلت الملفات لإرفاقها
composer-attach-not-to-shell = لا يمكن إرفاق ملفات بأمر shell
composer-attach-shell = لا يمكن إرفاق ملفات بأمر shell.
composer-attach-shell-remove = لا يمكن إرفاق ملفات بأمر shell. أزل المرفقات.
composer-attach-too-many = { $count ->
    [one] يمكن إرفاق ملف واحد فقط
    [two] يمكن إرفاق ملفين كحد أقصى
    [few] يمكن إرفاق { $count } ملفات كحد أقصى
    [many] يمكن إرفاق { $count } ملفًا كحد أقصى
   *[other] يمكن إرفاق { $count } ملف كحد أقصى
}
# { $size }: in MB, as below.
composer-attach-too-large = حجم { $name } أكبر من { $size } MB
composer-attach-too-large-together = الحد الأقصى لمجموع أحجام المرفقات هو { $size } MB
composer-attach-too-large-to-send = الحد الأقصى لمجموع أحجام المرفقات هو { $size } MB.
composer-attach-unreadable = تعذّرت قراءة { $name }: { $error }
composer-attach-folder = لا يمكن إرفاق { $name } لأنه مجلد
composer-attach-not-a-file = لا يمكن إرفاق { $name } لأنه ليس ملفًا عاديًا
# { $first }: one of the texts above. { $count }: how many more of them there are.
composer-attach-problems = { $count ->
    [one] { $first } (ومشكلة أخرى)
    [two] { $first } (ومشكلتان أخريان)
    [few] { $first } (و{ $count } مشكلات أخرى)
    [many] { $first } (و{ $count } مشكلة أخرى)
   *[other] { $first } (و{ $count } مشكلة أخرى)
}

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] توجيه واحد مُرسل
    [two] توجيهان مُرسلان
    [few] { $count } توجيهات مُرسلة
    [many] { $count } توجيهًا مُرسلًا
   *[other] { $count } توجيه مُرسل
}
composer-waiting-cancel = إلغاء
composer-waiting-sending = جارٍ الإرسال…
composer-waiting-until-done = سيُرسل عند انتهاء العمل
# { $turn }: the number of the turn it will begin.
composer-waiting-until-done-turn = سيُرسل عند انتهاء العمل · سيصبح الجولة { $turn }
composer-waiting-for-step = سيصل بعد الخطوة الحالية · لا يمكن إلغاؤه
composer-waiting-for-answer = سيصل عندما تجيب عن الطلب
composer-waiting-to-join = سينضم إلى عمل التوجيه الذي قبله

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

# An item of the ＋ menu.
composer-schedule = جدولة رسالة
# { $date }: a month and a day (time-month-day). This is the { $time } of the texts below.
composer-schedule-at = { $date }، الساعة { "\u2066" }{ $hour }:{ $minute }{ "\u2069" }
composer-schedule-sends = تُرسل في { $time }
composer-schedule-failed = تعذّر إرسال الرسالة المجدولة في { $time }
composer-schedule-change = تغيير
composer-schedule-cancel = إلغاء
# Takes away a message that failed.
composer-schedule-dismiss = إزالة
# The message being written is to be sent at once again.
composer-schedule-clear = إلغاء الجدولة
composer-schedule-no-files = لا يمكن جدولة رسالة معها مرفقات. أزل المرفقات أو ألغِ الجدولة.
composer-schedule-past = فات وقت الإرسال. اختر وقتًا آخر.
composer-schedule-not-kept = تعذّرت الجدولة.
composer-schedule-not-kept-why = تعذّرت الجدولة: { $error }
composer-schedule-not-canceled = تعذّر الإلغاء.
composer-schedule-not-canceled-why = تعذّر الإلغاء: { $error }
# The dialog that picks the time.
composer-schedule-heading = جدولة رسالة
composer-schedule-edit-heading = تغيير وقت الإرسال
composer-schedule-note = يرسلها gasho-daemon إلى هذه الجلسة في الوقت الذي تختاره، حتى إن كان Gasho مغلقًا.
composer-schedule-time = الوقت
composer-schedule-pick-later = لا يمكن اختيار وقت مضى.
composer-schedule-confirm = تأكيد
composer-schedule-not-changed = تعذّر تغيير الوقت.

## The cards of what the agent asks, over the message box or in its place

# { $heading }: one of the headings below, with the number of the turn that asks before it.
composer-heading-of-turn = الجولة { $turn } · { $heading }
composer-next-if-stopped = إن أوقفت دون إجابة، فسيكون أول توجيه أرسلته هو التالي
composer-next-if-denied = إن رفضت، فسيكون أول توجيه أرسلته هو التالي
# Shows the message box in the card’s place.
composer-write-instead = كتابة توجيه

## A permission request

composer-permission-heading = طلب إذن
# Unfolds what the tool is given.
composer-permission-input = المدخلات
composer-permission-allow = سماح
# { $what }: what is allowed from now on, such as Bash(npm test:*).
composer-permission-always = السماح دائمًا ({ $what })
composer-permission-always-tip = يُسمح بهذا من الآن فصاعدًا دون سؤال: { $what }
composer-permission-deny = رفض
composer-permission-deny-claude = يتوقف Claude عن العمل وينتظر توجيهك التالي
composer-permission-deny-agent = يُبلَّغ { $agent } بالرفض، ويستجيب بناءً على ذلك
composer-permission-old-daemon = لا يمكن الإجابة من Gasho لأن إصدار gasho-daemon على خادم العمل هذا قديم جدًا. أجب في الطرفية أو في التطبيق الرسمي.

## A question

composer-question-from = سؤال من { $agent }
composer-question-many = يمكنك اختيار أي عدد
composer-question-as-message = لا يمكن الإجابة عن هذا السؤال مباشرة من Gasho. عندما تجيب، يُغلق السؤال في الطرفية وتُرسل إجابتك إلى Claude على أنها الرسالة التالية.
composer-question-answered = تمت الإجابة عن { $answered } من { $total }
composer-question-sent = تم الإرسال
composer-question-answer = إجابة
composer-question-answer-all = أجب عن كل الأسئلة
composer-question-stop = إيقاف دون إجابة
composer-question-stop-claude = يوقف Claude دون الإجابة عن السؤال. وينتظر Claude توجيهك التالي.
composer-question-stop-agent = العودة إلى { $agent } دون إجابة
# The bubble under a session’s tab when the session asks.
composer-question-bubble = ✋ سؤال

## A question to answer in the terminal

composer-terminal-badge = الإجابة في الطرفية
composer-terminal-expired = انتهت مهلة السؤال، ولم تعد الإجابة عنه ممكنة من Gasho. أجب عنه في الطرفية.
composer-terminal-undelivered = لم يصل هذا السؤال إلى Gasho، ولذلك لا يمكن الإجابة عنه من هنا. أجب عنه في الطرفية.
composer-terminal-unanswerable = لم تعد الإجابة عن هذا السؤال ممكنة من Gasho. أجب عنه في الطرفية.
# Over the command.
composer-terminal-attach = شغّل هذا الأمر على خادم العمل لفتح طرفية هذه الجلسة ({ "\u2066Ctrl+]\u2069" } للخروج).
composer-terminal-list = شغّل هذا الأمر على خادم العمل لعرض قائمة طرفيات الجلسات.
# { $command }: composer-terminal-pick-command, in the monospaced font.
composer-terminal-pick = ابحث في القائمة عن اسم مجلد هذه الجلسة ({ $folder })، وافتحه بالأمر { $command } ({ "\u2066Ctrl+]\u2069" } للخروج).
composer-terminal-pick-command = { "\u2066" }gasho-daemon attach <الاسم>{ "\u2069" }
composer-open-official-app = فتح في التطبيق الرسمي

## A plan to approve

composer-plan-heading = الموافقة على الخطة
composer-plan-question = وضع { $agent } خطة. هل تريد المضي بها؟
composer-plan-auto = نعم، في وضع auto
composer-plan-edits = نعم، مع الموافقة على كل تعديل
composer-plan-edits-tip = يُطلب الإذن في كل مرة يُعدَّل فيها ملف
composer-plan-revise = اقتراح تغييرات
composer-plan-send = إرسال
composer-plan-stop = إيقاف
composer-plan-stop-tip = يوقف Claude دون الموافقة على الخطة. وينتظر Claude توجيهك التالي.

## The work running in the background

composer-background-heading = يعمل في الخلفية
composer-background-show = إظهار ما يعمل في الخلفية
composer-background-hide = إخفاء ما يعمل في الخلفية
composer-background-stop = إيقاف
composer-background-stop-tip = يوقفه في قائمة مهام Claude Code، ويُبلَّغ Claude بأنه أُوقف.
composer-background-stop-all = إيقاف الكل
composer-background-stop-all-tip = يوقف كل ما يعمل في الخلفية
composer-background-stopping = جارٍ الإيقاف…

## A paused session coming back

composer-resuming = جارٍ استئناف { $agent }.
composer-not-resumed = تعذّر الاستئناف: { $error }
composer-resume-again = إعادة المحاولة
