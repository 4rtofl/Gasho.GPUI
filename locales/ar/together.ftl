# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = خادم Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] خادم عمل واحد
    [two] خادما عمل
    [few] { $count } خوادم عمل
    [many] { $count } خادم عمل
   *[other] { $count } خادم عمل
}
together-names-senju = { $count ->
    [one] جهاز Senju واحد
    [two] جهازا Senju
    [few] { $count } أجهزة Senju
    [many] { $count } جهاز Senju
   *[other] { $count } جهاز Senju
}
# Between the names of that list.
together-names-separator = ،{ " " }
together-summary-out = الإصدار { $version } متاح
# { $names }: the list above, which ends in Latin letters…
together-summary-can = جاهز للتحديث: { $names }
# …or does not.
together-summary-can-close = جاهز للتحديث: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count ->
    [one] هل تريد تحديث عنصر واحد إلى { $version }؟
    [two] هل تريد تحديث عنصرين إلى { $version }؟
    [few] هل تريد تحديث { $count } عناصر إلى { $version }؟
    [many] هل تريد تحديث { $count } عنصرًا إلى { $version }؟
   *[other] هل تريد تحديث { $count } عنصر إلى { $version }؟
}
# Where they do not all go to one version.
together-ask-all = { $count ->
    [one] هل تريد تحديث عنصر واحد؟
    [two] هل تريد تحديث عنصرين؟
    [few] هل تريد تحديث { $count } عناصر؟
    [many] هل تريد تحديث { $count } عنصرًا؟
   *[other] هل تريد تحديث { $count } عنصر؟
}
together-ask-together = تُحدَّث كلها في الوقت نفسه. لا يمكنك استخدام Gasho حتى ينتهي التحديث (دقيقة أو دقيقتان). وتستمر الجلسات في العمل.
together-ask-back = ما لا يبدأ كما ينبغي يعود إلى إصداره السابق تلقائيًا.
# Only when this app is one of them.
together-ask-app-last = يُعاد فتح هذا التطبيق في النهاية. إن كان لديك نص لم يُرسل، تُسأل أولًا.
# The last line of the dialog of one card's update.
together-ask-lock = لا يمكنك استخدام Gasho حتى ينتهي التحديث.
together-ask-senju = هل تريد تحديث gasho-senju على «{ $name }» إلى { $version }؟
together-ask-senju-does = يُثبَّت { $version } ثم يتم التبديل إليه ويُعاد تشغيل gasho-senju. إن لم ينجح ذلك، فلن يتغيّر شيء.
together-ask-senju-meanwhile = أثناء إعادة التشغيل (بضع ثوانٍ)، لا تستطيع الجلسات التحكم في Senju هذا.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] هناك توجيه واحد بانتظار الإرسال. يتم التبديل بعد إرساله. إن بقي في الانتظار بعد 5 دقائق، يُلغى تحديث خادم العمل هذا.
    [two] هناك توجيهان بانتظار الإرسال. يتم التبديل بعد إرسالهما. إن بقي أيٌّ منهما في الانتظار بعد 5 دقائق، يُلغى تحديث خادم العمل هذا.
    [few] هناك { $count } توجيهات بانتظار الإرسال. يتم التبديل بعد إرسالها. إن بقي أيٌّ منها في الانتظار بعد 5 دقائق، يُلغى تحديث خادم العمل هذا.
    [many] هناك { $count } توجيهًا بانتظار الإرسال. يتم التبديل بعد إرسالها. إن بقي أيٌّ منها في الانتظار بعد 5 دقائق، يُلغى تحديث خادم العمل هذا.
   *[other] هناك { $count } توجيه بانتظار الإرسال. يتم التبديل بعد إرسالها. إن بقي أيٌّ منها في الانتظار بعد 5 دقائق، يُلغى تحديث خادم العمل هذا.
}
together-ask-requests = { $count ->
    [one] هناك طلب إذن واحد بانتظارك. بعد إعادة التشغيل لن تمكن الإجابة عنه من Gasho، فأجب عنه في الطرفية أو في التطبيق الرسمي.
    [two] هناك طلبا إذن بانتظارك. بعد إعادة التشغيل لن تمكن الإجابة عنهما من Gasho، فأجب عنهما في الطرفية أو في التطبيق الرسمي.
    [few] هناك { $count } طلبات إذن بانتظارك. بعد إعادة التشغيل لن تمكن الإجابة عنها من Gasho، فأجب عنها في الطرفية أو في التطبيق الرسمي.
    [many] هناك { $count } طلب إذن بانتظارك. بعد إعادة التشغيل لن تمكن الإجابة عنها من Gasho، فأجب عنها في الطرفية أو في التطبيق الرسمي.
   *[other] هناك { $count } طلب إذن بانتظارك. بعد إعادة التشغيل لن تمكن الإجابة عنها من Gasho، فأجب عنها في الطرفية أو في التطبيق الرسمي.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = عرض التغييرات على GitHub
together-ask-run = تحديث

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] جارٍ تحديث عنصر واحد
    [two] جارٍ تحديث عنصرين
    [few] جارٍ تحديث { $count } عناصر
    [many] جارٍ تحديث { $count } عنصرًا
   *[other] جارٍ تحديث { $count } عنصر
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = جارٍ تحديث { $name }
# …or does not.
together-lock-title-one-close = جارٍ تحديث { $name }
together-lock-sub = لا يمكنك استخدام Gasho حتى ينتهي التحديث. وتستمر الجلسات في العمل.
together-lock-leaving = جارٍ إعادة الفتح بالإصدار { $version }…
together-lock-failed = تعذّر تحديث بعضها إلى { $version }
together-lock-failed-sub = { $count ->
    [one] عنصر واحد ما زال على الإصدار السابق
    [two] عنصران ما زالا على الإصدار السابق
    [few] { $count } عناصر ما زالت على الإصدار السابق
    [many] { $count } عنصرًا ما زال على الإصدار السابق
   *[other] { $count } عنصر ما زال على الإصدار السابق
}
together-lock-ready = الإصدار { $version } جاهز
together-lock-ready-sub = عند إعادة الفتح، تُفقد النصوص التي لم تُرسل.
together-lock-ready-sub-files = عند إعادة الفتح، تُفقد النصوص التي لم تُرسل وتغييرات الملفات التي لم تُحفظ.
together-lock-done = تم التحديث إلى { $version }
together-lock-later = لاحقًا
together-lock-reopen = إعادة الفتح
together-lock-close = إغلاق

