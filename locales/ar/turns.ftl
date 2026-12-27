# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = تم
# The agent ended the turn by asking something.
turns-state-ask = سؤال
# The agent waits for the person's answer.
turns-state-wait = بانتظارك
turns-state-working = قيد العمل
# The agent ended the turn, and something still goes on.
turns-state-progress = مستمرة
# A message a Reaction posted.
turns-state-post = منشور

## What the message box says while it is empty

# In the conversation of a new Reaction: it is made from what is written.
turns-placeholder-reaction = اكتب ما الذي يفعله ومتى
turns-placeholder-next = أرسل توجيهًا تاليًا
turns-placeholder-next-number = الإرسال يبدأ الجولة { $turn } وينقلك إلى الأحدث
turns-placeholder-interrupt = أرسل توجيهًا أثناء العمل
turns-placeholder-interrupt-number = الإرسال يضيف إلى العمل في الجولة { $turn }
turns-placeholder-after-work = توجيه يُرسل بعد هذا العمل
turns-placeholder-after-work-number = الإرسال يبدأ الجولة { $turn } بعد هذا العمل

## The button to the latest turn, over the message box

turns-latest = العودة إلى الأحدث (الجولة { $turn })
turns-latest-working = الجولة { $turn } قيد العمل · عرض
# It ended by asking something.
turns-latest-ask = في الجولة { $turn } سؤال لك · عرض
turns-latest-done = اكتملت الجولة { $turn } · عرض

## The row of the turns, and what shows over one the pointer is on

turns-earlier = السابقة: { $count }
turns-preview = الجولة { $turn } · { $from } ← { $to }
# { $state }: one of turns-state-….
turns-preview-state = الجولة { $turn } · { $state } · { $from } ← { $to }
turns-preview-prompt = أنت: { $prompt }

## The list of the turns

# The button that opens it.
turns-list = القائمة
turns-list-all = { $count ->
    [one] جولة واحدة، الأحدث أولًا
    [two] جولتان، الأحدث أولًا
    [few] { $count } جولات، الأحدث أولًا
    [many] { $count } جولة، الأحدث أولًا
   *[other] { $count } جولة، الأحدث أولًا
}
# Those that have the words looked for.
turns-list-found = { $count ->
    [one] جولة واحدة
    [two] جولتان
    [few] { $count } جولات
    [many] { $count } جولة
   *[other] { $count } جولة
}
turns-list-none = لا توجد جولات مطابقة
# Between two turns, an hour apart or more.
turns-list-gap = — لا شيء من { $from } إلى { $to }

## A turn's page

# Over what the person sent.
turns-heading = الجولة { $turn } · أنت
turns-heading-at = الجولة { $turn } · أنت · { $time }
# Over what a Reaction posted. { $name }: the Reaction's.
turns-heading-post = الجولة { $turn } · تشغيل { $name } · { $time }
# A Reaction's post in the list of the turns: what happened, and which Reaction it is of.
turns-post-event = الحدث: { $event }
turns-post-ran = تم تشغيل { $name }
# To the page of the turn that asked.
turns-answers-ask = إجابة عن السؤال في الجولة { $turn }
# To the page of the turn that answers, { $prompt } its prompt.
turns-answered-by = إجابتك: «{ $prompt }» (الجولة { $turn })
# When the turn ended, and how long it took.
turns-took = { $time } · { $minutes } د
# Over what the person sent while the agent worked.
turns-added = إضافة
turns-added-at = إضافة · وصلت في { $time }
# Between what the agent said before a Stop hook, and what it went on to say.
turns-stop-hook = استمر العمل بسبب Stop hook
# How much of the turn the page leaves out, and the button that shows it.
turns-steps-hidden = غير معروض: { $said ->
    [one] رسالة واحدة أثناء العمل
    [two] رسالتان أثناء العمل
    [few] { $said } رسائل أثناء العمل
    [many] { $said } رسالة أثناء العمل
   *[other] { $said } رسالة أثناء العمل
} و{ $tools ->
    [one] استدعاء واحد لأداة
    [two] استدعاءان للأدوات
    [few] { $tools } استدعاءات للأدوات
    [many] { $tools } استدعاءً للأدوات
   *[other] { $tools } استدعاء للأدوات
}
turns-steps-show = عرضها
turns-steps-hide = إخفاء

## A turn just sent, or under way

turns-sent-sending = جارٍ الإرسال…
turns-sent-starting = جارٍ بدء العمل…
# { $call }: the number of the tool call under way, from 1.
turns-working-tool = قيد العمل · استدعاء الأداة رقم { $call }
turns-answer-comes = ستظهر الإجابة هنا عند انتهاء العمل.
# How long follows, such as 1:05.

## The person's answers to the agent's requests, each after its time (src/turns.rs)

