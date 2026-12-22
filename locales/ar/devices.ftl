# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = الأجهزة
# The headings over the cards of the working servers and over the list of the browsers.
devices-machines = خوادم العمل
devices-browsers = المتصفحات
# The ＋ buttons beside those two headings, under the pointer.
devices-add-machine = تسجيل خادم عمل
devices-add-browser = تسجيل متصفح
devices-shown-once-connected = تظهر بعد الاتصال بخادم Gasho.
devices-no-machines = لا توجد خوادم عمل بعد
devices-no-senju = لا يوجد Senju بعد

## The sentence at the top, and what it offers

devices-see-changes = عرض التغييرات
devices-update-all = تحديث الكل ({ $count })
# { $index }: the place among { $total } of the one updated now.
devices-updating-all = جارٍ التحديث ({ $index } من { $total })
# { $name }: the Gasho server or a working server, and { $step }: one of the steps of an update below.
devices-updating-step = { "\u200F" }{ $name }: { $step }
devices-updating-to = جارٍ التحديث إلى { $version }
# { $name }: a working server's.
devices-lost-machine = لا يمكن الوصول إلى { $name }
# For a name that ends in a Latin letter or a digit.
devices-lost-machine-latin = لا يمكن الوصول إلى { $name }
devices-lost-machine-since = مرّ أكثر من دقيقتين على إعادة تشغيله
devices-lost-hub = لا يمكن الوصول إلى خادم Gasho
devices-lost-hub-since = مرّ أكثر من دقيقتين على إعادة تشغيله
devices-offline = لا يوجد اتصال بخادم Gasho
devices-offline-note = ستظهر الحالة الحالية بعد عودة الاتصال
devices-some-not-updated = تعذّر تحديث بعضها
devices-some-not-updated-to = تعذّر تحديث بعضها إلى { $version }
devices-still-previous = { $count ->
    [one] عنصر واحد ما زال على الإصدار السابق
    [two] عنصران ما زالا على الإصدار السابق
    [few] { $count } عناصر ما زالت على الإصدار السابق
    [many] { $count } عنصرًا ما زال على الإصدار السابق
   *[other] { $count } عنصر ما زال على الإصدار السابق
}
devices-not-logged-in = لم يُسجَّل الدخول إلى { $agent }
devices-not-logged-in-note = لا يمكن استخدام { $agent } على { $machine }
devices-db-failing = لا يستطيع خادم Gasho الكتابة في قاعدة بياناته
devices-db-failing-note = لا تُسجَّل الأحداث والإشعارات والإجراءات خلال ذلك
devices-checking = جارٍ البحث عن أحدث الإصدارات
devices-update-out = الإصدار { $version } متاح
# { $names }: "Gasho server · 2 working servers", or one of the two.
devices-can-update = جاهز للتحديث: { $names }
devices-update-by-command = يُحدَّث بأمر على الآلة نفسها: { $names }
devices-machine-count = { $count ->
    [one] خادم عمل واحد
    [two] خادما عمل
    [few] { $count } خوادم عمل
    [many] { $count } خادم عمل
   *[other] { $count } خادم عمل
}
devices-updated-to = تم التحديث إلى { $version }
devices-does-not-check = لا يبحث خادم Gasho هذا عن أحدث الإصدارات
devices-check-failed = تعذّر البحث عن أحدث الإصدارات
devices-latest-unknown = أحدث الإصدارات غير معروفة بعد
devices-all-latest = كل شيء محدّث
# { $ago }: how long ago, such as 5 minutes ago.
devices-checked = تم التحقق { $ago }
# The button that checks, under the pointer.
devices-check-now = التحقق الآن

## The steps of an update

devices-step-install = جارٍ تثبيت الإصدار الجديد
devices-step-check = جارٍ التحقق من إمكانية تشغيله
devices-step-wait = بانتظار إرسال التوجيهات المنتظرة
devices-step-restart = جارٍ التبديل وإعادة التشغيل
devices-step-trial = جارٍ تجربة الإصدار الجديد
devices-step-unknown = قيد التنفيذ
devices-hub-step-check = جارٍ التحقق من إمكانية تشغيله وفتح قاعدة البيانات
devices-hub-step-drain = بانتظار انتهاء الأوامر الجارية
devices-hub-step-restart = جارٍ التبديل وإعادة التشغيل
devices-hub-step-trial = جارٍ تجربة الإصدار الجديد (نحو دقيقة واحدة؛ إن لم يعمل، يعود الإصدار السابق تلقائيًا)
devices-trial = جارٍ تجربة الإصدار الجديد (إن لم يعمل، يعود الإصدار السابق تلقائيًا)
# { $length }: devices-minutes or devices-seconds.
devices-trial-for = جارٍ تجربة الإصدار الجديد (نحو { $length }؛ إن لم يعمل، يعود الإصدار السابق تلقائيًا)
devices-minutes = { $count ->
    [one] دقيقة واحدة
    [two] دقيقتين
    [few] { $count } دقائق
    [many] { $count } دقيقة
   *[other] { $count } دقيقة
}
devices-seconds = { $count ->
    [one] ثانية واحدة
    [two] ثانيتين
    [few] { $count } ثوانٍ
    [many] { $count } ثانية
   *[other] { $count } ثانية
}

