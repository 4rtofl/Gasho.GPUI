# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 ساعات
usage-week = الأسبوع
# { $model }: a model's name, such as Fable.
usage-model-week = أسبوع { $model }
usage-limit = الحد
# The length of a limit's window, before the word limit: a window of 5 hours, of 30 days.
usage-span-minutes = { $count ->
    [one] دقيقة واحدة
    [two] دقيقتين
    [few] { $count } دقائق
    [many] { $count } دقيقة
   *[other] { $count } دقيقة
}
usage-span-hours = { $count ->
    [one] ساعة واحدة
    [two] ساعتين
    [few] { $count } ساعات
    [many] { $count } ساعة
   *[other] { $count } ساعة
}
usage-span-days = { $count ->
    [one] يوم واحد
    [two] يومين
    [few] { $count } أيام
    [many] { $count } يومًا
   *[other] { $count } يوم
}

## The limits' names where there is room

usage-five-hour-limit = حد 5 ساعات
usage-week-limit = الحد الأسبوعي
usage-week-limit-all = الحد الأسبوعي (كل النماذج)
# { $name }: a model, or a group of them.
usage-week-limit-of = الحد الأسبوعي ({ $name })
usage-five-hour-limit-of = حد 5 ساعات ({ $name })
usage-plan-limit = حد الاستخدام
# { $span }: one of usage-week and usage-span-….
usage-span-limit = حد { $span }
# { $name }: the model it is of alone.
usage-span-limit-of = حد { $span } ({ $name })

## When a limit starts again

usage-reset-done = تجدّد
usage-reset-at = يتجدّد الساعة { $time }
# { $date } is time-month-day, and { $weekday } one of time-weekdays.
usage-reset-on = يتجدّد { $weekday }، { $date } الساعة { $time }
# In the footer: { $time } is how long until it, such as 2:00.
usage-reset-in = بعد { $time }
# In the footer: { $time } is a time (17:00) or a day (11/29).
usage-reset-until = حتى { $time }
# How much of a week's limit's week has passed: 1 for its first day.
usage-week-day = الآن: اليوم { $day } من 7

## The footer

usage-reconnecting = جارٍ إعادة الاتصال…
usage-connected-tip = متصل بخادم Gasho
usage-reconnecting-tip = جارٍ إعادة الاتصال بخادم Gasho
usage-context = السياق
# { $machine }: a working server's name.
usage-machine-memory = ذاكرة { $machine }
# In place of the memory's percent, where gasho-daemon does not tell it.
usage-memory-unsupported = غير مدعوم

## The details the footer opens on

usage-memory-of = ذاكرة { $machine }
# { $used } of { $size }, such as 64,000 / 200,000.
usage-context-tokens = { $used } من { $size } رمز
# Where the values above are from: { $when } is how long ago, such as time-minutes-ago.
usage-from-reply = حتى آخر رد ({ $when })
usage-from-claude = قُرئ من Claude.ai ({ $when })
usage-from-agy = قُرئ من agy usage ({ $when })
usage-from-codex = ورد من Codex ({ $when })
# { $plan }: the plan's name, such as Plus.
usage-from-codex-plan = ورد من Codex، خطة { $plan } ({ $when })
usage-offline = خادم العمل غير متصل. تظهر آخر القيم الواردة.
usage-reading = جارٍ قراءة حدود الاستخدام…
usage-reading-models = جارٍ قراءة الحد الأسبوعي لكل نموذج…
usage-none-yet = عند استخدام إحدى خطط Claude.ai، تظهر حدود الاستخدام بعد أول رد.
usage-no-plan = لا يستخدم Claude Code على خادم العمل هذا خطة من Claude.ai، ولذلك لا توجد حدود للاستخدام.
usage-models-by-login = لا يمكن قراءة الحد الأسبوعي لكل نموذج بتسجيل دخول Claude Code على خادم العمل هذا.
usage-models-outdated = إصدار gasho-daemon على خادم العمل هذا قديم ولا يدعم قراءة الحد الأسبوعي لكل نموذج.
# { $problem }: why the limits could not be read, a sentence of its own.
usage-models-not-shown = { $problem } لا يمكن عرض الحد الأسبوعي لكل نموذج.
usage-read-again = إعادة المحاولة

## While the Gasho server cannot write its records, on the devices' screen

# { $since }: how long it has been so, such as time-minutes. { $last }: when it last failed, such as time-minutes-ago.
# { $error }: what the database said.
usage-db-not-written = تتعذّر الكتابة في قاعدة البيانات (hub.db) منذ { $since } (آخر إخفاق: { $last }). يستمر تحديث الشاشات ويمكنك متابعة العمل، لكن الأحداث والإشعارات والإجراءات لا تُسجَّل خلال ذلك. تحقّق من المساحة الحرة في القرص ومن إمكانية الكتابة في hub.db على آلة خادم Gasho. { $error }