# { $what }: what the agent asked for, such as Bash git push.
turns-answer-allow = السماح بـ { $what }
turns-answer-always = السماح الدائم بـ { $what }
turns-answer-deny = رفض { $what }
turns-answer-question = الإجابة عن سؤال: { $what }
turns-answer-approve = الموافقة على الخطة
turns-answer-revise = طلب تعديل الخطة: { $what }

## Skills

# Before a skill's name and arguments, on the line of a step.
turns-skill = مهارة
turns-skill-started = بدأت المهارة { $skill }
# In place of the tool Claude Code asks for a plan to be approved with, where the calls of tools are listed.
turns-plan-presented = عُرضت خطة
# Before the names of those used in the turn.
turns-skills-used = المهارات المستخدمة
turns-skill-by-person = كتبتها بنفسك
turns-skill-by-claude = استخدمها Claude
# Before the arguments the skill was given.
turns-skill-args = الوسيطات
# From when the skill began until the next one, or the end of the turn.
turns-skill-tools = { $count ->
    [one] استدعاء واحد لأداة أثناء عملها
    [two] استدعاءان للأدوات أثناء عملها
    [few] { $count } استدعاءات للأدوات أثناء عملها
    [many] { $count } استدعاءً للأدوات أثناء عملها
   *[other] { $count } استدعاء للأدوات أثناء عملها
}
# { $skill } is drawn as a tag.
turns-skill-using = جارٍ استخدام { $skill }
turns-skill-using-since = جارٍ استخدام { $skill } · منذ { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = جارٍ التوليد
turns-reply-complete = تم
turns-reply-error = خطأ
turns-reply-cancelled = تمت المقاطعة
# In a card's header while the agent waits: when it began to.
turns-working-since = قيد العمل · منذ { $time }
# On the ✦ before a turn's heading.
turns-reply-haiku = عنوان كتبه Haiku
turns-reply-regenerate = إعادة التوليد
# { $error }: a sentence, such as turns-reply-not-sent.
turns-reply-not-regenerated = تعذّرت إعادة توليد الرد: { $error }
turns-reply-not-sent = تعذّر إرسال التوجيه.
turns-reply-maybe-sent = ربما لم يُرسل التوجيه. إذا لم يظهر في المحادثة، فأعد المحاولة.
# On the mark CVP by a model's name. { $tier }: Defense Access, for one.
turns-cvp = CVP ({ $tier })
turns-cvp-account = { "\u200F" }CVP مفعّل في إعدادات الحساب
turns-cvp-on = { "\u200F" }CVP مفعّل

## What the agent does while it works

# Over what it said last, or what it waits for.
turns-now = الآن
turns-awaiting-what = بانتظار
# Over what the agent does once that is over.
turns-awaiting-then = بعد ذلك
# Over what the agent wrote, where it has no first line to show.
turns-told = ما كتبه
turns-activity-empty = لم يُنجز شيء بعد
# The agent waits for something, not for the person.
turns-activity-waiting = في وضع الانتظار
turns-activity-more = { $count ->
    [one] خطوة واحدة أخرى
    [two] خطوتان أخريان
    [few] { $count } خطوات أخرى
    [many] { $count } خطوة أخرى
   *[other] { $count } خطوة أخرى
}
turns-activity-less = عرض أقل

## Its steps, and the tool calls in them

turns-steps = الخطوات
turns-steps-done = اكتمل { $done } من { $count }
# Over the steps beside a card, and the step now of all of them where there is little room.
turns-waiting-steps = الخطوات
turns-waiting-steps-at = الخطوة { $step } من { $steps }
turns-step-tools = { $count ->
    [one] استدعاء واحد لأداة
    [two] استدعاءان للأدوات
    [few] { $count } استدعاءات للأدوات
    [many] { $count } استدعاءً للأدوات
   *[other] { $count } استدعاء للأدوات
}
turns-step-errors = { $count ->
    [one] خطأ واحد
    [two] خطآن
    [few] { $count } أخطاء
    [many] { $count } خطأً
   *[other] { $count } خطأ
}
turns-step-running = قيد التشغيل
# Under way, while the session waits for an answer.
turns-step-asking = بانتظارك
turns-step-success = نجح
turns-step-error = خطأ
turns-step-stopped = توقف
turns-step-no-result = بلا نتيجة
# Over what the agent said on the way.
turns-step-said = رسالة أثناء العمل
# Over a skill's arguments.
turns-step-args = الوسيطات
turns-step-no-args = (لا يوجد)

## What runs in the background

turns-background = يعمل في الخلفية
# Under the reply of a turn that is over.
turns-background-still = ما زال يعمل
turns-task-monitor = مراقبة
turns-task-agent = وكيل فرعي
turns-task-workflow = سير عمل
turns-task-shell = أمر shell
# After one of those: how long it has run.
turns-task-since = منذ { $time }
turns-task-stop = إيقاف
turns-task-stopping = جارٍ الإيقاف…
turns-task-stop-tip = إيقاف المهمة من قائمة المهام في Claude Code، مع إبلاغ Claude بذلك