## The cards

devices-hub-version-unknown = إصدار gasho-hub غير معروف
# After "Connected · ".
devices-version-unknown = الإصدار غير معروف
devices-not-connected-yet = لم يتصل بعد
devices-this-device = هذا الجهاز
# When a browser was last connected, under the pointer.
devices-last-seen = آخر اتصال
# 「すべて更新」 updates it after the one it updates now.
devices-queued = في الانتظار

## What a card says when something is to be done about it

devices-lost-machine-note = مرّ أكثر من دقيقتين على إعادة تشغيله وما زال الوصول إليه غير ممكن. راجع سجل خادم العمل.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = مرّ أكثر من دقيقتين على إعادة تشغيله وما زال الوصول إليه غير ممكن. راجع السجل على آلة خادم Gasho.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
# Over the command that installs gasho-daemon.
devices-machine-install = لا يمكن تحديث هذا الإصدار من Gasho. حدّثه مرة واحدة بهذا الأمر، وبعدها يمكن تحديثه من Gasho.
devices-machine-install-to = لا يمكن تحديث هذا الإصدار إلى { $version } من Gasho. حدّثه مرة واحدة بهذا الأمر، وبعدها يمكن تحديثه من Gasho.
# Over the command that installs gasho-hub.
devices-hub-install = لا يمكن تحديث هذا الإصدار من Gasho. شغّل هذا الأمر مرة واحدة، وبعدها يمكن تحديثه من Gasho.
devices-cannot-update = لا يمكن تحديثه من Gasho.
devices-update-failed = تعذّر التحديث إلى { $version } ({ $ago }). لم يتغيّر شيء.
devices-rolled-back = لم يعمل { $from }، فأُعيد { $to } تلقائيًا ({ $ago }).
# { $elapsed }: how long, such as 1 hr 30 min.
devices-db-failed = تتعذّر الكتابة في قاعدة البيانات (hub.db) منذ { $elapsed } (آخر إخفاق: { $ago }). يستمر تحديث الشاشات ويمكنك متابعة العمل، لكن الأحداث والإشعارات والإجراءات لا تُسجَّل خلال ذلك. تحقّق من المساحة الحرة في القرص ومن إمكانية الكتابة في hub.db على آلة خادم Gasho.
devices-codex-old = أقدم من { $version }، وهو الإصدار المختبَر مع Gasho
devices-agy-missing = لم يُعثر على agy (ضعه في PATH، أو حدّد مكانه في GASHO_AGY_BIN)
devices-agy-needs-hub = لاستخدامه، حدّث خادم Gasho إلى الإصدار { $version } أو أحدث

## The menu of a card

