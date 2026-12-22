# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = الرئيسية
# The next two are put side by side: 「2 台の working server・5 セッション」.
home-server-count = { $count ->
    [one] خادم عمل واحد
    [two] خادما عمل
    [few] { $count } خوادم عمل
    [many] { $count } خادم عمل
   *[other] { $count } خادم عمل
}
home-session-count = { $count ->
    [one] جلسة واحدة
    [two] جلستان
    [few] { $count } جلسات
    [many] { $count } جلسة
   *[other] { $count } جلسة
}
home-new-session = جلسة جديدة
home-reset-order = استعادة الترتيب
home-reset-order-tip = إعادة البطاقات إلى ترتيبها الأصلي
home-order-not-saved = تعذّر حفظ ترتيب البطاقات. { $error }
home-tile-move = اسحب للنقل (تعمل مفاتيح الأسهم أيضًا)

## The numbers at the top

home-busy = قيد العمل
home-waiting = بانتظارك
home-idle = خاملة
home-sent = التوجيهات المُرسلة
home-tokens = الرموز (tokens)
# Under the number of the sessions in a state, which: { $names } is two of them, { $count } how many more there are.
home-names-more = { $count ->
    [one] { $names } وجلسة أخرى
    [two] { $names } وجلستان أخريان
    [few] { $names } و{ $count } جلسات أخرى
    [many] { $names } و{ $count } جلسة أخرى
   *[other] { $names } و{ $count } جلسة أخرى
}
home-last-day = آخر 24 ساعة
home-last-day-both = آخر 24 ساعة (Claude Code وCodex)
home-last-day-subagents = آخر 24 ساعة (مع الوكلاء الفرعيين)
home-day-before = مقارنةً بالساعات الـ 24 السابقة
# What a point of a number's line is of: from a time to another, such as 9:05 and 11:05, and from an hour to another.
home-time-range = { "\u200F" }{ $from }–{ $to }
home-hour-range = من الساعة { $from } إلى { $to }

## The sessions

home-sessions = الجلسات
home-sessions-none = لا توجد بعد جلسات بدأت من Gasho.
home-sessions-loading = بانتظار القائمة…
home-start-session = بدء جلسة
home-show-less = عرض أقل
home-show-all = عرض الكل ({ $count })
# The prompts that wait to be sent, in a chip.
home-queued = { $count } بانتظار الإرسال
# { $total }: a number at a glance, such as 7.6万.
home-session-tokens = { $total } رمز
home-session-tokens-with = الرموز (tokens) التي استخدمتها هذه الجلسة حتى الآن (مع الوكلاء الفرعيين)
home-session-tokens-without = الرموز (tokens) التي استخدمتها هذه الجلسة حتى الآن (دون الوكلاء الفرعيين)
# What a waiting session waits for, where there is little room, and in words.
home-needs-permission = طلب إذن
home-needs-answer = بانتظار الإجابة
home-waits-for-answer = بانتظار إجابتك عن سؤال
home-waits-for-plan = بانتظار موافقتك على الخطة
home-waits = بانتظارك

## The notifications

home-notifications = الإشعارات
# How many, right after the word before.
home-notifications-count = { "\u200F" }{ " " }({ $count })
home-notifications-spread = عرض الكل
home-notifications-stack = تكديس
home-notifications-read = تعليم الكل كمقروء
home-notifications-none = لا توجد إشعارات جديدة

## The tokens

home-breakdown = تفصيل الرموز (آخر 24 ساعة)
home-breakdown-none = لم تُستخدم أي رموز في آخر 24 ساعة.
home-tokens-input = الإدخال
home-tokens-output = الإخراج
home-tokens-cache-write = الكتابة في الذاكرة المؤقتة
home-tokens-cache-read = القراءة من الذاكرة المؤقتة
home-tokens-cache-read-note = القراءة من الذاكرة المؤقتة هي ما تُعاد قراءته في كل مرة من المحادثة حتى تلك اللحظة.
home-heatmap = الخريطة الحرارية للرموز
home-heatmap-loading = جارٍ التحميل…
home-heatmap-none = لم تُستخدم أي رموز بعد. عندما تستخدمها جلسة بدأت من Gasho، تظهر هنا كمية كل يوم.
home-heatmap-outdated = لا يوجد gasho-daemon يرسل عدد الرموز لكل يوم. حدّث gasho-daemon ليظهر العدد هنا.
home-heatmap-note = تُحسب الأيام بتوقيت اليابان، مع الوكلاء الفرعيين.
home-heatmap-note-both = تُحسب الأيام بتوقيت اليابان. يُحسب الوكلاء الفرعيون في Claude Code، ولا يُحسبون في Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