## A line of the panel: the step one update is at

together-step-starting = جارٍ بدء التحديث
together-step-install = جارٍ تثبيت الإصدار الجديد
together-step-check = جارٍ التحقق من إمكانية تشغيله
together-step-check-hub = جارٍ التحقق من إمكانية تشغيله وفتح قاعدة البيانات
together-step-wait = بانتظار إرسال التوجيهات المنتظرة
together-step-drain = بانتظار انتهاء الأوامر الجارية
together-step-restart = جارٍ التبديل وإعادة التشغيل
together-step-restart-hub = جارٍ التبديل وإعادة التشغيل
together-step-trial = جارٍ تجربة الإصدار الجديد
# A step this version of the app does not know.
together-step-other = قيد التنفيذ
together-step-download = جارٍ تنزيل الإصدار { $version } ({ "\u2066" }{ $percent }%{ "\u2069" })
together-step-checking = جارٍ التحقق من الإصدار { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = بانتظار انتهاء التحديثات الأخرى
together-step-ready = الإصدار { $version } جاهز
together-step-leaving = جارٍ إعادة الفتح بالإصدار { $version }…
together-step-done = تم التحديث

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = تعذّر التحديث إلى { $version } ({ $error }). لم يتغيّر شيء.
together-failed-plain = تعذّر التحديث إلى { $version }. لم يتغيّر شيء.
together-rolled-back = لم يعمل { $from }، فأُعيد { $to } تلقائيًا.
together-timed-out = لم ينتهِ التحديث إلى { $version } بعد 10 دقائق، فتوقف Gasho عن انتظاره.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = تعذّر بدء التحديث إلى { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = الإصدار { $version } متاح الآن. حدّث من جديد.
together-not-answered = لم يصل أي رد.
together-gone = تعذّر تحديثه لأن تسجيله أُلغي.

## A Senju's card

# In its 「…」.
together-senju-update = التحديث إلى { $version }
together-senju-cannot = لا يمكن تحديثه من Gasho.