devices-menu-update = التحديث إلى { $version }
devices-menu-revert = الرجوع إلى { $version }
devices-unregister = إلغاء التسجيل

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = هل تريد تحديث gasho-daemon على «{ $name }» إلى { $version }؟
devices-revert-machine-title = هل تريد إرجاع gasho-daemon على «{ $name }» إلى { $version }؟
devices-update-hub-title = هل تريد تحديث خادم Gasho إلى { $version }؟
devices-revert-hub-title = هل تريد إرجاع خادم Gasho إلى { $version }؟
devices-update-all-title = { $count ->
    [one] هل تريد تحديث عنصر واحد؟
    [two] هل تريد تحديث عنصرين؟
    [few] هل تريد تحديث { $count } عناصر؟
    [many] هل تريد تحديث { $count } عنصرًا؟
   *[other] هل تريد تحديث { $count } عنصر؟
}
# { $version }: the one all of them go to.
devices-update-all-title-to = { $count ->
    [one] هل تريد تحديث عنصر واحد إلى { $version }؟
    [two] هل تريد تحديث عنصرين إلى { $version }؟
    [few] هل تريد تحديث { $count } عناصر إلى { $version }؟
    [many] هل تريد تحديث { $count } عنصرًا إلى { $version }؟
   *[other] هل تريد تحديث { $count } عنصر إلى { $version }؟
}
devices-update-run = تحديث
devices-revert-run = إرجاع
devices-update-starting = جارٍ البدء…
devices-changes-since = عرض التغييرات منذ { $version } على GitHub
devices-changes-tip = عرض التغييرات على GitHub
# { $version } is already on the machine.
devices-machine-switches = يتم التبديل إلى { $version } المثبّت بالفعل، ثم يُعاد تشغيل gasho-daemon.
devices-machine-installs = يُثبَّت { $version } ويجري التحقق من إمكانية تشغيله، ثم يتم التبديل إليه ويُعاد تشغيل gasho-daemon. إن لم ينجح ذلك، فلن يتغيّر شيء.
devices-machine-restart = تستمر الجلسات في العمل. أثناء إعادة التشغيل (نحو 10 ثوانٍ)، لا يصل إلى Gasho أي شيء من خادم العمل هذا.
# { $length }: devices-minutes or devices-seconds.
devices-machine-goes-back = إن لم يعمل الإصدار الجديد كما ينبغي (توقف خلال { $length })، يعود الإصدار السابق تلقائيًا.
devices-inputs-wait = { $count ->
    [one] هناك توجيه واحد بانتظار الإرسال. يتم التبديل بعد إرساله. إن بقي في الانتظار بعد 5 دقائق، يُلغى التحديث.
    [two] هناك توجيهان بانتظار الإرسال. يتم التبديل بعد إرسالهما. إن بقي أيٌّ منهما في الانتظار بعد 5 دقائق، يُلغى التحديث.
    [few] هناك { $count } توجيهات بانتظار الإرسال. يتم التبديل بعد إرسالها. إن بقي أيٌّ منها في الانتظار بعد 5 دقائق، يُلغى التحديث.
    [many] هناك { $count } توجيهًا بانتظار الإرسال. يتم التبديل بعد إرسالها. إن بقي أيٌّ منها في الانتظار بعد 5 دقائق، يُلغى التحديث.
   *[other] هناك { $count } توجيه بانتظار الإرسال. يتم التبديل بعد إرسالها. إن بقي أيٌّ منها في الانتظار بعد 5 دقائق، يُلغى التحديث.
}
# As devices-inputs-wait, of one of the working servers 「すべて更新」 updates.
devices-inputs-wait-one = { $count ->
    [one] هناك توجيه واحد بانتظار الإرسال. يتم التبديل بعد إرساله. إن بقي في الانتظار بعد 5 دقائق، يُلغى تحديث خادم العمل هذا.
    [two] هناك توجيهان بانتظار الإرسال. يتم التبديل بعد إرسالهما. إن بقي أيٌّ منهما في الانتظار بعد 5 دقائق، يُلغى تحديث خادم العمل هذا.
    [few] هناك { $count } توجيهات بانتظار الإرسال. يتم التبديل بعد إرسالها. إن بقي أيٌّ منها في الانتظار بعد 5 دقائق، يُلغى تحديث خادم العمل هذا.
    [many] هناك { $count } توجيهًا بانتظار الإرسال. يتم التبديل بعد إرسالها. إن بقي أيٌّ منها في الانتظار بعد 5 دقائق، يُلغى تحديث خادم العمل هذا.
   *[other] هناك { $count } توجيه بانتظار الإرسال. يتم التبديل بعد إرسالها. إن بقي أيٌّ منها في الانتظار بعد 5 دقائق، يُلغى تحديث خادم العمل هذا.
}
devices-requests-wait = { $count ->
    [one] هناك طلب إذن واحد بانتظارك. بعد إعادة التشغيل لن تمكن الإجابة عنه من Gasho، فأجب عنه في الطرفية أو في التطبيق الرسمي.
    [two] هناك طلبا إذن بانتظارك. بعد إعادة التشغيل لن تمكن الإجابة عنهما من Gasho، فأجب عنهما في الطرفية أو في التطبيق الرسمي.
    [few] هناك { $count } طلبات إذن بانتظارك. بعد إعادة التشغيل لن تمكن الإجابة عنها من Gasho، فأجب عنها في الطرفية أو في التطبيق الرسمي.
    [many] هناك { $count } طلب إذن بانتظارك. بعد إعادة التشغيل لن تمكن الإجابة عنها من Gasho، فأجب عنها في الطرفية أو في التطبيق الرسمي.
   *[other] هناك { $count } طلب إذن بانتظارك. بعد إعادة التشغيل لن تمكن الإجابة عنها من Gasho، فأجب عنها في الطرفية أو في التطبيق الرسمي.
}
devices-hub-switches = يتم التبديل إلى { $version } المثبّت بالفعل، ثم يُعاد تشغيل خادم Gasho.
devices-hub-installs = يُثبَّت { $version } ويجري التحقق من إمكانية تشغيله وفتح قاعدة البيانات (على نسخة منها)، ثم يتم التبديل إليه ويُعاد تشغيل خادم Gasho. إن لم ينجح ذلك، فلن يتغيّر شيء.
devices-hub-drains = قبل إعادة التشغيل، ينتظر الخادم انتهاء الأوامر الجارية (الإرسال إلى جلسة، وبدء جلسة، وإضافة مكوّن إضافي، وما إلى ذلك). ولا يقبل أوامر جديدة خلال ذلك، ويُلغى التحديث إن لم تنتهِ خلال دقيقتين.
devices-hub-restart = أثناء إعادة التشغيل (بضع ثوانٍ)، لا يمكن الاتصال بـ Gasho. وتستمر الجلسات في العمل على خوادم العمل.
devices-hub-goes-back = إن لم يعمل الإصدار الجديد كما ينبغي (توقف خلال دقيقة واحدة)، يعود الإصدار السابق تلقائيًا.
devices-hub-reloads = يُعاد تحميل الصفحات المفتوحة بالشاشات الجديدة بعد عودة الاتصال. أما الصفحة التي في مربع رسالتها نص لم يُرسل، فتسأل قبل إعادة التحميل.
devices-update-all-note = يجري التحديث من الأعلى إلى الأسفل. لا تتوقف الجلسات. إن غادرت هذه الشاشة، فلن يُحدَّث الباقي.