# What the tokens' counts, after a number.
home-heatmap-unit = رمز
# At the ends of the colors, from the days with the least to those with the most.
home-heatmap-less = أقل
home-heatmap-more = أكثر
# The day with the most: its value comes right after.
home-heatmap-best = الذروة: { $date } ·{ " " }
# { $total } is the sum of the days, and { $unit } what is counted, such as home-heatmap-unit.
home-heatmap-year = { $total } { $unit } في آخر سنة
home-heatmap-months = { $count ->
    [one] { $total } { $unit } في آخر شهر
    [two] { $total } { $unit } في آخر شهرين
    [few] { $total } { $unit } في آخر { $count } أشهر
    [many] { $total } { $unit } في آخر { $count } شهرًا
   *[other] { $total } { $unit } في آخر { $count } شهر
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } في آخر أسبوع
    [two] { $total } { $unit } في آخر أسبوعين
    [few] { $total } { $unit } في آخر { $count } أسابيع
    [many] { $total } { $unit } في آخر { $count } أسبوعًا
   *[other] { $total } { $unit } في آخر { $count } أسبوع
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] إرسال ملف واحد
    [two] إرسال ملفين
    [few] إرسال { $count } ملفات
    [many] إرسال { $count } ملفًا
   *[other] إرسال { $count } ملف
}
home-did-send-prompt = إرسال توجيه
# { $did }: one of the texts below. { $what }: what it was done to, such as a command.
home-did-what = { "\u200F" }{ $did }: { $what }
home-did-allow = سماح
home-did-allow-always = سماح دائم
home-did-deny = رفض
home-did-answer = الإجابة عن سؤال
home-did-approve = الموافقة على الخطة
home-did-revise = طلب تعديل الخطة
home-did-answer-permission = الرد على طلب إذن
home-did-stop-at-question = الإيقاف دون الإجابة عن السؤال
home-did-stop-at-plan = الإيقاف دون الموافقة على الخطة
home-did-screen = إجراء على الشاشة
home-did-screen-times = { $count ->
    [one] إجراء واحد على الشاشة
    [two] إجراءان على الشاشة
    [few] { $count } إجراءات على الشاشة
    [many] { $count } إجراءً على الشاشة
   *[other] { $count } إجراء على الشاشة
}
# { $device }: the name of the Senju used, and in the second, of the latest of several.
home-did-screen-times-on = { $count ->
    [one] إجراء واحد على الشاشة · { $device }
    [two] إجراءان على الشاشة · { $device }
    [few] { $count } إجراءات على الشاشة · { $device }
    [many] { $count } إجراءً على الشاشة · { $device }
   *[other] { $count } إجراء على الشاشة · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] إجراء واحد على الشاشة · { $device } وغيره
    [two] إجراءان على الشاشة · { $device } وغيره
    [few] { $count } إجراءات على الشاشة · { $device } وغيره
    [many] { $count } إجراءً على الشاشة · { $device } وغيره
   *[other] { $count } إجراء على الشاشة · { $device } وغيره
}
home-did-enable-plugin = تفعيل مكوّن إضافي
home-did-disable-plugin = تعطيل مكوّن إضافي
home-did-move-plugin = تغيير خوادم العمل لمكوّن إضافي
home-did-set-plugin = تغيير إعداد لمكوّن إضافي
home-did-add-plugin = إضافة مكوّن إضافي
home-did-update-plugin = تحديث مكوّن إضافي
home-did-remove-plugin = إزالة مكوّن إضافي
home-did-update-daemon = تحديث gasho-daemon
home-did-open-terminal = فتح طرفية
home-did-close-terminal = إغلاق طرفية
home-did-end-terminal = إنهاء طرفية
home-did-create-folder = إنشاء مجلد
home-did-start = بدء
home-did-trust-and-start = الوثوق والبدء
home-did-clone = استنساخ
home-did-add-repo = إضافة مستودع
home-did-remove-repo = إزالة مستودع
home-did-create-file = إنشاء ملف
home-did-save-file = حفظ ملف
home-did-interrupt = إيقاف العمل
home-did-stop-task = إيقاف مهمة في الخلفية
home-did-stop-tasks = إيقاف كل المهام في الخلفية
# Each of the next three: with the session's name after it, and where that is not known.
home-did-rename = إعادة تسمية
home-did-rename-unnamed = إعادة تسمية جلسة
home-did-fork = تفريع
home-did-fork-unnamed = تفريع جلسة
home-did-delete = حذف
home-did-delete-unnamed = حذف جلسة
home-did-pin = تثبيت علامة تبويب
home-did-unpin = إلغاء تثبيت علامة تبويب
home-did-end-outside = إنهاء محادثة خارج Gasho
home-did-delete-worktree = حذف worktree
home-did-delete-worktree-force = حذف worktree (مع تجاهل تغييراته)
home-operations = الإجراءات الأخيرة
home-operations-none = لا توجد إجراءات بعد.
# Where an operation was, under it: a plugin, and a session no longer there.
home-operation-of-plugin = مكوّن إضافي
home-operation-of-ended = جلسة منتهية

## The working servers

home-machines = خوادم العمل
home-machines-none = لا توجد خوادم عمل مسجّلة.
# After common-connected, before gasho-daemon's version.
home-machine-sessions = { $count ->
    [one] جلسة واحدة
    [two] جلستان
    [few] { $count } جلسات
    [many] { $count } جلسة
   *[other] { $count } جلسة
}
# { $facts }: what is told of a working server, ending in gasho-daemon's version.
home-machine-can-update = { $facts } (يتوفر تحديث)
# { $when } is how long ago, such as time-minutes-ago, or - where it is not known.
home-machine-offline = غير متصل · آخر اتصال { $when }

## The memory

home-memory = الذاكرة
# Beside a percent: from 80%, and from 90%.
home-memory-caution = تنبيه
home-memory-warning = تحذير
# In place of the percent, where gasho-daemon does not tell it.
home-memory-unsupported = غير مدعوم