## Why an update did not go

devices-already-starting = التحديث قيد البدء بالفعل
devices-start-unconfirmed = تعذّر التأكد من بدء التحديث.
devices-start-failed = تعذّر بدء التحديث.
# Before ": " and the reason.
devices-start-failed-why = تعذّر بدء التحديث
# { $why }: a sentence, such as common-result-lost.
devices-not-started = تعذّر بدء التحديث إلى { $version }. { $why }
devices-gave-up = لم ينتهِ التحديث إلى { $version } بعد 10 دقائق، فاستمر تحديث الباقي دون انتظاره.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = يغيّر الاسم الظاهر في قائمة الأجهزة وفي الشريط الجانبي. يظهر الاسم نفسه على كل الأجهزة.
devices-rename-note = يغيّر الاسم الظاهر في قائمة الأجهزة. يظهر الاسم نفسه على كل الأجهزة.
devices-unregistering = جارٍ إلغاء التسجيل…
devices-unregister-this-title = هل تريد إلغاء تسجيل هذا الجهاز؟
devices-unregister-this-note = هذا هو الجهاز الذي تستخدمه الآن («{ $name }»). يعيدك إلغاء التسجيل إلى شاشة التسجيل، ولا يمكنك استخدام Gasho هنا حتى تسجّله من جديد.
# { $device }: devices-named.
devices-unregister-title = هل تريد إلغاء تسجيل { $device }؟
devices-unregister-note = لن يمكن استخدامه حتى يُسجَّل من جديد.
# In a sentence. { $kind }: devices-kind-machine, devices-kind-browser or Senju.
devices-named = { "\u200F" }{ $kind } «{ $name }»
devices-kind-machine = خادم العمل
devices-kind-browser = المتصفح

## Registering a device (src/ui/devices/register.rs)

devices-register-title = تسجيل جهاز
devices-tab-browser = متصفح
devices-tab-machine = خادم عمل
devices-code-new = الحصول على رمز
devices-code-issuing = جارٍ إصدار الرمز…
devices-code-failed = تعذّر إصدار الرمز.
# { $time }: such as 9:05.
devices-code-left = المتبقي: { $time }
devices-code-expired = انتهت الصلاحية
devices-code-again = الحصول على رمز جديد
devices-register-browser = افتح Gasho على الجهاز الجديد وأدخل هذا الرمز.
devices-register-machine = شغّل هذا الأمر على الآلة التي تريد تسجيلها.
# The button beside the code, under the pointer.
devices-register-copy = نسخ رمز التسجيل

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] أُنهي Claude Code في محادثة واحدة. يمكنك إعادة فتحها في Gasho من المحادثات السابقة على يمين علامات التبويب.
    [two] أُنهي Claude Code في محادثتين. يمكنك إعادة فتحهما في Gasho من المحادثات السابقة على يمين علامات التبويب.
    [few] أُنهي Claude Code في { $count } محادثات. يمكنك إعادة فتحها في Gasho من المحادثات السابقة على يمين علامات التبويب.
    [many] أُنهي Claude Code في { $count } محادثة. يمكنك إعادة فتحها في Gasho من المحادثات السابقة على يمين علامات التبويب.
   *[other] أُنهي Claude Code في { $count } محادثة. يمكنك إعادة فتحها في Gasho من المحادثات السابقة على يمين علامات التبويب.
}
